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
- iki sürüm karşılaştırılmadan önce ikisinin de hazırlanmış standart kütüphanesini sayfa önbelleğinin
  aynı durumuna getir ve bunun hangi durum olduğunu söyle
- makinenin diğer süreçlerinin bir çalıştırma sırasında ne kadar işlemci süresi kullandığını kaydet

0.1.1'den beri bunu deponun `measure.py` betiği yapar: benchmark'ı dönüşümlü olarak daha eski bir
programa karşı çalıştırır, her çalıştırmadan önce sayfa önbelleğinin durumunu ayarlar, diğer
süreçlerin kullandığını sayar ve bir bölümün diğer ölçümlerini yapar. `CONTRIBUTING.md` aşamalarını
anlatır.

## Eski bölümlerdeki yüzde 2.5'e kadar bir farkın değeri

2026-12-26'da, 0.1.41 ile eklendi. 0.1.39'a kadar Rusterpret'in release derlemesi 16 birime
bölünüyordu ve bu bölünme derlemenin klasörüne bağlıydı: aynı kaynak, iki klasörde derlendiğinde,
yalnızca yorumlayan kodu yaklaşık yüzde 2.5'e kadar farklı hızlarda çalıştırıyordu (değişiklik
günlüğü, "0.1.40'ın yayını"). Aşağıdaki bölümlerin tümü böyle derlemelerle ölçüldü, çoğu
crates.io'dan kurulmuş bir programa karşı bir checkout'un derlemesi olarak. Dolayısıyla süresi
yorumlayıcının süresi olan bir istekte, iki sürüm arasındaki bu büyüklükte bir fark, hiçbirinde
programların bir farkı olarak gösterilmiş değildir. Eski sayılar ölçüldükleri gibi kalır; bu paragraf
onların nasıl okunacağını söyler.

Bütün bölümler ve envanter, iki sürüm ya da iki derleme arasında bir kazanç, bir kayıp ya da bir
bedel adlandıran cümleler için okundu: 140 pasaj (`research/2026-12-26-0.1.41/retrospective.md`, her
pasaj, sayıları ve yüzde olarak farkıyla; tablolar yalnızca bir pasajın onlara işaret ettiği yerde
okundu, ham dosyalar ise hiç okunmadı).

- **46'sı geçerli kalır:** fark yüzde 2.5'in çok üstündedir ya da yorumlayıcının hızına bağlı
  değildir. Aralarında 0.1.23'ün hazırlık başına 2.6 ms'si, yaklaşık yüzde 40, nedeni kodda ve
  düzeltmeden sonra ortadan kalkmış; 0.1.27'nin erken yanıtı, yüzde 7 ila 8, iki program aynı
  biçimde derlendiğinde ve Mac'te de; 0.1.39'un bağımlılıklarının hazırlık başına 113 ms'si.
- **57'si bir derlemenin verdiği büyüklüktedir.** Bunların 30'u bunu kendisi söyler ("derlemeyi
  izler", "kazanç yok"). 27'si bunu söylemeden durur ya da programda bir neden adlandırır ve
  gösterilmiş değildir: her şeyden önce 0.1.6'daki `math.rs`, bir farkın "diğer yarısı" koda
  verilmişti, iki derleme arasında yüzde 2.7, aynı tabloda aynı kaynağın iki derlemesi arasındaki
  yüzde 3.7'nin yanında; 0.1.17'de küçük bir sayfanın değişikliğinden sonraki istek, yüzde 1.1 ila
  1.9, "her hazırlıkta sayfanın denetimine" verilmişti; ve 0.1.39'un yüzde 2.3'ü, aşağıdaki 0.1.39
  bölümünde, envanterde ve 0.1.40'ın hatalarında hazırlığın yeni koduna verilmişti, orada düzeltme
  cümlenin yanında durur. Nedensiz ve çekincesiz duranlar: 0.1.35'in fib(27) ve adım sınırı, yüzde
  3.3 ve 3.6 daha düşük, 0.1.24'ün "daha hızlı olan ve incelenmeyen" sekiz satırı, ve 0.1.30'un
  fib(27)'si, yüzde 2.6 daha düşük.
- **37'si açıktır:** bir derlemenin açıklayabileceğinden daha büyük ve hiç açıklanmamış. İki kurulu
  sürüm arasındaki en büyüğü, 0.1.23'ün adım sınırıdır; 517 ila 524 ms'den 489 ila 498 ms'ye düştü ve
  orada kaldı. Kurulu 0.1.36'nın sabah 31.5 ila 31.7 ms süren fib(27)'yi 36.6 ila 37.7 ms'de
  çalıştırdığı akşam da bir derleme meselesi değildir: tek bir ikili dosya, yüzde 15.

0.1.40'tan beri derleme tek bir birimdir ve 0.1.41'den beri bir release, iki programı da kurulduğu
haliyle ölçülür.

## Programdaki bir metnin uzunluğunun değeri

2026-12-30'da, 0.1.47 üzerindeki çalışmayla eklendi. `println!` ile 1,000 satır yazdıran bir sayfa,
thread'lerin durumuyla 0.1.46'ya göre yüzde 2.7 ve 2.8 daha yavaş çalıştı; iki program da
paketlenmiş bir crate'ten kuruldu, dönüşümlü turlarla. Aynı türden bir fark, dört çalıştırmada yüzde
1.1 ila 4.4, thread'e yerel hiçbir değeri olmayan bir sayfada, fib(24), ve 1,000 satırı
biçimlendirip hiçbir şey yazdırmayan bir sayfada da görüldü; iki programda da adım sayısı aynıydı.
Dolayısıyla fark, thread'e yerel değerlerin hücrelerine ait değildi.

Bir neden arayışı her derlemede yeni kodun bir yerini değiştirdi ve böyle hiçbir derleme üç sayfanın
üçünde birden 0.1.46'ya ulaşmadı. Ardından çalışan hiçbir kodu değiştirmeyen derlemeler yapıldı: bu
sayfaların hiçbirinin hiç yazdırmadığı bir iletinin metni, 0.1.46'nın kaynağında ve thread'lerin
durumunda uzatıldı ya da kısaltıldı. Bütün derlemeler tek bir hedef klasörüyle tek bir klasörden
`cargo install --locked --path`'tir; sırayla 15 tur ve ters sırayla 15 tur, her tur ısınmak için 3
istekten sonraki 30 isteğin medyanı; 300 s boyunca diskin baskısı yüzde 3'ün altında, yük ise 1.2
idi (`research/2026-12-29-0.1.46/threads/cells-time/arms/`, `neutral-1.txt` ve
`neutral-2-reversed.txt`). Turların medyanları, milisaniye olarak, sırayla ve ters sırayla:

| Derleme | `println!`, 1,000 satır | fib(24) | `format!`, 1,000 satır |
| --- | --- | --- | --- |
| 0.1.46 | 18.266 / 18.191 | 7.605 / 7.597 | 5.618 / 5.602 |
| 0.1.46, bir metin 16 karakter daha uzun | 18.588 / 18.642 | 7.690 / 7.826 | 5.666 / 5.699 |
| 0.1.46, metin 25 karakter daha kısa | 18.378 / 18.192 | 7.623 / 7.652 | 5.963 / 5.724 |
| thread'ler, `4715645b` | 18.636 / 18.754 | 7.739 / 7.689 | 5.965 / 5.789 |
| thread'ler, bir metin 27 karakter daha uzun | 17.889 / 17.779 | 7.668 / 7.683 | 5.521 / 5.482 |
| thread'ler, metin 79 karakter daha uzun | 18.967 / 18.748 | 8.027 / 7.959 | 6.115 / 6.059 |
| thread'ler, metin 26 karakter daha kısa | 17.801 / 17.884 | 7.631 / 7.642 | 5.313 / 5.318 |

0.1.46'nın üç derlemesi arasında medyanlar `println!` için yüzde 1.8 ve 2.5, fib(24) için 1.1 ve
3.0, `format!` için 6.1 ve 2.2 aralıklıdır. Thread'lerin durumunun dört derlemesi arasında yüzde 6.6
ve 5.5, 5.2 ve 4.1, ve 15.1 ve 13.9 aralıklıdırlar. Değiştirilmemiş thread'lerin durumu,
değiştirilmemiş 0.1.46'ya göre yüzde 2.0 ve 3.1, 1.8 ve 1.2, ve 6.2 ve 3.3 daha yavaştır; her biri
thread'lerin derlemelerinin aralığı içindedir. Thread'lerin değiştirilmiş üç derlemesinden ikisi
`println!` ve `format!` için 0.1.46'dan daha hızlıdır. İki durumun her birinde derlemelerin sırası
fib(24) ve `format!` için iki çalıştırmada da aynıdır; `println!` için thread'lerin en hızlı iki
derlemesi ile en yavaş iki derlemesi yer değiştirir. Yani bu bir çalıştırmanın gürültüsünden
fazlasıdır: bir metnin uzunluğu, programda ondan sonra gelenin yerini kaydırır ve bir isteğin süresi
de onunla birlikte kayar. Bir yerin kodu neden daha hızlı ya da daha yavaş yaptığı incelenmedi.

Bölümlerin okunması için sonucu: iki sürüm arasında bu aralığın içinde kalan bir fark, programlardan
birinin farkı olarak gösterilmiş değildir. Bir neden arayışı başlatmaz ve yine de sayılarıyla
adlandırılır. Kurulduğu haliyle 0.1.40'a karşı yüzde 4'lük eşik kalır. Buna göre thread'lerin durumu
gösterilmiş bir kaybı olmayan durum sayılır.

Ürünü değiştirmeden, süresi böyle bir metinle kaymayan bir derleme için bir ayar denendi: bağlama
zamanında optimizasyon (`CARGO_PROFILE_RELEASE_LTO=fat`), thread'lerin durumu üzerinde metnin üç
uzunluğuyla (`lto-1.txt`). Aralıklar küçüldü: `println!` için yüzde 2.0, fib(24) için 3.1 ve
`format!` için 6.0; aynı üç derleme onsuz o çalıştırmada yüzde 5.5, 3.8 ve 14.5 aralıklıydı. Ama
derlemeler eşitlenmedi: onunla da onsuz da en uzun metne sahip derleme her sayfada en
yavaşıydı. `cargo install` onunla 28.1 ila 28.8 s, onsuz 25.2 ila 26.0 s sürdü ve program onunla
2,859,776 bayt, onsuz 2,871,520 bayttı. Ters sıralı çalıştırma aynı sırayı gösterdi ve sistemin
denetimi diski 60 s boyunca yüzde 28 ila 33 ile meşgul ederken çalıştı (`lto-2-reversed.txt`).
Release profili değişmedi: 0.1.40'tan beri olduğu gibi tek bir birim.

## 0.1.49

0.1.49, sunucunun önbellek klasöründe tuttuğunu, bir başlatmada orada kaldırdığını ve analiz
süreçlerinin nasıl sona erdiğini değiştirir. Bunların hiçbiri hazırlanmış bir sayfanın bir isteğinin
yolunda değildir. 2027-01-02'de paketlenmiş crate'ten kurulan programla ölçüldü, 2,909,872 bayt
(sha256 `b2540bbd5b8d6f3c`), crates.io'dan kurulduğu haliyle 0.1.48'e karşı, 2,894,168 bayt (sha256
`6df5fed7d1184598`). Program 15,704 bayt daha büyüktür.

**Makine bu ölçümün ortasında başka bir çekirdekle yeniden başlatıldı, ve bu bölümün hiçbir sayısı
kendisinden önceki bir bölümün bir sayısıyla karşılaştırılamaz.** 2027-01-02'de 05:32'ye kadar
makine, 0.1.47 ve 0.1.48'in bölümlerinde olduğu gibi, başka bir kullanıcının sürekli yükü altında
7.0.0-48-generic çekirdeğini çalıştırdı. 05:32'de, bu proje tarafından değil, 7.0.0-56-generic
çekirdeğiyle yeniden başlatıldı, ve sürekli yük gitmişti: yük 10:17'ye kadar 1.1 ila 9.0 idi, ve
sona doğru başka bir ajanın derlemeleri ve ardından öteki kullanıcının yükü geri geldi; aşağıdaki
bölümler bunu değdiği yerde adlandırır. Bu bölümün 0.1.49'a karşı 0.1.48 hakkında söylediği her şey,
o başlatmadan sonraki, iki programın da sırayla çalıştığı çalıştırmalara dayanır. Ondan önceki
çalıştırmalar, çekirdekleri ve yükleriyle, kendilerine ait satırlar olarak verilir. Bir
karşılaştırma, önceden olduğu gibi, ölçümün kendisindeki kontrolle sayılır: aynı baytlar iki dosya
olarak çalışır, ve ikisi en fazla yüzde 2 uzak durur ve aralıkları örtüşür; ve bir belgenin
adlandırdığı bir fark, klasörleri yeniden oluşturulmuş iki çalıştırmada ölçülür.

### 0.1.49'da sırayla kurulu programlar

| | |
| --- | --- |
| Tarih | 2027-01-02, 05:39'dan 05:47'ye kadar ve 05:47'den 05:54'e kadar, makinenin yeniden başlatılmasından sonra |
| Donanım | Linux test makinesi, bkz. "Nasıl ölçülür"; çekirdek 7.0.0-56-generic |
| Programlar | crates.io'dan kuruldukları haliyle 0.1.40 ve 0.1.48; 0.1.48'in dosyasının bir kopyası; paketlenmiş crate'inden checkout'un dışına kurulan 0.1.49; onun dosyasının bir kopyası; her biri aynı uzunlukta bir yola kopyalandı |
| Yük | `fib(27)`, 30 istek; adım sınırının sona erdirdiği 5 istek; `/vorgaenge?status=offen` için 300 istek (`vorgaenge.rs`, `records.rs` ile birlikte); her program her turda yeniden başlatıldı |
| Çalıştırmalar | klasörleri yeniden oluşturulmuş iki çalıştırma, her biri sayılmayan bir tur ve sırası her turda yeniden çekilen 15 tur (tohumlar 20270105 ve 20270106); turların medyanlarının medyanı, fib(27) için en düşük ve en yüksek turla |
| Makine | ilk çalıştırmada yük 1.9 ila 3.0, ikincide 2.7 ila 5.6, her turda okundu; diskin baskısı 300 s boyunca yüzde 2.4 ila 8.2 ve 1.9 ila 6.2, başlatmadan sonra düşerek (`research/2027-01-01-0.1.49/measurement/`) |

Milisaniye, az olan daha iyidir:

| Program | fib(27), ilk çalıştırma | ikinci çalıştırma | adım sınırı, ilk çalıştırma | ikinci çalıştırma | `vorgaenge.rs`, ilk çalıştırma | ikinci çalıştırma |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| kurulduğu haliyle 0.1.40 | 32.249 (31.812 ila 32.535) | 32.534 (31.905 ila 32.818) | 491.442 | 494.434 | 0.447 | 0.446 |
| kurulduğu haliyle 0.1.48 | 33.051 (32.477 ila 33.879) | 33.598 (32.517 ila 33.982) | 505.099 | 507.936 | 0.446 | 0.445 |
| 0.1.48, aynı dosyanın bir kopyası | 33.266 (32.500 ila 33.670) | 33.495 (32.899 ila 34.707) | 504.046 | 507.939 | 0.445 | 0.446 |
| paketlenmiş crate'inden 0.1.49 | 32.258 (31.657 ila 33.551) | 32.304 (31.945 ila 32.997) | 493.424 | 495.556 | 0.444 | 0.443 |
| 0.1.49, aynı dosyanın bir kopyası | 32.053 (31.331 ila 33.038) | 32.388 (31.910 ila 32.968) | 494.487 | 494.473 | 0.446 | 0.445 |

- **Kontrol iki çalıştırmada da tutar.** 0.1.48'in iki dosyası fib(27) için yüzde 0.65 ve 0.31, adım
  sınırı için yüzde 0.21 ve 0.00 uzak durur; 0.1.49'un iki dosyası fib(27) için yüzde 0.64 ve 0.26,
  adım sınırı için iki çalıştırmada da yüzde 0.22 uzak durur. Bütün aralıklar örtüşür.
- **fib(27):** 0.1.49, kurulduğu haliyle 0.1.48'in yüzde 2.40 ve 3.85 altında, ve sabit sürüm
  0.1.40'ın yüzde 0.03 üstü ile yüzde 0.71 altı içinde durur. Bu, yüzde 4'lük eşiğin altındadır ve
  buna kazanç denmez: `src` bu yolda değişmemiştir, bir neden aranmadı, ve "Programdaki bir metnin
  uzunluğunun değeri" bölümü tek bir kaynağın yüzde 1.6 uzak duran derlemelerini gösterir. İki
  sürümün turlarının aralıkları kenarlarında örtüşür.
- **Adım sınırının durdurduğu istek:** 0.1.48'in yüzde 2.31 ve 2.44 altında, 0.1.40'ın yüzde 0.40 ve
  0.23 üstünde.
- **`vorgaenge.rs`:** her programla aynı 9957 adımla 0.443 ila 0.447 ms.

**Makinenin yeniden başlatılmasından önce üç çalıştırma, çekirdek 7.0.0-48-generic, yabancı yük
altında.** Kendilerine ait satırlardır ve bu bölümün hiçbir ifadesini taşımazlar; ilki 44.6'ya
yükselen bir yüke denk geldi ve üçüncü olarak tekrarlandı (tohumlar 20270102, 20270103 ve 20270104;
04:15'ten 04:24'e, 04:24'ten 04:33'e ve 04:39'dan 04:48'e kadar). fib(27) için turların
medyanlarının medyanı, milisaniye, az olan daha iyidir:

| Çalıştırma | Yük | 0.1.40 | 0.1.48 | 0.1.48, kopya | 0.1.49 | 0.1.49, kopya | 0.1.48'in kopyası ona karşı, yüzde | 0.1.49, 0.1.48'e karşı, yüzde |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ilk, yükselen bir yük altında | 21.1 ila 44.6 | 35.643 | 39.281 | 40.463 | 36.016 | 36.513 | +3.01 | -8.31 |
| ikinci | 15.6 ila 20.9 | 35.402 | 36.078 | 36.400 | 35.290 | 35.690 | +0.89 | -2.18 |
| üçüncü | 15.7 ila 27.0 | 34.984 | 36.240 | 35.642 | 35.679 | 35.708 | -1.65 | -1.55 |

### 0.1.49'da sırayla düzenlemeden sonraki istek

| | |
| --- | --- |
| Tarih | 2027-01-02, 05:54'ten 06:28'e kadar ve 06:28'den 06:49'a kadar, makinenin yeniden başlatılmasından sonra |
| Programlar | crates.io'dan kurulduğu haliyle 0.1.48, dosyasının bir kopyası, paketlenmiş crate'inden 0.1.49, onun dosyasının bir kopyası; her biri aynı uzunlukta bir yolda |
| Yük | 0.1.47'nin bölümünde olduğu gibi: `doubled.rs` (7 satır), `scope.rs` (59 satır) ve `abstractions.rs` (196 satır) dosyalarının bir düzenlemesinden sonra 100'er istek; `vorgaenge.rs` yanında `records.rs` dosyasının bir düzenlemesinden sonra 100; `research/2026-12-04-first-crate/` projesinin sayfasının bir düzenlemesinden sonra 20; her turda üçünün her biri için yeniden başlatılan bir sunucu |
| Çalıştırmalar | klasörleri yeniden oluşturulmuş iki çalıştırma, her biri sayılmayan bir tur ve sırası her turda yeniden çekilen 30 tur (tohumlar 20270102 ve 20270103); turların medyanlarının medyanı, en düşük ve en yüksek turla |
| Makine | ilk çalıştırmada yük 2.7 ila 7.7, ikincide 2.1 ila 7.2; **disk ikisinde de baskı altındaydı:** sistemin günlük denetimi (`aide`) makinenin yeniden başlatılmasından sonra çalıştı, ve 60 s boyunca baskı ilk çalıştırmada yüzde 13.3 ila 63.3, ikincide yüzde 9.8 ila 35.0 idi (300 s boyunca yüzde 6.2 ila 42.5 ve 18.9 ila 37.6). `aide` 06:29'da süreç listesinde görüldü. İlk çalıştırma turları için 34 dakika, ikincisi 21 dakika sürdü (`research/2027-01-01-0.1.49/measurement/`) |

Milisaniye, az olan daha iyidir; ilk çalıştırma:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.48 | 0.1.48, kopya | 0.1.49 | 0.1.49, kopya |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | 6.093 (5.651 ila 6.433) | 6.088 (5.657 ila 6.505) | 6.109 (5.610 ila 6.344) | 6.099 (5.638 ila 6.677) |
| 59 satır | 7.574 (7.112 ila 7.771) | 7.566 (7.106 ila 7.899) | 7.571 (7.112 ila 7.843) | 7.561 (7.197 ila 8.051) |
| 196 satır | 33.203 (32.369 ila 36.029) | 33.106 (32.063 ila 34.164) | 33.213 (32.587 ila 34.699) | 33.128 (32.381 ila 35.039) |
| bir modül, sayfa ve 101 satırlık modül | 21.920 (21.419 ila 22.781) | 21.927 (21.576 ila 22.635) | 21.925 (21.690 ila 22.791) | 21.897 (21.527 ila 22.927) |
| bir crate'li bir projenin sayfası | 6.960 (6.443 ila 7.333) | 6.927 (6.446 ila 7.253) | 7.013 (6.506 ila 7.405) | 6.881 (6.446 ila 7.313) |

İkinci çalıştırma:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.48 | 0.1.48, kopya | 0.1.49 | 0.1.49, kopya |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | 5.759 (5.670 ila 6.262) | 5.796 (5.650 ila 6.429) | 5.781 (5.624 ila 6.475) | 5.754 (5.706 ila 6.279) |
| 59 satır | 7.273 (7.095 ila 7.834) | 7.304 (7.112 ila 7.916) | 7.264 (7.024 ila 7.957) | 7.277 (7.007 ila 8.172) |
| 196 satır | 33.816 (33.102 ila 36.065) | 33.822 (33.023 ila 37.056) | 33.843 (32.701 ila 36.636) | 33.618 (33.096 ila 35.108) |
| bir modül, sayfa ve 101 satırlık modül | 22.779 (22.280 ila 23.341) | 22.883 (21.853 ila 23.396) | 22.818 (22.267 ila 23.654) | 22.740 (22.306 ila 23.215) |
| bir crate'li bir projenin sayfası | 6.621 (6.282 ila 7.022) | 6.669 (6.379 ila 7.269) | 6.688 (6.455 ila 7.219) | 6.608 (6.435 ila 8.418) |

Medyanların uzaklıkları, yüzde olarak, ilk çalıştırma ve ikinci çalıştırma:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.48, kopyası ona karşı | 0.1.49, kopyası ona karşı | 0.1.49, 0.1.48'e karşı | 0.1.49, 0.1.48'in kopyasına karşı |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | -0.08 ve +0.64 | -0.16 ve -0.47 | +0.26 ve +0.38 | +0.34 ve -0.26 |
| 59 satır | -0.11 ve +0.43 | -0.13 ve +0.18 | -0.04 ve -0.12 | +0.07 ve -0.55 |
| 196 satır | -0.29 ve +0.02 | -0.26 ve -0.66 | +0.03 ve +0.08 | +0.32 ve +0.06 |
| bir modül, sayfa ve 101 satırlık modül | +0.03 ve +0.46 | -0.13 ve -0.34 | +0.02 ve +0.17 | -0.01 ve -0.28 |
| bir crate'li bir projenin sayfası | -0.47 ve +0.72 | -1.88 ve -1.20 | +0.76 ve +1.01 | +1.24 ve +0.28 |

- **Kontrol beşinin hepsi için, iki çalıştırmada da tutar.** Her sürümün iki dosyası en fazla yüzde
  1.88 uzak durur (crate'li sayfa, 0.1.49), öteki dördü için en fazla yüzde 0.72; her aralık
  örtüşür. 0.1.48'in bölümünde aynı iki çalıştırma, başka bir kullanıcının yükü altında, tutmamıştı.
- **0.1.48 ile 0.1.49 arasında hiçbir fark gösterilmez.** 0.1.49, 0.1.48'in yüzde 0.12 altı ile
  yüzde 1.01 üstü arasında ve 0.1.48'in kopyasının yüzde 0.55 altı ile yüzde 1.24 üstü arasında
  durur: bir programın kendisine olan uzaklığının içinde.
- **Diskin baskısı, kontrolün gösterdiği kadarıyla, isteklerin medyanlarını kaydırmadı.** Her biri
  üç sunucu başlatan ilk çalıştırmanın turlarını uzattı, ve iki çalıştırma da onunla birlikte
  verilir.
- **Makinenin yeniden başlatılmasından önceki bir çalıştırma tamamlanmamıştır:** bu biçimin ilki
  04:48'de 7.0.0-48-generic çekirdeği altında başladı ve makinenin yeniden başlatılmasıyla, 30
  turunun 20'sinden sonra, 60 s boyunca yüzde 25 ila 40'lık bir disk baskısı altında kesildi. Burada
  hiçbir sayı taşımaz.

### 0.1.49'da düzenlemeden sonraki istek, programlar ve klasörler çaprazlanmış

0.1.48'in bölümünün çaprazlanmış düzeni, değiştirilmeden: dört program ve dört yer, bir yer bir
önbellek klasörü ve sayfaların klasörleridir; sekiz Latin karesi, böylece 32 turda her program her
yerde 8 kez çalıştı; sıra, önceden yazılan 20270107 tohumuyla çekildi; sayılmayan bir kare; her
sayfa için yeniden başlatılan bir sunucu. Kanıt sayılmak için: 7 satır, 196 satır ve modül için aynı
baytlara sahip iki çift de en fazla yüzde 2 uzak ve aralıkları örtüşür. 2027-01-02, 11:21'den
11:54'e kadar, makinenin yeniden başlatılmasından sonra. **Bu çalıştırma geri gelen bir yabancı yük
altında durdu, ve koşulu tutmaz:** öteki kullanıcının yükü 11:18'de geri döndü, çalıştırmada yük 5.0
ila 21.3 idi, ve yaklaşık 11:40'tan itibaren sistemin günlük denetimi diski yeniden tuttu, 60 s
boyunca yüzde 4.5 ila 47.7'lik bir baskıyla (`research/2027-01-01-0.1.49/measurement/crossed.txt`).
Tekrarlanmadı: yukarıdaki sırayla iki çalıştırma kontrollerini tutar; çaprazlanmış düzen, onlar
tutmadığında bunun için yapılmıştı.

32 turun medyanı, en düşük ve en yüksekle, milisaniye, az olan daha iyidir:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.48 | 0.1.48, kopya | 0.1.49 | 0.1.49, kopya |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | 6.268 (5.412 ila 6.840) | 6.209 (5.813 ila 7.281) | 6.245 (5.443 ila 9.804) | 6.258 (5.360 ila 7.240) |
| 59 satır | 7.764 (7.024 ila 8.609) | 7.744 (6.962 ila 8.842) | 7.744 (6.994 ila 11.386) | 7.701 (6.947 ila 8.903) |
| 196 satır | 33.685 (32.472 ila 46.813) | 33.819 (31.305 ila 38.968) | 34.360 (32.411 ila 44.448) | 33.653 (29.520 ila 42.437) |
| bir modül, sayfa ve 101 satırlık modül | 22.926 (21.781 ila 27.502) | 22.538 (20.418 ila 32.794) | 22.882 (21.845 ila 30.910) | 22.557 (21.555 ila 32.765) |
| bir crate'li bir projenin sayfası | 7.142 (6.382 ila 8.244) | 7.183 (6.183 ila 8.993) | 7.154 (6.156 ila 8.189) | 7.152 (6.366 ila 10.030) |

Medyanların uzaklıkları, yüzde olarak:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.48, kopyası ona karşı | 0.1.49, kopyası ona karşı | 0.1.49, 0.1.48'e karşı | 0.1.49, kopya, 0.1.48'in kopyasına karşı | 0.1.49, kopya, 0.1.48'e karşı | 0.1.49, 0.1.48'in kopyasına karşı |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 satır | -0.94 | +0.21 | -0.37 | +0.79 | -0.16 | +0.58 |
| 59 satır | -0.26 | -0.56 | -0.26 | -0.56 | -0.81 | +0.00 |
| 196 satır | +0.40 | -2.06 | +2.00 | -0.49 | -0.09 | +1.60 |
| bir modül, sayfa ve 101 satırlık modül | -1.69 | -1.42 | -0.19 | +0.08 | -1.61 | +1.53 |
| bir crate'li bir projenin sayfası | +0.57 | -0.03 | +0.17 | -0.43 | +0.14 | -0.40 |

Her yerin gördüğü 32 turun medyanı, dört programın hepsi üzerinden:

| Düzenlemeden sonraki istek, düzenlenen | yer 0 | yer 1 | yer 2 | yer 3 | en yüksek, en düşüğe karşı, yüzde |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 satır | 6.262 | 6.291 | 6.237 | 6.250 | 0.87 |
| 59 satır | 7.725 | 7.726 | 7.771 | 7.764 | 0.60 |
| 196 satır | 33.895 | 33.699 | 34.061 | 34.030 | 1.07 |
| bir modül, sayfa ve 101 satırlık modül | 22.699 | 22.609 | 22.889 | 22.717 | 1.24 |
| bir crate'li bir projenin sayfası | 7.170 | 7.142 | 7.056 | 7.217 | 2.28 |

- **Kontrol 196 satır için tutmaz:** 0.1.49'un iki dosyası yüzde 2.06 uzak durur, 34.360 ve 33.653
  ms; 0.1.48'in iki dosyası ise yüzde 0.40 uzak durur. 7 satır için çiftler yüzde 0.94 ve 0.21,
  modül için yüzde 1.69 ve 1.42 uzak durur. Belirlenen koşula göre çalıştırma bir arama
  çalıştırmasıdır.
- **0.1.49, 0.1.48'e karşı:** bir sürümün bir dosyasının ötekinin bir dosyasıyla dört eşleşmesinin
  hepsi üzerinden yüzde 1.61 altı ile yüzde 2.00 üstü arasında: bu çalıştırmada 0.1.49'un kendisine
  olan uzaklığının içinde. Hiçbir fark göstermez ve yaklaşık yüzde 2'nin altında hiçbirini dışlamaz.
- **Yerler**, koşulun üç sayfası için en fazla yüzde 1.24, crate'li sayfa için yüzde 2.28 farklıdır.

### 0.1.49'un tam ölçümü

`measure.py` betiğinin her aşaması iki kez çalıştı, her seferinde kendisi için yeniden oluşturulmuş,
kendine ait bir önbellek klasörü olan bir checkout'ta, `src`'si adayınki olan `413cefbf` üzerinde:
06:51'den 07:25'e kadar bir kontrol ve 07:32'den 09:00'a kadar ölçüm, ardından 2027-01-02'de
09:02'den 09:35'e kadar bir kontrol ve 09:35'ten 11:21'e kadar ölçüm, hepsi makinenin yeniden
başlatılmasından sonra. Programlar crates.io'dan kurulduğu haliyle 0.1.48 ve paketlenmiş crate'inden
0.1.49'dur, aynı uzunlukta yollarda; kontrol, kendi dosyasının bir kopyasına karşı 0.1.48'dir.
0.1.47 ve 0.1.48 için olduğu gibi `research/2026-12-30-0.1.47/measurement/measure047.py` üzerinden
ve `--load 24` ile başlatıldı; hiçbir çalıştırma o yükü beklemek zorunda kalmadı. Günlük, başka
süreçlerin her çalıştırmada ne kullandığını adlandırır: ilk ölçümün 30 çalıştırmasında 0.09 ila 3.11
işlemci ve kontrolünün 12 çalıştırmasında 0.62 ila 4.72; ikinci kontrolün 12 çalıştırmasında 0.09
ila 4.01. **İkinci ölçüm bir yabancı yük altında bitti:** ilk 20 çalıştırması başkalarının
kullandığı 0.09 ila 3.02 işlemci gördü, son onu ise 11:18'den 11:21'e kadar, 22.19'a kadar çıkan bir
yükte, 4.76 ila 19.25. Bu on çalıştırma, arayüzün üçüncü çalıştırması ve playground'un, crate'li
projenin ve örneklerin (instances) üçer çalıştırmasıdır; hiçbiri aşağıdaki tablolarda değildir, ve
daha aşağıda bir aralığa girdikleri yerde o aralık yalnızca ilk ölçüm için verilir.

Üç çalıştırmayla kontrol, her çalıştırmadan önce kütüphaneler sayfa önbelleğinden çıkarılarak ilk
ölçümde 25 satırın 10'u, ikincisinde 12'si için, ve kütüphaneler yeniden yazılarak 19 ve 18'i için
tutar. Kontrolü tutmayan bir satır, ne gösterirse göstersin, bir arama çalıştırmasıdır; neredeyse
yabancı yükü olmayan bir makinede bu, kütüphaneler çıkarılarak hâlâ satırların yarısından
fazlasıdır, çoğu 0.15 ila 0.5 ms'lik istekler: orada aynı baytlar yüzde 18.6'ya kadar uzak durur
(ilk ölçümde `waiting.rs`). Sırayla üç çalıştırmanın medyanlarının medyanı, en düşük ve en yüksekle,
milisaniye, az olan daha iyidir, kütüphaneler çıkarılarak; ilk ölçüm:

| Ölçüm | Örnek sayısı | 0.1.48, üç çalıştırmanın medyanı | 0.1.49, üç çalıştırmanın medyanı | 0.1.49, 0.1.48'e karşı, yüzde | aynı program iki kez, yüzde | sayılır |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.486 (7.064 ila 7.548) | 7.138 (7.083 ila 7.144) | -4.6 | -3.7 | arama çalıştırması |
| yeni bir sürecin ilk isteği | 20 | 41.294 (34.593 ila 41.975) | 34.913 (34.591 ila 36.191) | -15.5 | -2.0 | kanıt¹ |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.175 (0.167 ila 0.190) | 0.190 (0.151 ila 0.206) | +8.6 | -4.1 | arama çalıştırması |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.514 (6.496 ila 6.627) | 6.558 (6.345 ila 6.569) | +0.7 | -0.3 | kanıt |
| düzenlemeden sonraki istek, 59 satır | 300 | 8.224 (8.126 ila 8.283) | 8.245 (8.072 ila 8.270) | +0.3 | -0.1 | kanıt |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.653 (10.652 ila 10.747) | 10.580 (10.138 ila 10.640) | -0.7, aralıklar ayrı | +0.7 | kanıt |
| fib(27) isteği, yorumlanmış | 30 | 32.767 (32.539 ila 33.026) | 31.471 (31.464 ila 32.509) | -4.0, aralıklar ayrı | +2.1 | arama çalıştırması |
| fib(27) native Rust, süreç içinde | 300 | 0.548 (0.533 ila 0.562) | 0.561 (0.550 ila 0.565) | +2.4 | +0.0 | kanıt |
| adım sınırının durdurduğu istek | 10 | 500.750 (498.888 ila 502.737) | 490.051 (487.653 ila 494.233) | -2.1, aralıklar ayrı | -0.6 | kanıt |
| düzenlemeden sonraki istek, 196 satır | 300 | 36.627 (36.046 ila 37.035) | 36.317 (35.871 ila 36.594) | -0.8 | +0.2 | kanıt |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 25.338 (25.137 ila 26.095) | 25.312 (24.576 ila 25.317) | -0.1 | +0.7 | kanıt |
| bir kaydı saklayan form (`sync_all`) | 300 | 144.784 (133.569 ila 155.947) | 155.921 (144.837 ila 157.120) | +7.7 | -8.4 | arama çalıştırması |
| zaten saklanmış bir kayıt için form | 300 | 0.440 (0.438 ila 0.448) | 0.429 (0.418 ila 0.436) | -2.5, aralıklar ayrı | -2.2 | arama çalıştırması |
| depodan okunan liste | 300 | 0.416 (0.396 ila 0.428) | 0.394 (0.393 ila 0.394) | -5.3, aralıklar ayrı | -9.1 | arama çalıştırması |
| `doubled.rs` | 2,000 | 0.166 (0.163 ila 0.184) | 0.166 (0.159 ila 0.185) | +0.0 | +14.0 | arama çalıştırması |
| `numbers.rs` | 2,000 | 0.461 (0.457 ila 0.500) | 0.451 (0.450 ila 0.495) | -2.2 | -6.7 | arama çalıştırması |
| `shapes.rs` | 2,000 | 0.378 (0.370 ila 0.379) | 0.372 (0.370 ila 0.410) | -1.6 | -8.6 | arama çalıştırması |
| `collections.rs` | 2,000 | 1.031 (1.019 ila 1.036) | 1.021 (1.018 ila 1.093) | -1.0 | -5.5 | arama çalıştırması |
| `abstractions.rs` | 2,000 | 0.387 (0.374 ila 0.389) | 0.383 (0.378 ila 0.390) | -1.0 | -3.8 | arama çalıştırması |
| `system.rs` | 2,000 | 0.483 (0.480 ila 0.486) | 0.487 (0.484 ila 0.493) | +0.8 | -8.1, aralıklar ayrı | arama çalıştırması |
| `waiting.rs` | 2,000 | 0.250 (0.221 ila 0.259) | 0.225 (0.224 ila 0.233) | -10.0 | -18.6 | arama çalıştırması |
| `details.rs` | 2,000 | 0.826 (0.802 ila 0.844) | 0.800 (0.798 ila 0.815) | -3.1 | +2.8 | arama çalıştırması |
| `math.rs` | 2,000 | 3.264 (3.168 ila 3.366) | 3.128 (3.110 ila 3.159) | -4.2, aralıklar ayrı | +0.6 | kanıt |
| `integers.rs` | 2,000 | 8.425 (8.307 ila 8.471) | 8.443 (8.292 ila 8.462) | +0.2 | +0.7 | kanıt |
| `vorgaenge.rs`, `records.rs` ile birlikte | 2,000 | 0.328 (0.320 ila 0.343) | 0.337 (0.331 ila 0.338) | +2.7 | -5.6 | arama çalıştırması |

¹ Kontrol tutar, ama uzaklık sürümden gelmez: yeni bir sürecin ilk isteğinin bu tablolarda iki
düzeyi vardır, yaklaşık 34.6 ila 36.2 ms ve yaklaşık 40.3 ila 42.0 ms. Burada 0.1.48'in üç
çalıştırmasının ikisi yüksek olanda durdu; ikinci ölçümde ise 0.1.49'un üç çalıştırmasının ikisi.

İkinci ölçüm:

| Ölçüm | Örnek sayısı | 0.1.48, üç çalıştırmanın medyanı | 0.1.49, üç çalıştırmanın medyanı | 0.1.49, 0.1.48'e karşı, yüzde | aynı program iki kez, yüzde | sayılır |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.114 (7.060 ila 7.168) | 7.403 (7.054 ila 7.698) | +4.1 | -1.7 | kanıt² |
| yeni bir sürecin ilk isteği | 20 | 35.223 (34.318 ila 35.957) | 40.324 (35.489 ila 40.542) | +14.5 | +2.5 | arama çalıştırması |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.194 (0.153 ila 0.206) | 0.190 (0.189 ila 0.210) | -2.1 | -15.5 | arama çalıştırması |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.556 (6.482 ila 6.571) | 6.463 (6.461 ila 6.601) | -1.4 | -2.2 | arama çalıştırması |
| düzenlemeden sonraki istek, 59 satır | 300 | 8.264 (8.222 ila 8.268) | 8.252 (8.233 ila 8.290) | -0.1 | -0.1 | kanıt |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.654 (10.643 ila 10.803) | 10.623 (10.369 ila 10.718) | -0.3 | -0.1 | kanıt |
| fib(27) isteği, yorumlanmış | 30 | 32.810 (32.621 ila 33.240) | 31.577 (31.152 ila 31.767) | -3.8, aralıklar ayrı | -2.6 | arama çalıştırması |
| fib(27) native Rust, süreç içinde | 300 | 0.559 (0.544 ila 0.575) | 0.553 (0.537 ila 0.575) | -1.1 | +2.1 | arama çalıştırması |
| adım sınırının durdurduğu istek | 10 | 507.737 (495.259 ila 510.564) | 488.353 (488.145 ila 488.655) | -3.8, aralıklar ayrı | -1.4 | kanıt |
| düzenlemeden sonraki istek, 196 satır | 300 | 36.503 (36.115 ila 36.812) | 36.499 (36.224 ila 36.788) | -0.0 | +1.1 | kanıt |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 25.211 (25.194 ila 25.275) | 25.223 (25.202 ila 25.388) | +0.0 | +1.6 | kanıt |
| bir kaydı saklayan form (`sync_all`) | 300 | 166.850 (133.955 ila 167.046) | 167.250 (155.888 ila 168.582) | +0.2 | -0.0 | kanıt |
| zaten saklanmış bir kayıt için form | 300 | 0.423 (0.421 ila 0.424) | 0.431 (0.431 ila 0.452) | +1.9, aralıklar ayrı | +3.6 | arama çalıştırması |
| depodan okunan liste | 300 | 0.393 (0.391 ila 0.436) | 0.388 (0.381 ila 0.427) | -1.3 | +5.6 | arama çalıştırması |
| `doubled.rs` | 2,000 | 0.171 (0.170 ila 0.172) | 0.191 (0.188 ila 0.194) | +11.7, aralıklar ayrı | +3.6 | arama çalıştırması |
| `numbers.rs` | 2,000 | 0.451 (0.446 ila 0.500) | 0.454 (0.446 ila 0.465) | +0.7 | +0.9, aralıklar ayrı | arama çalıştırması |
| `shapes.rs` | 2,000 | 0.377 (0.371 ila 0.416) | 0.364 (0.364 ila 0.372) | -3.4 | -2.9 | arama çalıştırması |
| `collections.rs` | 2,000 | 1.077 (1.027 ila 1.089) | 1.022 (1.016 ila 1.097) | -5.1 | +0.6 | kanıt |
| `abstractions.rs` | 2,000 | 0.381 (0.378 ila 0.383) | 0.382 (0.381 ila 0.387) | +0.3 | -1.3 | kanıt |
| `system.rs` | 2,000 | 0.487 (0.482 ila 0.529) | 0.484 (0.479 ila 0.492) | -0.6 | -0.2 | kanıt |
| `waiting.rs` | 2,000 | 0.257 (0.229 ila 0.264) | 0.228 (0.226 ila 0.254) | -11.3 | -5.2 | arama çalıştırması |
| `details.rs` | 2,000 | 0.809 (0.801 ila 0.824) | 0.824 (0.794 ila 0.849) | +1.9 | -0.4 | kanıt |
| `math.rs` | 2,000 | 3.267 (3.240 ila 3.271) | 3.224 (3.214 ila 3.339) | -1.3 | -2.3 | arama çalıştırması |
| `integers.rs` | 2,000 | 8.479 (8.248 ila 8.546) | 8.778 (8.588 ila 8.993) | +3.5, aralıklar ayrı | -0.5 | kanıt |
| `vorgaenge.rs`, `records.rs` ile birlikte | 2,000 | 0.379 (0.360 ila 0.379) | 0.352 (0.348 ila 0.353) | -7.1, aralıklar ayrı | +8.7 | arama çalıştırması |

² Kontrol tutar, ama satır hiçbir yön göstermez: aynı satır, kontrolünün tutmadığı ilk ölçümde yüzde
-4.6, kütüphaneler yazılarak ise yüzde +0.1 ve -1.3 okur.

- **fib(27) dört tablonun hepsinde 0.1.48'in altında durur,** yüzde 1.4 ila 4.0, aralıklar ayrı,
  yukarıdaki turlarda olduğu gibi; bu biçimin kontrolü onun için kütüphaneler yazılarak iki tabloda
  tutar (aynı baytlar arasında yüzde 0.4 ve 0.5) ve kütüphaneler çıkarılarak ikisinde tutmaz (yüzde
  2.1 ve 2.6). Adım sınırının durdurduğu istek yüzde 1.6 ila 3.8 altta durur, ve kontrolü dört
  tablonun hepsinde tutar (yüzde 0.6 ila 2.0). İkisine de kazanç denmez: `src` bu yolda
  değişmemiştir ve bir neden aranmadı.
- **Yeni bir sürecin ilk isteğinin iki düzeyi vardır ve hiçbir yön göstermez.** Kütüphaneler
  çıkarılarak bir çalıştırma yaklaşık 35 ms'de ya da yaklaşık 41 ms'de durur, ve satırlar yüzde
  -15.5 ve +14.5 okur, çünkü yüksek düzey ilk ölçümde 0.1.48'e, ikincide 0.1.49'a düştü: sürümler
  hakkında hiçbir şey söylemezler. Kütüphaneler yazılarak, kontrolün yüzde 1.8 uzak durduğu yerde
  yüzde +1.0 okurlar, aralıklar ayrı, 32.770 ms'nin yanında 33.099, ve kontrolün tutmadığı yerde
  yüzde +0.6, 34.039 ms'nin yanında 34.238 ms. 0.1.48'in bölümünün 0.1.47'ye karşı bulduğu yüzde 2.1
  ila 2.6 bununla ne doğrulanır ne çürütülür. `CONTRIBUTING.md` içindeki M20 açık kalır, ve nedeni
  bilinmeyen iki düzey onun yeni parçasıdır.
- **Düzenlemeden sonraki istekler hiçbir fark göstermez:** dört tablo üzerinden 7 satır için yüzde
  +0.7, -0.5, -1.4 ve +0.8, 196 satır için yüzde -0.8, -0.7, -0.0 ve -0.1, modül için yüzde -0.1,
  +0.7, +0.0 ve -0.7. 0.1.48'in bölümünün bu satırlar için anlattığı diskin duraklaması ve iki düzey
  ortaya çıkmadı.
- **Süreç başlangıcından portun açılmasına kadar:** kütüphaneler çıkarılarak yüzde -4.6 ve +4.1,
  yazılarak yüzde +0.1 ve -1.3, her medyanda 7.009 ila 7.486 ms. Yön yok.
- **Her çalıştırmadan önce kütüphaneler yeniden yazılarak** tablolar, ham çıktının yanında
  `table-a-written.txt` ve `table-b-written.txt` dosyalarındadır.

Tek bir programı ölçen aşamaların ikinci bir kolu ve dolayısıyla bir kontrolü yoktur. Yukarıda
söylendiği gibi, ilk ölçüm neredeyse yabancı yük olmadan, ikincisinin sonu ise onun altında çalıştı:

- **`endurance`, altı çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.7 ila 36.4
  ms, dört sayfada dört istemciyle 36.0 ila 38.4 ms ve her işlemci meşgulken 99.3 ila 103.6 ms
  sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 52.4 ila 63.6 MiB anonim bellek
  tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki ölçümde
  de iki programla 43.5 MiB anonim bellek tutar, analiz süreci 0.1.49 ile 106.2 ve 113.3 MiB, 0.1.48
  ile 107.0 ve 105.9 MiB.
- **Uzun çalıştırma, dört sayfada dört istemci:** aşamanın yaptığı gibi 0.1.49 ile 100,000 ve 0.1.48
  ile 20,000 hazırlık. 20,000 hazırlıktan sonra sunucu ve dört analiz süreci, aynı iki ölçümde,
  0.1.48 ile 222.9 ve 220.2 MiB'ın yanında 0.1.49 ile 227.5 ve 238.0 MiB anonim bellek tutar: yüzde
  2 ve 8 daha fazla; 0.1.49'un iki değeri 10.5 MiB, 0.1.48'inkiler 2.7 MiB uzak durur; 0.1.48'in ilk
  ölçümdeki en yüksek değeri 12,000 hazırlıkta 239.1 MiB idi. Her sürümün iki çalıştırması ne bir
  fark gösterir ne de birini dışlar. 100,000 hazırlıktan sonra 0.1.49 246.2 ve 252.3 MiB tutar; en
  yüksek değer ilk ölçümde sondadır, ikincide 96,000'de 253.7 MiB. 0.1.48 burada o kadar uzun
  çalıştırılmadı; onun bölümü, başka bir çekirdek altında ve yabancı yük altında ölçülen 235.0 ve
  248.8 MiB verir, ve ikisi yan yana konamaz. `CONTRIBUTING.md` içinde M21 olarak açık.
- **Arayüz, ilk ölçümün üç çalıştırması:** 8 satırlık sayfanın bir değişikliğinden sonraki ilk istek
  dört yol üzerinden medyanda 6.072 ila 7.050 ms sürer, HTTP üzerinden arayüzün bir çalıştırması
  12.468 ms'de; 196 satırlık sayfanınki 33.446 ila 35.639 ms, standart girdi üzerinden MCP'nin bir
  çalıştırması 46.201 ms'de. Üçüncü çalıştırması yabancı yük altında duran ikinci ölçümde aralıklar
  5.865 ila 41.959 ms ve 34.241 ila 44.562 ms'dir.
- **Playground, ilk ölçümde 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu
  göstermesine kadar medyanda 21.49 ila 21.69 ms sürer; bir oturumun iki süreci ilk önizlemesinden
  sonra 133.6 ila 133.7 MiB tutar, 0.1.48'in bölümü ise 133.4 ila 133.6 MiB verir. Aşamanın yaptığı
  gibi checkout'un release derlemesiyle ölçüldü. İkinci ölçümün yabancı yükü altında: 20.60 ila
  22.92 ms.
- **Bir crate'li bir proje, ilk ölçümde üç çalıştırma:** ilk başlatma bağımlılıkları 375 ila 516
  ms'de hazırlar, sonraki başlatmalar 132.84 ila 136.73 ms sürer; sayfanın bir değişikliğinden
  sonraki istek medyanda 6.68 ila 7.24 ms, `Cargo.toml` değişikliğinden sonra 133.08 ila 137.00 ms
  sürer. Başka taşma denetimlerine sahip bir paketle ilk hazırlık 696 ila 707 ms, sonraki
  başlatmalar 250.64 ila 258.41 ms ve `Cargo.toml` değişikliğinden sonraki istek 249.06 ila 252.19
  ms sürer. İkinci ölçümün yabancı yükü altında aynı satırlar 599 ila 933 ms, 150.76 ila 395.29 ms,
  8.49 ila 9.17 ms ve 167.63 ila 176.59 ms okur, ve sürüm hakkında hiçbir şey söylemez. **Ayrıca
  ölçülmedi:** bir projenin klasörünün yeni denetiminin ve sona ermiş sunucuların çalıştırmalarının
  kaldırılmasının bir sunucunun ilk hazırlığında neye mal olduğu; bunlar ikinci kolu olmayan bu
  satırların içindedir.

### 0.1.49'un başlatılması

`pause` aşaması, ilk istekten önceki duraklama başına 15 başlatma, milisaniye cinsinden medyanlar,
az olan daha iyidir, kendine ait bir kontrol olmadan; iki kontrolde 0.1.48'in iki dosyası
duraklamasız 34.4 ve 31.9 ms ile 33.2 ve 34.5 ms, duraklamayla 21.2 ila 23.4 ms verdi:

| İlk istekten önceki duraklama, s | 0.1.48, ilk ölçüm | 0.1.49, ilk ölçüm | 0.1.48, ikinci ölçüm | 0.1.49, ikinci ölçüm |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 35.0 | 37.3 | 34.5 | 34.4 |
| 0.2 | 23.1 | 23.1 | 22.9 | 23.1 |
| 0.5 | 23.1 | 23.2 | 23.3 | 22.8 |
| 1.0 | 23.2 | 23.1 | 23.1 | 23.0 |

Duraklamasız 0.1.49 ilk ölçümde 35.0 ms'nin yanında 37.3, ikincide 34.5 ms'nin yanında 34.4 ms okur,
ve 0.1.48'in iki dosyası ilk kontrolde 2.5 ms uzak durdu. Sürümler arasında hiçbir fark gösterilmez.

## 0.1.48

0.1.48, bir sayfanın Linux'ta bir süre beklemesine izin verir (`thread::sleep`, `park_timeout`,
`Condvar::wait_timeout`, `recv_timeout`), `available_parallelism` sorusunu yanıtlar ve `cache prune`
satırını bir klasörü kaldırmadan önce yazar. Bunların hiçbiri beklemeyen bir isteğin yolunda
değildir. 2026-12-31'de paketlenmiş crate'ten kurulan programla ölçüldü, 2,894,088 bayt (sha256
`e5591899024984dd`, checkout'tan ve `cargo install --path` ile aynı baytlar), crates.io'dan
kurulduğu haliyle 0.1.47'ye karşı, 2,872,176 bayt (sha256 `4c8659e5772fe3b7`).

**Makine, 0.1.47 için olduğu gibi sakin değildi, ve bu bölümün hiçbir sayısı 0.1.47'den önceki bir
bölümün bir sayısıyla karşılaştırılamaz.** Makinenin başka bir kullanıcısı bütün gün boyunca 32
mantıksal işlemci üzerinde yaklaşık 16'lık sürekli bir yük çalıştırdı; öğleden sonranın sırayla
turları sırasında yük 17.6 ila 25.7, diskin baskısı 300 s boyunca yüzde 4.4 ila 16.4 idi, bir önceki
günden daha yüksek; akşamın çaprazlanmış çalıştırmasında yük 16.1 ila 17.8 idi ve diskin neredeyse
hiç baskısı yoktu, ve ikisinin arasındaki tam ölçüm kendi sayılarıyla anlatılır. Bir karşılaştırma,
0.1.47'nin bölümünde olduğu gibi ölçümün kendisindeki kontrolle sayılır: aynı baytlar iki dosya
olarak çalışır, ve ikisi en fazla yüzde 2 uzak durur ve aralıkları örtüşür. Ve bu sürümün
izlediği ilk kural olan kurala göre (`CONTRIBUTING.md`, "Profiles"): tek bir kontrol tek bir
çekiliştir, bu yüzden bir belgenin adlandırdığı bir fark, klasörleri yeniden oluşturulmuş iki
çalıştırmada ölçülür.

### 0.1.48'de sırayla kurulu programlar

| | |
| --- | --- |
| Tarih | 2026-12-31, 14:52'den 15:00'e kadar ve 15:00'ten 15:08'e kadar |
| Donanım | Linux test makinesi, bkz. "Nasıl ölçülür" |
| Programlar | crates.io'dan kuruldukları haliyle 0.1.40 ve 0.1.47; 0.1.47'nin dosyasının bir kopyası; paketlenmiş crate'inden checkout'un dışına kurulan 0.1.48; onun dosyasının bir kopyası; her biri aynı uzunlukta bir yola kopyalandı |
| Yük | `fib(27)`, 30 istek; adım sınırının sona erdirdiği 5 istek; `/vorgaenge?status=offen` için 300 istek (`vorgaenge.rs`, `records.rs` ile birlikte); her program her turda yeniden başlatıldı |
| Çalıştırmalar | klasörleri yeniden oluşturulmuş iki çalıştırma, her biri sayılmayan bir tur ve sırası her turda yeniden çekilen 15 tur (tohumlar 20261231 ve 20270101, önceden yazıldı); turların medyanlarının medyanı, fib(27) için en düşük ve en yüksek turla |
| Makine | sürekli yabancı yük: ilk çalıştırmada 17.9 ila 22.1, ikincide 17.9 ila 22.6; diskin baskısı 300 s boyunca yüzde 10.3 ila 16.4 ve 9.0 ila 10.7 (`research/2026-12-30-0.1.48/measurement/`) |

Milisaniye, az olan daha iyidir:

| Program | fib(27), ilk çalıştırma | ikinci çalıştırma | adım sınırı, ilk çalıştırma | ikinci çalıştırma | `vorgaenge.rs`, ilk çalıştırma | ikinci çalıştırma |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| kurulduğu haliyle 0.1.40 | 32.972 (32.700 ila 36.607) | 32.858 (32.684 ila 48.942) | 510.640 | 508.179 | 0.477 | 0.475 |
| kurulduğu haliyle 0.1.47 | 33.967 (33.445 ila 42.267) | 33.960 (33.302 ila 47.552) | 522.509 | 522.178 | 0.477 | 0.477 |
| 0.1.47, aynı dosyanın bir kopyası | 33.799 (33.467 ila 47.634) | 33.829 (33.399 ila 50.761) | 520.960 | 521.617 | 0.478 | 0.482 |
| paketlenmiş crate'inden 0.1.48 | 32.957 (32.650 ila 44.840) | 32.871 (32.622 ila 48.757) | 509.118 | 513.030 | 0.475 | 0.475 |
| 0.1.48, aynı dosyanın bir kopyası | 32.977 (32.616 ila 46.204) | 32.927 (32.591 ila 34.420) | 510.972 | 509.588 | 0.477 | 0.475 |

-  **Kontrol iki çalıştırmada da tutar.** 0.1.47'nin iki dosyası fib(27) için yüzde 0.5 ve 0.4, adım
  sınırı için yüzde 0.3 ve 0.1 uzak durur; 0.1.48'in iki dosyası fib(27) için yüzde 0.06 ve 0.17,
  adım sınırı için yüzde 0.4 ve 0.7 uzak durur. Bütün aralıklar örtüşür.
-  **fib(27):** 0.1.48, iki çalıştırmada da kurulduğu haliyle 0.1.47'nin yüzde 3.0 ve 3.2 altında ve
  sabit sürüm 0.1.40'ın yüzde 0.05 içinde durur (0.05 altında ve 0.04 üzerinde). Bu, yüzde 4'lük
  eşiğin altındadır ve buna kazanç denmez: 0.1.48'deki hiçbir şey bu yolu değiştirmez, ve
  "Programdaki bir metnin uzunluğunun değeri" bölümü tek bir kaynağın yüzde 1.6 uzak duran
  derlemelerini gösterir.
-  **Adım sınırının durdurduğu istek:** 0.1.47'nin yüzde 2.6 ve 1.7 altında, 0.1.40'ın yüzde 0.3
  altında ve yüzde 1.0 üzerinde.
-  **crates.io'dan kurulduğu haliyle 0.1.47 burada fib(27) için 0.1.40'ın yüzde 3.0 ve 3.4 üzerinde
  durur.** 0.1.47'nin bölümü programı paketlenmiş crate'inden ölçtü, 2,872,096 bayt, ve onu
  0.1.40'ın yüzde 0.2 ve 1.2 üzerinde buldu; crates.io'nun teslim ettiği program 2,872,176 bayttır,
  ve bu onun turlardaki ilk ölçümüdür. Yine yüzde 4'ün altında, ve 0.1.47'nin bölümünün
  söylediğinden büyük olduğu için adı geçer.
-  **`vorgaenge.rs`:** her programla aynı 9957 adımla 0.475 ila 0.482 ms.
-  Tek tek turlar iki çalıştırmada da yüksek durur, fib(27) için 50.761 ms'ye ve adım sınırında
  801.156 ms'ye kadar. Turların medyanları bunlardan kaymaz.

### 0.1.48'de sırayla düzenlemeden sonraki istek

| | |
| --- | --- |
| Tarih | 2026-12-31, 15:09'dan 15:32'ye kadar ve 15:33'ten 16:11'e kadar |
| Programlar | crates.io'dan kurulduğu haliyle 0.1.47, dosyasının bir kopyası, paketlenmiş crate'inden 0.1.48, onun dosyasının bir kopyası; her biri aynı uzunlukta bir yolda |
| Yük | 0.1.47'nin bölümünde olduğu gibi: `doubled.rs` (7 satır), `scope.rs` (59 satır) ve `abstractions.rs` (196 satır) dosyalarının bir düzenlemesinden sonra 100'er istek; `vorgaenge.rs` yanında `records.rs` dosyasının bir düzenlemesinden sonra 100; `research/2026-12-04-first-crate/` projesinin sayfasının bir düzenlemesinden sonra 20; her turda üçünün her biri için yeniden başlatılan bir sunucu; bütün programlar için sayfanın tek bir klasörü, önbellek klasörleri aynı uzunlukta adlarla |
| Çalıştırmalar | klasörleri yeniden oluşturulmuş iki çalıştırma, her biri sayılmayan bir tur ve sırası her turda yeniden çekilen 30 tur (tohumlar 20261231 ve 20270101); turların medyanlarının medyanı, en düşük ve en yüksek turla |
| Makine | sürekli yabancı yük ilk çalıştırmada 17.6 ila 25.7, ikincide 18.1 ila 22.3; diskin baskısı 300 s boyunca yüzde 4.4 ila 9.0 ve 5.3 ila 10.1 (`research/2026-12-30-0.1.48/measurement/`) |

Milisaniye, az olan daha iyidir; ilk çalıştırma:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.47 | 0.1.47, kopya | 0.1.48 | 0.1.48, kopya |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | 6.238 (5.525 ila 8.105) | 6.837 (5.706 ila 8.378) | 6.626 (5.347 ila 8.509) | 6.467 (5.703 ila 7.918) |
| 59 satır | 7.718 (6.685 ila 10.099) | 8.105 (7.147 ila 10.802) | 7.893 (6.907 ila 10.800) | 7.912 (6.937 ila 10.122) |
| 196 satır | 34.393 (28.585 ila 44.378) | 36.573 (30.346 ila 48.359) | 35.478 (29.028 ila 46.297) | 35.898 (29.569 ila 45.470) |
| bir modül, sayfa ve 101 satırlık modül | 23.852 (19.516 ila 29.084) | 24.750 (21.150 ila 30.453) | 24.598 (20.929 ila 60.544) | 24.973 (20.631 ila 30.468) |
| bir crate'li bir projenin sayfası | 7.140 (6.271 ila 9.705) | 7.271 (6.553 ila 9.547) | 7.221 (6.302 ila 9.170) | 7.206 (6.407 ila 9.501) |

İkinci çalıştırma:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.47 | 0.1.47, kopya | 0.1.48 | 0.1.48, kopya |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | 5.999 (5.549 ila 6.422) | 6.016 (5.726 ila 6.616) | 5.975 (5.647 ila 7.086) | 6.014 (5.773 ila 7.619) |
| 59 satır | 7.325 (6.922 ila 8.263) | 7.460 (7.117 ila 8.863) | 7.489 (6.962 ila 9.351) | 7.413 (7.013 ila 9.528) |
| 196 satır | 30.109 (28.351 ila 38.982) | 32.194 (29.164 ila 41.898) | 32.446 (28.884 ila 43.643) | 32.048 (28.927 ila 34.122) |
| bir modül, sayfa ve 101 satırlık modül | 20.234 (19.420 ila 28.833) | 21.309 (19.621 ila 27.953) | 20.996 (19.801 ila 28.452) | 21.658 (19.744 ila 22.615) |
| bir crate'li bir projenin sayfası | 6.701 (6.395 ila 8.771) | 6.860 (6.445 ila 7.529) | 6.860 (6.345 ila 7.888) | 6.852 (6.619 ila 7.476) |

Medyanların uzaklıkları, yüzde olarak, ilk çalıştırma ve ikinci çalıştırma:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.47, kopyası ona karşı | 0.1.48, kopyası ona karşı | 0.1.48, 0.1.47'ye karşı | 0.1.48, 0.1.47'nin kopyasına karşı |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | +9.60 ve +0.28 | -2.40 ve +0.65 | +6.22 ve -0.40 | -3.09 ve -0.68 |
| 59 satır | +5.01 ve +1.84 | +0.24 ve -1.01 | +2.27 ve +2.24 | -2.62 ve +0.39 |
| 196 satır | +6.34 ve +6.92 | +1.18 ve -1.23 | +3.15 ve +7.76 | -2.99 ve +0.78 |
| bir modül, sayfa ve 101 satırlık modül | +3.76 ve +5.31 | +1.52 ve +3.15 | +3.13 ve +3.77 | -0.61 ve -1.47 |
| bir crate'li bir projenin sayfası | +1.83 ve +2.37 | -0.21 ve -0.12 | +1.13 ve +2.37 | -0.69 ve +0.00 |

-  **Kontrol iki çalıştırmanın hiçbirinde tutmaz.** 0.1.47'nin iki dosyası ilk çalıştırmada yüzde
  9.60'a, ikincisinde yüzde 6.92'ye kadar uzak durur, ikisinde de 196 satır için. Kurala göre iki
  çalıştırma da arama çalıştırmasıdır.
-  **0.1.47 ile 0.1.48 arasında hiçbir fark gösterilmez.** 0.1.48, 0.1.47'nin yüzde 0.40 altı ile
  yüzde 7.76 üstü arasında ve 0.1.47'nin kopyasının yüzde 3.09 altı ile yüzde 0.78 üstü arasında
  durur: 0.1.47'nin kendisine olan uzaklığının içinde. Ne bir kazanç ne bir kayıp ileri sürülür.
-  **Bu iki çalıştırmanın dışlamadığı şey:** kontrolün büyüklüğüne kadar bir fark, küçük sayfalar
  için yaklaşık yüzde 10, 196 satır için yaklaşık yüzde 7.
-  **Bir kol bütün bir çalıştırma boyunca düşük durur, iki kez aynı kol.** Kurulduğu haliyle 0.1.47,
  iki çalıştırmada da her sayfa için kendi kopyasının altında durur. `CONTRIBUTING.md` içindeki
  M19'un anlattığı budur: bir kol bir çalıştırma boyunca, ne baytlarından ne yollarından gelen
  birkaç yüzde taşıyabilir.

### 0.1.48'de düzenlemeden sonraki istek, programlar ve klasörler çaprazlanmış

Yukarıdaki iki çalıştırma tutmadığı için, çalışmadan önce bir deneme daha, okunuşu ve neyin
sayılacağıyla birlikte belirlendi: bir kol bir program ve onun klasörleridir, bu yüzden ikisi
çaprazlandı. Dört program ve dört yer, bir yer bir önbellek klasörü ve sayfaların klasörleridir;
sekiz Latin karesi, böylece 32 turda her program her yerde 8 kez çalıştı; turların sırası, bir tur
içindeki sıra ve kareler önceden yazılan 20270102 tohumuyla çekildi; sayılmayan bir kare, içinde her
program kütüphanesini her yerde hazırladı; önceden olduğu gibi her sayfa için yeniden başlatılan bir
sunucu. Kanıt sayılmak için: 7 satır, 196 satır ve modül için aynı baytlara sahip iki çift de en
fazla yüzde 2 uzak ve aralıkları örtüşür. 2026-12-31, 22:00'den 22:22'ye kadar, sürekli yabancı yük
16.1 ila 17.8, diskin neredeyse hiç baskısı yok (60 s boyunca en fazla yüzde 0.1); yukarıdaki iki
çalıştırmada bu yoktu (`research/2026-12-30-0.1.48/measurement/crossed.txt`).

32 turun medyanı, en düşük ve en yüksekle, milisaniye, az olan daha iyidir:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.47 | 0.1.47, kopya | 0.1.48 | 0.1.48, kopya |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | 5.793 (5.329 ila 8.281) | 5.758 (5.427 ila 7.336) | 5.814 (5.521 ila 7.923) | 5.840 (5.568 ila 7.867) |
| 59 satır | 7.114 (6.704 ila 9.817) | 7.099 (6.770 ila 8.770) | 7.156 (6.765 ila 9.520) | 7.193 (6.810 ila 9.634) |
| 196 satır | 30.271 (28.689 ila 43.315) | 30.319 (28.663 ila 40.974) | 30.319 (28.832 ila 43.849) | 30.474 (28.943 ila 44.068) |
| bir modül, sayfa ve 101 satırlık modül | 21.097 (19.508 ila 28.513) | 21.012 (19.696 ila 28.693) | 21.144 (19.797 ila 29.862) | 21.123 (19.738 ila 29.335) |
| bir crate'li bir projenin sayfası | 6.543 (6.192 ila 8.091) | 6.518 (6.323 ila 8.618) | 6.542 (6.353 ila 8.000) | 6.546 (6.374 ila 8.683) |

Medyanların uzaklıkları, yüzde olarak:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.47, kopyası ona karşı | 0.1.48, kopyası ona karşı | 0.1.48, 0.1.47'ye karşı | 0.1.48, kopya, 0.1.47'nin kopyasına karşı |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | -0.60 | +0.45 | +0.36 | +1.42 |
| 59 satır | -0.21 | +0.52 | +0.59 | +1.32 |
| 196 satır | +0.16 | +0.51 | +0.16 | +0.51 |
| bir modül, sayfa ve 101 satırlık modül | -0.40 | -0.10 | +0.22 | +0.53 |
| bir crate'li bir projenin sayfası | -0.38 | +0.06 | -0.02 | +0.43 |

Her yerin gördüğü 32 turun medyanı, dört programın hepsi üzerinden:

| Düzenlemeden sonraki istek, düzenlenen | yer 0 | yer 1 | yer 2 | yer 3 | en yüksek, en düşüğe karşı, yüzde |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 satır | 5.800 | 5.810 | 5.800 | 5.784 | 0.45 |
| 59 satır | 7.127 | 7.143 | 7.106 | 7.119 | 0.52 |
| 196 satır | 30.500 | 30.214 | 30.128 | 30.438 | 1.23 |
| bir modül, sayfa ve 101 satırlık modül | 21.196 | 21.033 | 21.017 | 21.175 | 0.85 |
| bir crate'li bir projenin sayfası | 6.544 | 6.555 | 6.528 | 6.520 | 0.54 |

-  **Kontrol beşinin hepsi için tutar.** Aynı baytlara sahip iki çift de en fazla yüzde 0.60 uzak
  durur, ve her aralık örtüşür.
-  **0.1.48, 0.1.47'ye karşı:** bir sürümün bir dosyasının ötekinin bir dosyasıyla dört eşleşmesinin
  hepsi üzerinden yüzde 0.02 altı ile yüzde 1.42 üstü arasında. Düzenlemeden sonraki istek için
  hiçbir fark gösterilmez; en yüksek eşleşme, koşul olarak belirlenen yüzde 2'nin altında kalır.
-  **Hiçbir yer ayrı durmaz:** dört yer en fazla yüzde 1.23 farklıdır (196 satır). Bu çalıştırmada
  M19'un etkisi ne bir programla ne bir klasörle ortaya çıktı; diskte baskı olmadan çalıştı, bu
  yüzden yukarıdaki iki çalıştırmada bir kolun yüzde 6 ila 10'unu neyin taşıdığını söylemez.

### 0.1.48'in tam ölçümü

`measure.py` betiğinin her aşaması iki kez çalıştı, her seferinde kendisi için yeniden oluşturulmuş,
kendine ait bir önbellek klasörü olan bir checkout'ta, `eb81b35c` üzerinde: 17:05'ten 17:39'a kadar
bir kontrol ve 17:43'ten 19:16'ya kadar ölçüm, ardından 2026-12-31'de 19:33'ten 20:10'a kadar bir
kontrol ve 20:10'dan 22:00'ye kadar ölçüm. Programlar crates.io'dan kurulduğu haliyle 0.1.47 ve
paketlenmiş crate'inden 0.1.48'dir, aynı uzunlukta yollarda; kontrol, kendi dosyasının bir
kopyasına karşı 0.1.47'dir. 0.1.47 için olduğu gibi
`research/2026-12-30-0.1.47/measurement/measure047.py` üzerinden ve `--load 24` ile başlatıldı.
Günlük, başka süreçlerin her çalıştırmada ne kullandığını adlandırır: ilk ölçümün 30 çalıştırmasında
13.2 ila 15.1 işlemci, ikincininkilerde 13.2 ila 16.2, her kontrolün 12 çalıştırmasında 14.5 ila
15.2 ve 14.1 ila 15.3.

16:14'teki ilk kontrol 11 dakika sonra tek bir tablo olmadan bitti: bu sürümde testlerin
yardımcılarına eklenen bir bekçi, ölçümün başlattığı iki testi bozmuştu (bkz. değişiklik günlüğünde
"Hatalar"). `eb81b35c` içinde, iki testin üç satırında onarıldılar; `src`, `a3d7b138`
durumununkidir, ve ölçülen program paketlenmiş crate'inkidir.

Üç çalıştırmayla kontrol, her çalıştırmadan önce kütüphaneler sayfa önbelleğinden çıkarılarak ilk
ölçümde 25 satırın 10'u, ikincisinde 13'ü için, ve kütüphaneler yeniden yazılarak 13 ve 11'i için
tutar. Kontrolü tutmayan bir satır, ne gösterirse göstersin, bir arama çalıştırmasıdır. Sırayla üç
çalıştırmanın medyanlarının medyanı, en düşük ve en yüksekle, milisaniye, az olan daha iyidir,
kütüphaneler çıkarılarak; ilk ölçüm:

| Ölçüm | Örnek sayısı | 0.1.47, üç çalıştırmanın medyanı | 0.1.48, üç çalıştırmanın medyanı | 0.1.48, 0.1.47'ye karşı, yüzde | aynı program iki kez, yüzde | sayılır |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.368 (7.139 ila 8.829) | 8.605 (7.253 ila 8.649) | +16.8 | +0.4 | kanıt¹ |
| yeni bir sürecin ilk isteği | 20 | 34.675 (33.704 ila 35.495) | 35.410 (34.716 ila 35.776) | +2.1 | +0.8 | kanıt |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.165 (0.160 ila 0.171) | 0.168 (0.167 ila 0.175) | +1.8 | +7.0 | arama çalıştırması |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.351 (6.157 ila 6.357) | 6.417 (6.295 ila 6.743) | +1.0 | -1.6 | kanıt |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.988 (7.492 ila 8.171) | 8.213 (8.042 ila 8.642) | +2.8 | -0.7 | kanıt |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.283 (10.085 ila 10.805) | 10.293 (10.257 ila 11.130) | +0.1 | -0.7 | kanıt |
| fib(27) isteği, yorumlanmış | 30 | 34.406 (34.311 ila 35.773) | 33.149 (32.995 ila 33.297) | -3.7, aralıklar ayrı | +3.4, aralıklar ayrı | arama çalıştırması |
| fib(27) native Rust, süreç içinde | 300 | 0.652 (0.605 ila 0.665) | 0.609 (0.606 ila 0.658) | -6.6 | -7.5 | arama çalıştırması |
| adım sınırının durdurduğu istek | 10 | 533.482 (518.783 ila 548.783) | 536.811 (511.464 ila 561.557) | +0.6 | +1.1, aralıklar ayrı | arama çalıştırması |
| düzenlemeden sonraki istek, 196 satır | 300 | 37.054 (31.819 ila 37.065) | 39.376 (36.508 ila 39.474) | +6.3 | +0.7 | kanıt² |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 25.570 (22.428 ila 25.644) | 26.299 (25.401 ila 26.413) | +2.9 | -6.8 | arama çalıştırması |
| bir kaydı saklayan form (`sync_all`) | 300 | 155.896 (144.906 ila 166.846) | 167.013 (155.849 ila 167.110) | +7.1 | +27.1 | arama çalıştırması |
| zaten saklanmış bir kayıt için form | 300 | 0.423 (0.419 ila 0.459) | 0.418 (0.409 ila 0.439) | -1.2 | +10.0 | arama çalıştırması |
| depodan okunan liste | 300 | 0.402 (0.399 ila 0.435) | 0.414 (0.382 ila 0.418) | +3.0 | +2.8 | arama çalıştırması |
| `doubled.rs` | 2,000 | 0.169 (0.169 ila 0.174) | 0.163 (0.153 ila 0.186) | -3.6 | -10.6 | arama çalıştırması |
| `numbers.rs` | 2,000 | 0.464 (0.457 ila 0.476) | 0.445 (0.440 ila 0.466) | -4.1 | -3.0 | arama çalıştırması |
| `shapes.rs` | 2,000 | 0.376 (0.372 ila 0.411) | 0.362 (0.361 ila 0.370) | -3.7, aralıklar ayrı | -0.5 | kanıt |
| `collections.rs` | 2,000 | 1.071 (1.071 ila 1.077) | 1.046 (1.042 ila 1.067) | -2.3, aralıklar ayrı | -1.7 | kanıt |
| `abstractions.rs` | 2,000 | 0.390 (0.380 ila 0.394) | 0.368 (0.364 ila 0.406) | -5.6 | -2.2 | arama çalıştırması |
| `system.rs` | 2,000 | 0.502 (0.490 ila 0.511) | 0.475 (0.468 ila 0.516) | -5.4 | -2.5 | arama çalıştırması |
| `waiting.rs` | 2,000 | 0.222 (0.219 ila 0.229) | 0.215 (0.211 ila 0.252) | -3.2 | +4.9 | arama çalıştırması |
| `details.rs` | 2,000 | 0.835 (0.830 ila 0.838) | 0.823 (0.811 ila 0.841) | -1.4 | +2.6 | arama çalıştırması |
| `math.rs` | 2,000 | 3.287 (3.254 ila 3.301) | 3.241 (3.170 ila 3.287) | -1.4 | -1.0 | kanıt |
| `integers.rs` | 2,000 | 8.883 (8.705 ila 9.552) | 8.786 (8.764 ila 8.854) | -1.1 | -1.4, aralıklar ayrı | arama çalıştırması |
| `vorgaenge.rs`, `records.rs` ile birlikte | 2,000 | 0.343 (0.342 ila 0.345) | 0.347 (0.336 ila 0.347) | +1.2 | +0.9 | kanıt |

¹ Kontrol tutar, ama uzaklık sürümden gelmez: başlangıcın iki programla da ve öteki tablonun
kontrolünde iki düzeyi vardır, ve satır kütüphaneler yazılarak yüzde -9.7 okur. Düzeylerin ne
olduğu bilinmiyor.

² Kontrol tutar, ama uzaklık sürümden gelmez: kütüphaneler yazılarak aynı satır yüzde -16.5 okur.
Bunlar, nedeni bilinmeyen M19'un iki düzeyidir.

İkinci ölçüm:

| Ölçüm | Örnek sayısı | 0.1.47, üç çalıştırmanın medyanı | 0.1.48, üç çalıştırmanın medyanı | 0.1.48, 0.1.47'ye karşı, yüzde | aynı program iki kez, yüzde | sayılır |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.127 (7.121 ila 7.248) | 7.338 (7.208 ila 8.972) | +3.0 | +2.4 | arama çalıştırması |
| yeni bir sürecin ilk isteği | 20 | 34.273 (34.234 ila 34.425) | 35.177 (34.582 ila 37.028) | +2.6, aralıklar ayrı | +1.4 | kanıt |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.153 (0.146 ila 0.159) | 0.168 (0.165 ila 0.170) | +9.8, aralıklar ayrı | -10.2 | arama çalıştırması |
| düzenlemeden sonraki istek, 7 satır | 300 | 42.363 (6.181 ila 44.652) | 7.192 (6.446 ila 7.917) | -83.0 | +0.4 | kanıt³ |
| düzenlemeden sonraki istek, 59 satır | 300 | 23.040 (7.973 ila 45.960) | 9.010 (8.154 ila 9.982) | -60.9 | +0.2 | kanıt³ |
| düzenlemeden sonraki istek, tip hatası | 300 | 39.769 (9.969 ila 47.383) | 12.697 (10.988 ila 13.064) | -68.1 | +0.1 | kanıt³ |
| fib(27) isteği, yorumlanmış | 30 | 33.568 (33.343 ila 34.997) | 32.934 (32.744 ila 46.048) | -1.9 | +5.0 | arama çalıştırması |
| fib(27) native Rust, süreç içinde | 300 | 0.653 (0.614 ila 0.660) | 0.662 (0.606 ila 0.719) | +1.4 | +7.5 | arama çalıştırması |
| adım sınırının durdurduğu istek | 10 | 539.596 (522.599 ila 540.614) | 536.848 (515.232 ila 621.084) | -0.5 | +3.1 | arama çalıştırması |
| düzenlemeden sonraki istek, 196 satır | 300 | 38.371 (37.531 ila 40.760) | 37.490 (36.032 ila 37.645) | -2.3 | -0.6 | kanıt |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 31.064 (25.739 ila 33.798) | 27.075 (26.003 ila 47.545) | -12.8 | +0.1 | kanıt |
| bir kaydı saklayan form (`sync_all`) | 300 | 178.389 (157.413 ila 255.492) | 225.941 (155.729 ila 245.551) | +26.7 | +15.2, aralıklar ayrı | arama çalıştırması |
| zaten saklanmış bir kayıt için form | 300 | 0.415 (0.408 ila 0.423) | 0.420 (0.408 ila 0.462) | +1.2 | -1.7 | kanıt |
| depodan okunan liste | 300 | 0.390 (0.384 ila 0.394) | 0.384 (0.378 ila 0.462) | -1.5 | -7.3 | arama çalıştırması |
| `doubled.rs` | 2,000 | 0.152 (0.150 ila 0.165) | 0.152 (0.147 ila 0.155) | +0.0 | -5.4 | arama çalıştırması |
| `numbers.rs` | 2,000 | 0.452 (0.447 ila 0.466) | 0.450 (0.442 ila 0.455) | -0.4 | +1.8 | kanıt |
| `shapes.rs` | 2,000 | 0.363 (0.362 ila 0.383) | 0.366 (0.356 ila 0.368) | +0.8 | +1.9, aralıklar ayrı | arama çalıştırması |
| `collections.rs` | 2,000 | 1.066 (1.060 ila 1.082) | 1.033 (1.020 ila 1.047) | -3.1, aralıklar ayrı | +2.5 | arama çalıştırması |
| `abstractions.rs` | 2,000 | 0.379 (0.372 ila 0.393) | 0.371 (0.363 ila 0.376) | -2.1 | +1.9 | kanıt |
| `system.rs` | 2,000 | 0.494 (0.491 ila 0.508) | 0.473 (0.466 ila 0.491) | -4.3 | +3.1 | arama çalıştırması |
| `waiting.rs` | 2,000 | 0.222 (0.212 ila 0.230) | 0.212 (0.207 ila 0.222) | -4.5 | +6.5, aralıklar ayrı | arama çalıştırması |
| `details.rs` | 2,000 | 0.820 (0.819 ila 0.862) | 0.807 (0.794 ila 0.850) | -1.6 | +1.4 | kanıt |
| `math.rs` | 2,000 | 3.327 (3.273 ila 3.377) | 3.225 (3.187 ila 3.284) | -3.1 | -1.2 | kanıt |
| `integers.rs` | 2,000 | 8.883 (8.871 ila 8.988) | 8.768 (8.719 ila 8.836) | -1.3, aralıklar ayrı | +0.0 | kanıt |
| `vorgaenge.rs`, `records.rs` ile birlikte | 2,000 | 0.345 (0.345 ila 0.375) | 0.339 (0.326 ila 0.341) | -1.7, aralıklar ayrı | +0.0 | kanıt |

³ Kontrol tutar, ama uzaklık sürümden gelmez: 0.1.47'nin üç çalıştırmasının ikisinde düzenlemeden
sonraki istekler diski bekledi (7 satır için 6.181 ms'nin yanında 42.363 ve 44.652 ms), ve
0.1.48'in dakikalar sonraki çalıştırmaları beklemedi. Diskin o sırada neden takıldığı bilinmiyor.

-  **Yeni bir sürecin ilk isteği yüzde 2.1 ila 2.6 daha yavaştır.** Kütüphaneler çıkarılarak 34.675
  ms'nin yanında 35.410 ve 34.273 ms'nin yanında 35.177 ms, ikincisi aralıklar ayrı, ve ikinci
  ölçümde kütüphaneler yazılarak 33.708 ms'nin yanında 34.594 ms; kontrol yüzde 0.8, 1.4 ve 0.9 uzak
  durdu. Dördüncü tabloda (ilk ölçüm, kütüphaneler yazılarak) 34.279 ms'nin yanında 34.351, yüzde
  0.2; orada kontrol tutmaz. Yüzde 4'lük eşiğin altında, ve üç kez aynı yönde. Bir neden aranmadı
  (`CONTRIBUTING.md` içinde M20).
-  **fib(27) dört tablonun hepsinde 0.1.47'nin altında durur,** yüzde 1.9 ila 3.7, yukarıdaki
  turlarda olduğu gibi; bu biçimin kontrolü onun için dördün ikisinde tutar (yüzde 1.6 ve 0.1) ve
  öteki ikisinde tutmaz (aynı baytlar arasında yüzde 3.4 ve 5.0).
-  **Süreç başlangıcından portun açılmasına kadar geçen sürenin iki düzeyi vardır,** yaklaşık 7.1
  ila 7.4 ms ve yaklaşık 8.2 ila 8.8 ms, iki programla da ve kontrolde (ilk ölçümde kütüphaneler
  yazılarak aynı baytlar arasında yüzde 10.9). Satırlar kütüphaneler çıkarılarak yüzde +16.8 ve
  +3.0, yazılarak yüzde -9.7 ve +12.7 okur: yön yok. Aşağıdaki `pause` aşaması da bir fark
  göstermez.
-  **İkinci ölçümde 7 satırlık bir düzenlemeden sonraki istek bir kazanç değil, diskin bir
  duraklamasıdır.** 0.1.47 ile üç çalıştırmanın ikisi, üçüncüsü 6.181 ms verirken 42.363 ve 44.652
  ms verdi, tip hatası ise 9.969 ms'nin yanında 39.769 ve 47.383; dakikalar sonra çalıştırılan
  0.1.48 ile 6.446 ila 7.917 ms. Satırlar yüzde -83.0, -60.9 ve -68.1 okur ve sürümler hakkında
  hiçbir şey söylemez.
-  **196 satırlık bir düzenlemeden sonraki istek** kütüphaneler çıkarılarak yüzde +6.3 ve -2.3,
  yazılarak yüzde -16.5 ve -5.3 okur: M19'un iki düzeyi, iki yönde de.
-  **0.1.47'nin 0.1.46'dan yüzde 2.7 daha yavaş bulduğu `integers.rs`,** burada 0.1.47'nin yüzde 1.1
  ve 1.3 altında durur, ikincisi aralıklar ayrı.
-  **Her çalıştırmadan önce kütüphaneler yeniden yazılarak** tablolar, ham çıktının yanında
  `table-a-written.txt` ve `table-b-written.txt` dosyalarındadır.

Tek bir programı ölçen aşamaların ikinci bir kolu ve dolayısıyla bir kontrolü yoktur. İki ölçüm
birlikte, yukarıda adı geçen yük altında:

-  **`endurance`, altı çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 31.4 ila 36.5
  ms, dört sayfada dört istemciyle 37.1 ila 43.4 ms ve her işlemci meşgulken 96.9 ila 105.6 ms
  sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 47.4 ila 67.1 MiB anonim bellek
  tutar; 0.1.47 ise 47.5 ila 65.9 MiB tutmuştu.
-  **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki ölçümde
  de iki programla 43.5 MiB anonim bellek tutar, analiz süreci 0.1.48 ile 105.8 ve 105.1 MiB, 0.1.47
  ile 106.8 ve 105.5 MiB.
-  **Uzun çalıştırma, dört sayfada dört istemci:** 0.1.48 ile 100,000 ve 0.1.47 ile 20,000 hazırlık.
  100,000'den sonra sunucu ve dört analiz süreci 235.0 ve 248.8 MiB anonim bellek tutar, en yüksek
  değer 88,000 hazırlıkta 241.9 MiB ve 96,000 hazırlıkta 251.7 MiB; 0.1.47 ise 2026-12-30'da sonunda
  239.8 MiB ve en fazla 244.9 MiB tutmuştu. 20,000'den sonra 0.1.48 ile 221.4 ve 224.0 MiB, 0.1.47
  ile 245.3 ve 206.4 MiB.
-  **Arayüz, altı çalıştırma:** 8 satırlık sayfanın bir değişikliğinden sonraki ilk istek dört yol
  üzerinden medyanda 5.659 ila 7.087 ms, 196 satırlık sayfanınki 29.025 ila 34.697 ms sürer.
-  **Playground, 15 oturumluk altı çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 18.36 ila 19.23 ms sürer; bir oturumun iki süreci ilk önizlemesinden sonra, 0.1.47'de
  olduğu gibi, 133.4 ila 133.6 MiB tutar. Aşamanın yaptığı gibi, `src` klasörü adayınki olan
  `eb81b35c` checkout'unun release derlemesiyle ölçüldü.
-  **Bir crate'li bir proje, altı çalıştırma:** ilk başlatma bağımlılıkları 413 ila 663 ms'de
  hazırlar, sonraki başlatmalar 135.88 ila 159.51 ms sürer; sayfanın bir değişikliğinden sonraki
  istek medyanda 7.02 ila 7.08 ms, `Cargo.toml` değişikliğinden sonra 133.91 ila 135.63 ms sürer.
  Başka taşma denetimlerine sahip bir paketle ilk hazırlık 713 ila 1,268 ms, sonraki başlatmalar
  247.90 ila 250.66 ms ve `Cargo.toml` değişikliğinden sonraki istek 246.09 ila 248.42 ms sürer.

### 0.1.48'in başlatılması

`pause` aşaması, ilk istekten önceki duraklama başına 15 başlatma, milisaniye cinsinden medyanlar,
az olan daha iyidir, kendine ait bir kontrol olmadan; iki kontrolde 0.1.47'nin iki dosyası
duraklamasız 34.6 ve 34.7 ms ile 33.3 ve 34.2 ms, duraklamayla 22.9 ila 24.8 ms verdi:

| İlk istekten önceki duraklama, s | 0.1.47, ilk ölçüm | 0.1.48, ilk ölçüm | 0.1.47, ikinci ölçüm | 0.1.48, ikinci ölçüm |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 33.7 | 33.6 | 43.9 | 43.9 |
| 0.2 | 22.7 | 23.9 | 29.2 | 27.3 |
| 0.5 | 23.2 | 23.3 | 28.4 | 28.1 |
| 1.0 | 23.7 | 23.3 | 28.6 | 28.5 |

İkinci ölçüm iki program için de daha yüksek bir düzeyde durur. Sürümler arasında hiçbir fark
gösterilmez.

### `cache prune` ile bir kaldırma, sayılmış

Tek bir çalıştırma, ve bütün sınırlarıyla verilir: 0.1.47'nin dört klasörünü içeren bir önbellek
klasöründe debug derlemesinin `cache prune --all` komutu, sistemin her çağrısını yavaşlatan
`strace -c` altında, klasörler sistemin belleğinde sıcakken, 16'lık bir yabancı yük ve 60 s boyunca
önce yüzde 4.5, sonra yüzde 7.1 olan diskin baskısı altında. 1,160 MB'lık 488,461 girdiyi 253.7 s'de
kaldırdı: 148.6 s klasörleri toplamaya ve 105.1 s onları kaldırmaya gitti, saniyede yaklaşık 4,600
girdi (`research/2026-12-30-0.1.48/c27/counted-removal.txt`). 0.1.48'in bir klasör toplanmadan önce
yazdırdığı `removing <folder>` satırı ilk sayı yüzünden oradadır: o olmadan komut 148.6 s boyunca
hiçbir şey söylemedi. Ölçülmedi: diskin son zamanlarda okumadığı klasörlerin, girdileri sayılarak
kaldırılması; böyle bir kaldırma bir kez en az 3,824 s sürdü (`CONTRIBUTING.md` içinde C27).

## 0.1.47

0.1.47, bir sayfanın thread'lerini Linux'ta çalıştırır ve analiz sürecini bellek ayırıcısının iki
arenasıyla başlatır. İkisi de thread'siz bir isteğin yolunda değildir; ikincisi her hazırlığın
yolundadır. 2026-12-30 ve 2026-12-31 tarihlerinde paketlenmiş crate'ten kurulan programla ölçüldü,
2,872,096 bayt, `a24533e9`, `63235edd` ve `d8d96761` commit'lerinin paketlerinden aynı baytlar
(sha256 `8e15968845bb440e`): kurulu programların sırayla turları olarak, düzenlemeden sonraki
isteğin sırayla turları olarak, arenaların değişkeni ayarlanmış ve boş bırakılmış olarak ve
`measure.py` betiğinin her aşamasıyla.

**Makine sakin değildi ve bu bölümün hiçbir sayısı daha eski bir bölümün bir sayısıyla
karşılaştırılamaz.** Ölçümün tamamı boyunca makinenin başka bir kullanıcısı her biri tek çekirdekli
14 süreç çalıştırdı: 32 mantıksal işlemci üzerinde yaklaşık 16'lık sürekli bir yabancı yük. Eski
bölümlerin kuralı, 0.9'un altında bir yük, bir günlük beklemede karşılanamadı. Bu yüzden burada bir
karşılaştırmanın sayılıp sayılmadığına ölçümün kendi içindeki bir kontrol karar verir: aynı program,
aynı baytlara sahip iki dosya olarak, ötekilerle sırayla iki kez çalışır, ve ikisi medyanda en fazla
yüzde 2 uzak durduğunda ve aralıkları örtüştüğünde bir ölçüm kanıt sayılır. Kontrolün tutmadığı
yerde satıra arama çalıştırması denir ve ondan hiçbir sonuç çıkarılmaz. Yalnızca aynı çalıştırmada
ölçülen 0.1.46'ya uzaklık sayılır; mutlak süreler 2026-12-29'dakilerin yaklaşık yüzde 5 üzerindedir.
Yük ve diskin baskısı her 10 s'de bir kaydedildi
(`research/2026-12-30-0.1.47/measurement/load.log`).

### 0.1.47'de sırayla kurulu programlar

| | |
| --- | --- |
| Tarih | 2026-12-30, 21:42'den 22:08'e kadar |
| Donanım | Linux test makinesi, bkz. "Nasıl ölçülür" |
| Programlar | crates.io'dan kuruldukları haliyle 0.1.40 ve 0.1.46; 0.1.46'nın dosyasının bir kopyası; paketlenmiş crate'inden checkout'un dışına kurulan 0.1.47; ve 0.1.46'nın ve 0.1.47'nin yalnızca bir metnin uzunluğunda farklı olan üçer derlemesi (bkz. "Programdaki bir metnin uzunluğunun değeri"), 0.1.47'nin değiştirilmemiş olanı paketlenmiş olanın baytlarıyla |
| Yük | `fib(27)`, 30 istek; adım sınırının sona erdirdiği 5 istek; `/vorgaenge?status=offen` için 300 istek (`vorgaenge.rs`, `records.rs` ile birlikte); her program her turda yeniden başlatıldı |
| Çalıştırmalar | sırayla 15 tur, iki kez, ikincisi ters sırayla; turların medyanlarının medyanı, fib(27) için en düşük ve en yüksek turla |
| Makine | sürekli yabancı yük: ilk geçişte 16.1 ila 21.5, ters sıralı geçişte 15.9 ila 16.3; diskin baskısı 300 s boyunca yüzde 4.0 ila 5.1 (`research/2026-12-30-0.1.47/measurement/`) |

| Program | fib(27), ilk geçiş, ms | ters, ms | adım sınırı, ilk geçiş, ms | ters, ms | `vorgaenge.rs`, ilk geçiş, ms | ters, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| kurulduğu haliyle 0.1.40 | 32.825 (32.456 ila 33.647) | 32.651 (32.461 ila 32.930) | 506.159 | 504.351 | 0.450 | 0.461 |
| kurulduğu haliyle 0.1.46 | 33.274 (32.929 ila 37.881) | 33.149 (32.865 ila 33.640) | 513.670 | 510.594 | 0.455 | 0.457 |
| 0.1.46, aynı dosyanın bir kopyası | 33.199 (32.955 ila 35.259) | 33.071 (32.848 ila 33.418) | 512.501 | 510.877 | 0.456 | 0.458 |
| paketlenmiş crate'inden 0.1.47 | 32.894 (32.663 ila 40.491) | 33.032 (32.662 ila 33.299) | 509.778 | 509.670 | 0.458 | 0.451 |
| derlenmiş 0.1.46, metin değişmemiş | 32.784 (32.538 ila 33.841) | 32.819 (32.568 ila 33.421) | 506.340 | 507.230 | 0.451 | 0.459 |
| derlenmiş 0.1.46, metin daha uzun | 33.099 (32.780 ila 38.345) | 33.035 (32.850 ila 33.628) | 510.587 | 510.309 | 0.447 | 0.457 |
| derlenmiş 0.1.46, metin daha kısa | 32.698 (32.447 ila 38.756) | 32.574 (32.301 ila 32.957) | 504.659 | 502.528 | 0.457 | 0.459 |
| derlenmiş 0.1.47, metin değişmemiş | 33.036 (32.730 ila 40.125) | 32.889 (32.622 ila 33.696) | 509.902 | 510.038 | 0.448 | 0.458 |
| derlenmiş 0.1.47, metin daha uzun | 32.945 (32.624 ila 45.679) | 32.787 (32.423 ila 33.338) | 510.322 | 505.641 | 0.455 | 0.459 |
| derlenmiş 0.1.47, metin daha kısa | 33.119 (32.596 ila 42.052) | 32.906 (32.684 ila 33.447) | 513.738 | 509.676 | 0.452 | 0.458 |

-  **Kontrol tutar.** 0.1.46'nın iki dosyası fib(27) için iki geçişte de yüzde 0.2 uzak durur
  (33.274 ve 33.199 ms, 33.149 ve 33.071 ms), adım sınırı için yüzde 0.2 ve 0.1; 0.1.47'nin iki
  dosyası fib(27) için yüzde 0.4 uzak durur (32.894 ve 33.036 ms, 33.032 ve 32.889 ms), adım sınırı
  için yüzde 0.02 ve 0.07. Bütün aralıklar örtüşür.
-  **fib(27):** 0.1.47, kurulduğu haliyle 0.1.46'nın yüzde 1.1 ve 0.4 altında, sabit sürüm 0.1.40'ın
  yüzde 0.2 ve 1.2 üzerindedir.
-  **Adım sınırının durdurduğu istek:** 0.1.46'nın yüzde 0.8 ve 0.2 altında, 0.1.40'ın yüzde 0.7 ve
  1.1 üzerinde.
-  **Bir metnin uzunluğu sürüm kadar kaydırır.** 0.1.46'nın üç derlemesi fib(27) için 32.574 ila
  33.099 ms sürer, en düşükle en yüksek arasında yüzde 1.6; 0.1.47'nin üç derlemesi 32.787 ila
  33.119 ms sürer, yüzde 1.0, neredeyse aynı aralık. Bu ölçümün söyleyebileceği bir fark yok, ve
  hepsi yüzde 4'lük eşiğin çok altında.
-  **`vorgaenge.rs`:** her programla aynı 9957 adımla 0.447 ila 0.461 ms.
-  İlk geçişin tek tek turları yüksek durur, fib(27) için 45.679 ms'ye ve adım sınırında 732.204
  ms'ye kadar: yük 21:44 ile 21:47 arasında 16'dan 21.5'e çıktı. Turların medyanları bunlardan
  kaymaz.

### 0.1.47'de sırayla düzenlemeden sonraki istek

Aşağıdaki tam ölçüm, bu yük altında iki sürümün düzenlemeden sonraki isteğini birbirinden ayıramadı:
üç çalıştırmayla aynı program 196 satır için kendisinden yüzde 2.0 uzak durdu, aralıklar ayrıydı. Bu
yüzden bu istek sırayla turlar olarak ölçüldü ve bu iki deneme sürdü. İkisi de verilir.

| | |
| --- | --- |
| Tarih | 2026-12-31, 02:23'ten 02:41'e kadar |
| Programlar | kurulduğu haliyle 0.1.46, dosyasının bir kopyası, paketlenmiş crate'inden 0.1.47 ve 0.1.47'nin aynı baytlara sahip derlemesi; her biri aynı uzunlukta bir yola kopyalandı (`bin/arm-a/rusterpret` ila `bin/arm-d/rusterpret`) |
| Yük | `doubled.rs` (7 satır), `scope.rs` (59 satır) ve `abstractions.rs` (196 satır) dosyalarının bir düzenlemesinden sonra 100'er istek; `vorgaenge.rs` yanında `records.rs` dosyasının bir düzenlemesinden sonra 100; `research/2026-12-04-first-crate/` projesinin sayfasının bir düzenlemesinden sonra 20; her turda üçünün her biri için yeniden başlatılan bir sunucu; bütün programlar için sayfanın tek bir klasörü, önbellek klasörleri aynı uzunlukta adlarla |
| Çalıştırmalar | sayılmayan bir tur, ardından tek parça halinde 30 tur; dört programın sırası her turda yeniden çekildi, tohum 20261231 çalıştırmadan önce yazıldı; turların medyanlarının medyanı, en düşük ve en yüksek turla |
| Makine | sürekli yabancı yük 15.9 ila 17.3; diskin baskısı 300 s boyunca yüzde 3.5 ila 4.6 (`research/2026-12-30-0.1.47/measurement/edits/`) |

| Düzenlemeden sonraki istek, düzenlenen | 0.1.46, ms | 0.1.46, kopya, ms | 0.1.47, ms | 0.1.47, aynı baytlar, ms |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | 5.598 (5.506 ila 6.040) | 5.583 (5.473 ila 6.046) | 5.597 (5.365 ila 6.066) | 5.566 (5.388 ila 6.073) |
| 59 satır | 6.846 (6.735 ila 7.544) | 6.814 (6.708 ila 7.590) | 6.834 (6.714 ila 7.420) | 6.813 (6.704 ila 7.548) |
| 196 satır | 29.038 (28.654 ila 35.237) | 28.907 (28.467 ila 33.510) | 29.022 (28.634 ila 33.839) | 28.952 (28.460 ila 34.000) |
| bir modül, sayfa ve 101 satırlık modül | 19.798 (19.518 ila 23.189) | 19.680 (19.429 ila 23.378) | 19.860 (19.441 ila 23.300) | 19.809 (19.355 ila 23.263) |
| bir crate'li bir projenin sayfası | 6.400 (6.236 ila 6.968) | 6.346 (6.238 ila 6.903) | 6.368 (6.269 ila 6.923) | 6.340 (6.275 ila 6.933) |

Medyanların uzaklıkları, yüzde olarak:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.46, kopyasına karşı | 0.1.47, aynı baytlara karşı | 0.1.47, 0.1.46'ya karşı |
| --- | ---: | ---: | ---: |
| 7 satır | -0.27 | -0.56 | -0.02 |
| 59 satır | -0.46 | -0.30 | -0.17 |
| 196 satır | -0.45 | -0.24 | -0.06 |
| bir modül, sayfa ve 101 satırlık modül | -0.60 | -0.26 | +0.31 |
| bir crate'li bir projenin sayfası | -0.84 | -0.44 | -0.50 |

-  **Kontrol beşinin hepsi için tutar.** Aynı baytlara sahip iki çift de birbirinden yüzde 1'den az
  uzak durur ve her aralık örtüşür.
-  **0.1.47, 0.1.46'ya karşı:** yüzde 0.50 altı ile yüzde 0.31 üstü arasında, aynı programın
  kendisinden farkından daha az. Düzenlemeden sonraki istek için yüzde 2'lik eşiğin altında.
-  **İlk deneme tutmadı ve nedeni gösterilmedi.** 00:47 ile 01:07 arasında aynı dört program farklı
  uzunluklardaki kendi yollarından çalıştı; kolların adları `pub046`, `pub046-same`, `cand047` ve
  `c47` idi, kol başına sayfanın bir klasörü, sabit bir sırayla 15 tur ve ters sırayla 15 tur. Aynı
  baytlar yüzde 3 ila 8 uzak durdu, ve bu tesadüf değildi: iki sırada da ve tur ardından tur aynı
  iki kol yüksek, aynı iki kol düşük durdu, her sürümden biri (aşağıdaki tablo). Adları aynı
  uzunlukta olan kollarla başka bir sırada, 01:08'de 8 tur, 0.1.46'nın iki dosyası birlikte durdu (7
  satır için 6.156 ve 6.151 ms) ve 0.1.47'nin ikisi yüzde 4.6 uzak durdu (5.901 ve 6.172 ms), hepsi
  üçüncü, daha yüksek bir düzeyde, 196 satır için 34.1 ila 35.2 ms. Aynı uzunlukta yollarla,
  sayfanın tek bir klasörüyle ve çekilmiş bir sırayla uzaklık kayboldu. Bu, bir yolun uzunluğuna bir
  neden olarak uyar; yalnız başına değiştirilmedi ve ileri sürülmez.
-  **Düzey zamanla da değişir, bütün programlar için birlikte.** 30 turda 196 satırlık bir
  düzenlemeden sonraki istek, kurulduğu haliyle 0.1.46 ile 1'den 5'e kadar olan turlarda 31.9 ila
  35.2 ms, 6'dan 23'e kadar olan turlarda 28.7 ila 29.1 ms ve 24 ile 27 arasındaki turlardan üçünde
  33.6 ila 34.0 ms sürdü; öteki üç program aynı turlarda kaydı. Görüldü, incelenmedi
  (`CONTRIBUTING.md` içinde M19).

İlk deneme, 15 turun medyanları, milisaniye, ilk geçiş ve ters, kanıt değil:

| Düzenlemeden sonraki istek, düzenlenen | 0.1.46 | 0.1.46, kopya | 0.1.47 | 0.1.47, aynı baytlar |
| --- | ---: | ---: | ---: | ---: |
| 7 satır | 5.899 ve 6.026 | 5.622 ve 5.679 | 5.640 ve 5.684 | 5.910 ve 6.007 |
| 59 satır | 7.204 ve 7.611 | 6.842 ve 6.956 | 6.846 ve 7.139 | 7.249 ve 7.544 |
| 196 satır | 30.651 ve 34.687 | 29.194 ve 32.231 | 29.241 ve 32.291 | 30.901 ve 33.350 |
| bir modül, sayfa ve 101 satırlık modül | 21.531 ve 23.691 | 19.975 ve 21.999 | 20.101 ve 20.591 | 21.576 ve 23.149 |
| bir crate'li bir projenin sayfası | 6.599 ve 6.789 | 6.419 ve 6.640 | 6.385 ve 6.471 | 6.629 ve 6.755 |

### 0.1.47'nin tam ölçümü

2026-12-30 23:17'den 2026-12-31 00:47'ye kadar, 22:42'den 23:16'ya kadar süren bir kontrolden sonra
ölçüldü. `measure.py` betiğinin her aşaması iki program kurulu olarak çalıştı: tek satırlık kurulum
betiğiyle crates.io'dan 2,839,256 baytlık 0.1.46 ve paketlenmiş crate'inden 2,872,096 baytlık
0.1.47. `measure.py`, başka süreçlerin 0.25 işlemciden fazlasını kullandığı bir çalıştırmayı yineler
ve 0.9'un altında bir yük bekler; 16'lık sürekli bir yük altında hiçbir yineleme daha sakin bir
çalıştırma bulmaz. Bu yüzden iki sınırı da 24'e ayarlayan ve başka hiçbir şeyi değiştirmeyen
`research/2026-12-30-0.1.47/measurement/measure047.py` üzerinden ve `--load 24` ile başlatıldı.
Günlüğü, başka süreçlerin her çalıştırmada ne kullandığını adlandırır: ölçümün 30 çalıştırmasında
13.1 ila 14.2 işlemci, kontrolün 12 çalıştırmasında 14.1 ila 14.9. Yük, her işlemciyi kendisi
yükleyen (41.0'a kadar) `endurance` aşaması dışında 16.1 ila 20.5, diskin baskısı 300 s boyunca
yüzde 2.9 ila 6.7 idi.

Kontrol, iki programı karşılaştıran aşamalar için, kurulduğu haliyle 0.1.46 ile dosyasının bir
kopyasına karşı aynı ölçümdür. Sütunu, aynı programın kendisinden ne kadar uzak durduğunu söyler. Üç
çalıştırmayla, her çalıştırmadan önce kütüphaneler sayfa önbelleğinden çıkarılarak 25 satırın 13'ü
için ve her çalıştırmadan önce kütüphaneler yeniden yazılarak 25 satırın 7'si için tutar: birkaç
milisaniyelik hesaplama satırları tutar, 1 ms'nin altındaki satırlar, diskin satırları ve daha büyük
düzenlemeler tutmaz. Kontrolü tutmayan bir satır, ne gösterirse göstersin, bir arama
çalıştırmasıdır. Sırayla üç çalıştırmanın medyanlarının medyanı, en düşük ve en yüksekle,
milisaniye, kütüphaneler çıkarılarak:

| Ölçüm | Örnek sayısı | 0.1.46, üç çalıştırmanın medyanı | 0.1.47, üç çalıştırmanın medyanı | 0.1.47, 0.1.46'ya karşı, yüzde | aynı program iki kez, yüzde | sayılır |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.157 (7.133 ila 7.193) | 7.168 (7.120 ila 7.241) | +0.2 | +0.5 | kanıt |
| yeni bir sürecin ilk isteği | 20 | 35.744 (35.663 ila 35.826) | 34.370 (34.247 ila 34.450) | -3.8, aralıklar ayrı | +0.6 | kanıt |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.156 (0.148 ila 0.170) | 0.162 (0.151 ila 0.181) | +3.8 | +2.5 | arama çalıştırması |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.183 (6.018 ila 6.209) | 6.188 (6.060 ila 6.364) | +0.1 | -1.0 | kanıt |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.608 (7.604 ila 7.848) | 7.833 (7.764 ila 8.001) | +3.0 | +0.9 | kanıt |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.234 (9.970 ila 10.298) | 10.486 (9.888 ila 10.646) | +2.5 | +1.6 | kanıt |
| fib(27) isteği, yorumlanmış | 30 | 32.976 (32.878 ila 33.139) | 32.780 (32.408 ila 33.127) | -0.6 | +0.2 | kanıt |
| fib(27) native Rust, süreç içinde | 300 | 0.655 (0.637 ila 0.660) | 0.643 (0.630 ila 0.643) | -1.8 | +2.9 | arama çalıştırması |
| adım sınırının durdurduğu istek | 10 | 512.532 (509.059 ila 521.020) | 512.989 (510.328 ila 535.971) | +0.1 | +0.4 | kanıt |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.192 (32.301 ila 35.926) | 35.263 (31.867 ila 36.041) | +0.2 | +2.0, aralıklar ayrı | arama çalıştırması |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 22.601 (22.528 ila 24.199) | 24.262 (22.299 ila 24.668) | +7.3 | +2.1 | arama çalıştırması |
| bir kaydı saklayan form (`sync_all`) | 300 | 155.964 (133.894 ila 167.208) | 156.031 (144.842 ila 167.110) | +0.0 | +39.8 | arama çalıştırması |
| zaten saklanmış bir kayıt için form | 300 | 0.433 (0.423 ila 0.435) | 0.410 (0.403 ila 0.425) | -5.3 | -2.7 | arama çalıştırması |
| depodan okunan liste | 300 | 0.399 (0.387 ila 0.414) | 0.398 (0.396 ila 0.487) | -0.3 | -3.3, aralıklar ayrı | arama çalıştırması |
| `doubled.rs` | 2,000 | 0.172 (0.142 ila 0.182) | 0.148 (0.145 ila 0.166) | -14.0 | -5.7 | arama çalıştırması |
| `numbers.rs` | 2,000 | 0.468 (0.444 ila 0.469) | 0.447 (0.445 ila 0.451) | -4.5 | +2.0 | kanıt |
| `shapes.rs` | 2,000 | 0.381 (0.356 ila 0.387) | 0.359 (0.358 ila 0.362) | -5.8 | +1.7 | kanıt |
| `collections.rs` | 2,000 | 1.052 (1.041 ila 1.065) | 1.061 (1.052 ila 1.085) | +0.9 | -0.8 | kanıt |
| `abstractions.rs` | 2,000 | 0.387 (0.369 ila 0.396) | 0.369 (0.366 ila 0.370) | -4.7 | -2.1 | arama çalıştırması |
| `system.rs` | 2,000 | 0.495 (0.482 ila 0.507) | 0.483 (0.478 ila 0.486) | -2.4 | +1.0 | kanıt |
| `waiting.rs` | 2,000 | 0.224 (0.194 ila 0.226) | 0.202 (0.191 ila 0.210) | -9.8 | -10.3 | arama çalıştırması |
| `details.rs` | 2,000 | 0.823 (0.814 ila 0.845) | 0.826 (0.820 ila 0.842) | +0.4 | +0.0 | kanıt |
| `math.rs` | 2,000 | 3.267 (3.202 ila 3.280) | 3.297 (3.243 ila 3.352) | +0.9 | -2.1 | arama çalıştırması |
| `integers.rs` | 2,000 | 8.732 (8.728 ila 8.827) | 8.972 (8.906 ila 9.013) | +2.7, aralıklar ayrı | -0.8 | kanıt |
| `vorgaenge.rs`, `records.rs` ile birlikte | 2,000 | 0.341 (0.324 ila 0.352) | 0.331 (0.330 ila 0.332) | -2.9 | -5.2 | arama çalıştırması |

-  **Yeni bir sürecin ilk isteği daha hızlıdır,** 35.744 ms'nin yanında 34.370 ms, aralıklar ayrı,
  yüzde 3.8; aynı program kendisinden yüzde 0.6 uzak durdu. Kütüphaneler yeniden yazılarak 35.189
  ms'nin yanında 33.324, yüzde 5.3, yüzde 1.0'lık bir kontrolle. Bir neden aranmadı; iki arena bu
  yoldaki tek değişikliktir.
-  **`integers.rs` daha yavaştır,** 8.732 ms'nin yanında 8.972 ms, aralıklar ayrı, yüzde 2.7, ve
  kütüphaneler yazılarak 8.805 ms'nin yanında 9.005, yüzde 2.3; kontrol yüzde 0.8 altında ve yüzde
  1.9 üzerinde durdu. Yüzde 4'lük eşiğin altında, ve aynı yorumlayıcıyı çalıştıran fib(27) ve adım
  sınırı yüzde 0.6 altında ve yüzde 0.1 üzerinde durur. Hiçbir neden ileri sürülmez.
-  **Bir kaydı saklayan form**, üç çalıştırmanın bu yük altında ne değer taşıdığını gösterir: aynı
  program üç çalıştırmanın medyanında 111.557 ve 155.910 ms sürdü, yüzde 39.8 uzak, tek
  çalıştırmalar 111.5 ile 156.0 ms arasında.
-  **Düzenlemeden sonraki istekler** 7 satır ve tip hatası için burada kanıttır ve yüzde 0.1 ve 2.5
  üzerinde durur; 59 satır örtüşen aralıklarla yüzde 3.0 üzerinde, kütüphaneler yazılarak yüzde 0.5
  üzerinde durur. Yukarıdaki sırayla turlar bu soru için yapıldı ve en fazla yüzde 0.31 verir.
-  **Her çalıştırmadan önce kütüphaneler yeniden yazılarak** kontrol 7 satır için tutar; tablo, ham
  çıktının yanında `main-pairs-written.txt` dosyasındadır. Bu satırlardan yeni bir sürecin ilk
  isteği aralığı ayrı olarak altta, `collections.rs` (yüzde 3.6) ve `integers.rs` (yüzde 2.3)
  aralıkları ayrı olarak üstte durur.

Tek bir programı ölçen aşamaların ikinci bir kolu ve dolayısıyla bir kontrolü yoktur. Her birinin
yanında adı geçen yük altında çalıştılar ve 0.1.46'nın sayılarının yanında yalnızca bu notla
dururlar:

-  **`endurance`, üç çalıştırma, kontrolsüz, yük 16.2 ila 41.0:** 196 satırlık bir hazırlık medyanda
  bir istemciyle 31.2 ila 34.7 ms, dört sayfada dört istemciyle 40.3 ila 41.6 ms ve her işlemci
  meşgulken 98.0 ila 101.3 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 47.5 ila
  65.9 MiB anonim bellek tutar; 0.1.46 ise 2026-12-29'da 63.2 ila 63.8 MiB tutmuştu.
-  **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle, kontrolsüz, yük 19.3 ila
  19.9:** sunucu sonunda iki programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.47 ile
  105.8 MiB, 0.1.46 ile 132.4 MiB.
-  **Uzun çalıştırma, dört sayfada dört istemci, kontrolsüz, yük 19 ila 21:** 0.1.47 ile 100,000 ve
  0.1.46 ile 20,000 hazırlık. 20,000'den sonra analiz süreçleri birlikte 186.6 MiB anonim bellek
  tutar, 0.1.46 ise 337.5 MiB, ve 100,000'den sonra 212.4 MiB; sunucuyla birlikte 212.4, 363.1 ve
  239.8 MiB. Sunucunun ve dört analiz sürecinin en yüksek değeri 40,000 hazırlıkta 244.9 MiB idi.
  Bu, iki arenayı kendisi ayarlayan 0.1.47 programıdır ve değişkenin elle ayarlandığı aşağıdaki dört
  çalıştırmayla uyuşur.
-  **Arayüz, üç çalıştırma, kontrolsüz, yük 20.8:** 8 satırlık sayfanın bir değişikliğinden sonraki
  ilk istek, dört yol ve üç çalıştırma üzerinden medyanda 6.029 ila 7.107 ms sürer; 0.1.46 ise sakin
  bir makinede 5.976 ila 6.633 ms vermişti.
-  **Playground, 15 oturumluk üç çalıştırma, kontrolsüz, yük 16.8:** bir kaydetmeden önizlemenin onu
  göstermesine kadar medyanda 18.81 ila 21.22 ms sürer; bir oturumun iki süreci ilk önizlemesinden
  sonra 133.4 ila 133.6 MiB tutar, 0.1.46 ise 131.1 ila 131.2 MiB tutmuştu. Aşamanın yaptığı gibi,
  `src` klasörü adayınki olan `4cd32035` checkout'unun release derlemesiyle ölçüldü.
-  **Bir crate'li bir proje, üç çalıştırma, kontrolsüz, yük 16.5:** ilk başlatma bağımlılıkları 562
  ila 1,928 ms'de hazırlar, sonraki başlatmalar 134.59 ila 136.11 ms sürer; sayfanın bir
  değişikliğinden sonraki istek medyanda 7.06 ila 7.08 ms, `Cargo.toml` değişikliğinden sonra 132.88
  ila 134.29 ms sürer. Başka taşma denetimlerine sahip bir paketle ilk hazırlık 824 ila 876 ms,
  sonraki başlatmalar 248.82 ila 249.96 ms ve `Cargo.toml` değişikliğinden sonraki istek 246.46 ila
  248.14 ms sürer. İlk hazırlık cargo'yu ve derleyicilerini yabancı yükün yanında çalıştırır; 0.1.46
  bunun için sakin bir makinede 435 ila 443 ms sürmüştü ve ikisi burada sırayla çalıştırılmadı.

### 0.1.47'nin başlatılması

Süreç başlangıcından portun açılmasına kadar, yukarıdaki tabloda 7.157 ms'nin yanında 7.168 ms
sürer. `pause` aşaması, ilk istekten önceki duraklama başına 15 başlatma, milisaniye cinsinden
medyanlar, kontrolsüz, yük 16.2; kontrolde 0.1.46'nın iki dosyası duraklamasız 34.9 ve 35.5 ms,
duraklamayla 24.9 ila 25.6 ms verdi:

| İlk istekten önceki duraklama, s | 0.1.46 | 0.1.47 |
| ---: | ---: | ---: |
| 0.0 | 35.8 | 34.9 |
| 0.2 | 25.5 | 24.4 |
| 0.5 | 25.5 | 24.5 |
| 1.0 | 26.0 | 24.3 |

### 0.1.47 ile iki arenanın zaman olarak bedeli

0.1.46, arenaların bir sınırının bedelini elle ayarlanan değişkenle ölçtü. Burada adayın kendisi
sırayla üç ayarda ölçüldü: değişken sunucunun ortamında ayarlı değil, böylece Rusterpret iki arena
ayarlar (iki kez, A ve B, kontrol), ve değişken işletmeci tarafından boş ayarlanmış; boş değer
analiz sürecine değişmeden ulaşır ve hiçbir şeyi sınırlamaz. 2026-12-30, 22:11'den 22:39'a kadar,
sırayla 15 tur ve ters sırayla 15 tur, `research/2026-12-30-0.1.47/measurement/arenas047.py` ile;
yük 18.6 ila 20.8, bunun yaklaşık 4'ünü ölçümün kendisi yapar, diskin baskısı 300 s boyunca yüzde
2.9 ila 4.5. Turların medyanı, en düşük ve en yüksekle:

| Ölçüm | Sıra | Rusterpret'in ayarladığı, A | işletmeciden boş | Rusterpret'in ayarladığı, B | A, B'ye karşı, yüzde |
| --- | --- | ---: | ---: | ---: | ---: |
| en büyük programın yanında 196 satırlık bir sayfanın düzenlemesinden sonraki istek, ms | ilk | 34.31 (29.94 ila 35.13) | 34.36 (33.21 ila 35.38) | 34.48 (30.51 ila 35.11) | 0.5 |
| en büyük programın yanında 196 satırlık bir sayfanın düzenlemesinden sonraki istek, ms | ters | 30.89 (29.63 ila 34.90) | 31.16 (29.80 ila 35.13) | 30.73 (30.13 ila 35.20) | 0.5 |
| en büyük program için ilk istek, ms | ilk | 113.19 (103.62 ila 118.03) | 116.48 (114.87 ila 120.79) | 112.62 (103.83 ila 120.05) | 0.5 |
| en büyük program için ilk istek, ms | ters | 109.28 (102.05 ila 119.87) | 111.84 (104.81 ila 131.08) | 105.12 (101.56 ila 131.87) | 4.0 |
| bir crate'li bir projenin sayfasının düzenlemesinden sonraki istek, ms | ilk | 6.62 (6.32 ila 7.07) | 6.69 (6.47 ila 7.27) | 6.96 (6.48 ila 7.37) | 5.2 |
| bir crate'li bir projenin sayfasının düzenlemesinden sonraki istek, ms | ters | 6.65 (6.43 ila 7.17) | 6.71 (6.57 ila 7.31) | 6.75 (6.52 ila 7.19) | 1.5 |
| saniye başına hazırlık, dört sayfada dört istemci | ilk | 95.17 (89.25 ila 97.17) | 94.98 (91.80 ila 97.03) | 95.30 (88.71 ila 99.19) | 0.1 |
| saniye başına hazırlık, dört sayfada dört istemci | ters | 92.33 (85.38 ila 97.15) | 93.45 (89.89 ila 96.62) | 92.19 (86.74 ila 98.12) | 0.2 |
| saniye başına hazırlık, sekiz sayfada sekiz istemci | ilk | 94.41 (90.35 ila 95.77) | 91.85 (89.59 ila 94.87) | 93.94 (92.54 ila 96.76) | 0.5 |
| saniye başına hazırlık, sekiz sayfada sekiz istemci | ters | 92.95 (90.95 ila 95.18) | 90.74 (86.08 ila 93.05) | 91.52 (90.22 ila 97.16) | 1.6 |

-  **Kontrol, beşin üçü için iki sırada da tutar:** düzenlemeden sonraki istek ve birkaç istemcili
  iki ölçüm. En büyük programın ilk isteği için ilk sırada tutar (yüzde 0.5) ve ters sırada tutmaz
  (yüzde 4.0), crate'li proje için ters sırada tutar (yüzde 1.5) ve ilk sırada tutmaz (yüzde 5.2);
  bu iki yarı arama çalıştırmasıdır.
-  **Düzenlemeden sonraki istek:** 34.31 ve 34.48 ms'nin yanında 34.36, ve 30.89 ve 30.73 ms'nin
  yanında 31.16 ms. Uzaklık yok.
-  **En büyük programın ilk isteği, ilk sıra:** iki arenayla 112.62 ve 113.19 ms, sınırsız 116.48
  ms, sınır olmadan yüzde 2.9 ila 3.4 daha fazla; aralıklar örtüşür.
-  **Sekiz sayfada sekiz istemci:** iki arenayla saniyede 94.41 ve 93.94 hazırlık, sınırsız 91.85,
  ve 90.74'ün yanında 92.95 ve 91.52. Saniye başına hazırlık olarak okunduğunda sınır burada yüzde
  0.9 ila 2.8 daha hızlıdır, daha yavaş değil; kontrol yüzde 0.5 ve 1.6'te durur.
-  **Açık bir bedel yok.** Bu ölçümdeki hiçbir şey iki arenanın zamana mal olduğunu göstermez.
  Dışlayamadığı şey, aynı anda sekiz hazırlıkta iki yönden birinde küçük bir farktır.
-  **Düzenlemeden sonraki isteğin iki düzeyi var.** Medyanı ilk sırada 34.3 ila 34.5 ms, ters sırada
  30.7 ila 31.2 ms, ikisinde de yaklaşık 30 ila 35 ms'lik aynı aralıkla. Görüldü, incelenmedi (M19).

### Linux'ta analiz süreci için iki arena

0.1.46, analiz sürecinde glibc'nin arenalarını sınırlamanın zaman olarak neye mal olduğunu ölçtü ve
iki arenanın hiçbir şeye mal olmadığını buldu (0.1.46 altında "Analiz sürecinin arenaları"). O
kuralın ikinci kısmı açık kalmıştı: iki arenayla ve arenasız 100,000 hazırlıktan sonraki bellek.
2026-12-30 tarihinde 11:02'den 12:39'a kadar, tek satırlık kurulum betiğiyle kurulduğu haliyle 0.1.46
ile (2,839,256 bayt), `measure.py` betiğinin `long` aşamasıyla ölçüldü: dört sayfada dört istemci,
her hazırlık 196 satırlık bir sayfanın bir düzenlemesi, çalıştırma başına 100,000 hazırlık, bellek
her 4,000'den sonra okundu. `MALLOC_ARENA_MAX` sunucu için ayarlandı ve böylece dört analiz süreci
tarafından devralındı. Hiçbiri, 2, 2, hiçbiri sırasıyla dört çalıştırma
(`research/2026-12-30-0.1.47/arenas/memory/`). Anonim bellek, MiB:

| Çalıştırma | tek bir analiz süreci, en yüksek | sunucu ve dört analiz süreci, en yüksek | sunucu ve dört analiz süreci, sonda |
| --- | ---: | ---: | ---: |
| sınırsız, birinci | 124.0 | 469.2 | 355.7 |
| `MALLOC_ARENA_MAX=2`, birinci | 56.7 | 247.9 | 200.8 |
| `MALLOC_ARENA_MAX=2`, ikinci | 56.9 | 243.2 | 239.2 |
| sınırsız, ikinci | 110.0 | 431.6 | 430.5 |

İki arenayla sunucu ve dört analiz süreci en fazla 243.2 ve 247.9 MiB, sınırsız 431.6 ve 469.2 MiB
tuttu: yüzde 43 ila 48 daha az, ve iki arenalı hiçbir çalıştırma arenasız bir çalıştırmaya ulaşmadı.
Tek bir analiz süreci 110.0 ve 124.0 MiB'a karşı en fazla 56.9 MiB tuttu.

Bu dört çalıştırmanın süreleri sayılmaz ve verilmez: makinenin yükünü başka bir kullanıcının işi
tuttu, çalıştırmaların sonlarında 17 ila 28. Diskin baskısı 300 s boyunca yüzde 5 ila 22'ydi.
Sınırsız ilk bir çalıştırma durduruldu ve dördün arasında değildir, çünkü yanında önbelleğini içeren
bir klasör siliniyordu.

Kurala göre iki, zaman olarak bedeli olmayan en küçük arena sayısıdır ve belleğin yüzde 43 ila 48'ini
alır. Bu yüzden 0.1.47'den itibaren sunucu analiz sürecini Linux'ta, değişken kendi ortamında ayarlı
değilse `MALLOC_ARENA_MAX=2` ile başlatır. İşletmecinin ayarladığı bir değer, boş bir değer de,
analiz sürecine değişmeden ulaşır. Bellek, 0.1.47'nin programıyla değil, 0.1.46 için elle ayarlanan
değişkenle ölçüldü; bir değişiklikten sonraki ilk isteğin adayın kendisiyle neye mal olduğu bu
sürümün turlarındadır. macOS'ta hiçbir şey ayarlanmaz: orada bu değişkenle hiçbir şey ölçülmedi.

## 0.1.46

0.1.46, sunucunun başlatılmasında açık dosya sınırını yükseltir, aynı süreç numarasına sahip sona
ermiş bir sunucunun önbellek klasöründe bıraktıklarını kaldırır ve cargo'yu başlatan kabuğun
`--analysis-memory` sınırını ayarlamasını sağlar. Bunların hiçbiri yorumlayıcının yolunda değildir;
sonuncusu cargo'nun her çağrısının yolundadır. `src` klasörü aday `88d3e346` ile aynı olan
`a17d97c7` üzerinde ölçüldü: kurulu programların sırayla turları olarak, cargo için sınırın bedeli
olarak, `measure.py` betiğinin her aşamasıyla ve 0.1.45'in açık bıraktığı analiz sürecinin
arenalarıyla.

### 0.1.46'da sırayla kurulu programlar

| | |
| --- | --- |
| Tarih | 2026-12-29, 20:27'den 20:33'e kadar |
| Donanım | Linux test makinesi, bkz. "Nasıl ölçülür" |
| Programlar | crates.io'dan kuruldukları haliyle 0.1.40 ve 0.1.45, 0.1.46 ise `a17d97c7` commit'inin paketlenmiş crate'inden checkout'un dışına kuruldu, 2,839,176 bayt, checkout'un bir release derlemesiyle aynı baytlar |
| Yük | `fib(27)`, 30 istek; adım sınırının sona erdirdiği 5 istek; `/vorgaenge?status=offen` için 300 istek (`vorgaenge.rs`, `records.rs` ile birlikte); her program her turda yeniden başlatıldı |
| Çalıştırmalar | sırayla 15 tur, iki kez, ikincisi ters sırayla; turların medyanlarının medyanı |
| Makine | sakin: yük 0.93 ila 1.96, diskin baskısı en fazla yüzde 9.3, 300 s boyunca (`research/2026-12-29-0.1.46/rounds/`) |

| Program | fib(27), ilk geçiş, ms | ters, ms | adım sınırı, ilk geçiş, ms | ters, ms | `vorgaenge.rs`, ilk geçiş, ms | ters, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.558 (31.088 ila 32.078) | 31.407 (30.955 ila 31.740) | 478.137 | 478.544 | 0.434 | 0.434 |
| 0.1.45 | 31.498 (31.095 ila 34.898) | 31.545 (31.115 ila 32.340) | 477.627 | 480.040 | 0.434 | 0.434 |
| 0.1.46 | 31.548 (31.129 ila 32.026) | 31.633 (31.235 ila 32.449) | 481.770 | 473.865 | 0.435 | 0.434 |

- **fib(27):** 0.1.46, 0.1.45'in yüzde 0.2 ve 0.3 üzerindedir; sabit sürüm 0.1.40'ın yanında yüzde
  0.03 altında ve yüzde 0.7 üzerindedir.
- **Adım sınırının durdurduğu istek:** 0.1.45'in yüzde 0.9 üzerinde ve yüzde 1.3 altında, 0.1.40'ın
  yüzde 0.8 üzerinde ve yüzde 1.0 altında. Hepsi yüzde 4'lük eşiğin altında: bu ölçümün
  söyleyebileceği bir fark yok.
- **`vorgaenge.rs`:** üç sürüm aynı 9957 adımla 0.434 ila 0.435 ms sürer. 0.1.45'in tam ölçümünde
  0.1.44'ün yüzde 2.7 ila 6.0 üzerinde kaldığı fark yeniden gelmedi; `CONTRIBUTING.md` içindeki M18
  bununla kapatıldı.

### 0.1.46'nın tam ölçümü

Sakin bir makinede, etiketten önce 2026-12-29 20:46'dan 22:25'e kadar ölçüldü. `measure.py`
betiğinin her aşaması iki program kurulu olarak çalıştı: crates.io'dan 2,830,128 baytlık 0.1.45 ve
paketlenmiş crate'inden 2,839,176 baytlık 0.1.46 (`research/2026-12-29-0.1.46/measurement/`). 0.9'un
altında bir yük için 30 beklemenin hepsi ona ulaştı, en uzunu 285 s sonra, ve başka süreçler bir
çalıştırma sırasında 0.10 işlemciye kadar kullandı. Çekirdeğin bildirdiği girdi ve çıktı baskısı
yaklaşık her beş dakikada bir elle okundu: 300 s boyunca yüzde 0.1 ila 13.3 ve 10 s boyunca en fazla
yüzde 45.0. Sırayla üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri, her birinden önce
kütüphaneler sayfa önbelleğinden çıkarılarak, milisaniye.

| Ölçüm | Örnek sayısı | 0.1.45 medyan | 0.1.45 p95 | 0.1.46 medyan | 0.1.46 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.997 ila 7.311 | 8.180 ila 11.377 | 7.068 ila 7.201 | 7.848 ila 8.171 |
| yeni bir sürecin ilk isteği | 20 | 35.705 ila 37.110 | 44.177 ila 59.278 | 36.459 ila 37.914 | 49.530 ila 57.041 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.148 ila 0.168 | 0.183 ila 0.229 | 0.150 ila 0.162 | 0.188 ila 0.225 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.282 ila 6.403 | 7.329 ila 9.128 | 6.272 ila 6.375 | 7.085 ila 9.417 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.936 ila 8.070 | 8.894 ila 11.032 | 7.917 ila 8.168 | 8.571 ila 11.116 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.476 ila 10.597 | 11.764 ila 15.763 | 10.401 ila 10.448 | 11.093 ila 14.923 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.375 ila 35.526 | 43.731 ila 46.322 | 35.508 ila 35.813 | 45.976 ila 47.815 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.610 ila 24.863 | 32.120 ila 33.874 | 24.678 ila 24.789 | 31.890 ila 33.917 |
| fib(27) isteği, yorumlanmış | 30 | 30.489 ila 31.093 | 32.079 ila 32.649 | 31.459 ila 31.646 | 32.876 ila 33.165 |
| adım sınırının durdurduğu istek | 10 | 464.662 ila 480.367 | 482.516 ila 490.815 | 480.947 ila 490.833 | 492.264 ila 504.371 |
| bir kaydı saklayan form (`sync_all`) | 300 | 78.066 ila 78.204 | 79.087 ila 79.418 | 77.936 ila 78.194 | 79.072 ila 113.157 |
| zaten saklanmış bir kayıt için form | 300 | 0.401 ila 0.422 | 0.487 ila 0.754 | 0.437 ila 0.439 | 0.773 ila 0.780 |
| depodan okunan liste | 300 | 0.375 ila 0.398 | 0.400 ila 0.458 | 0.374 ila 0.403 | 0.430 ila 0.458 |

- **Düzenlemeden sonraki istekler örtüşür,** 7, 59 ve 196 satır ve modül için; tip hatası daha
  düşüktür: 10.401 ila 10.448 ms, 10.476 ila 10.597 ms'nin yanında, yüzde 0.7 ila 1.4 daha az.
  0.1.45'in bu satırlarda 0.1.44'ün yüzde 1.1 ila 4.0 üzerinde kaldığı fark (M18) daha önce aynı
  şekilde derlenmiş programlarla, sırayla 20 tur ve ters sırayla 20 tur ile ayrıştırıldı: 7 satır
  için yüzde 1.0 ve 1.2, yüzde 2'lik eşiğin altında (`CONTRIBUTING.md`).
- **Yorumlayıcının satırları bu ölçümde birbirinden ayrı durur:** fib(27) 31.459 ila 31.646 ms,
  30.489 ila 31.093 ms'nin yanında, yüzde 1.8 ila 3.2 daha fazla; adım sınırının durdurduğu istek
  480.947 ila 490.833 ms, 464.662 ila 480.367 ms'nin yanında, yüzde 2.2 ila 3.5 daha fazla. Yüzde
  4'lük eşiğin altında. Bu soru için yapılan yukarıdaki sırayla turlar fib(27) için yüzde 0.2 ve 0.3
  verir; ve 0.1.45, bir gün önceki kendi tam ölçümünde 31.078 ila 31.655 ms sürmüştü. Hiçbir sebep
  ileri sürülmez.
- **On bir örnek program örtüşür,** `vorgaenge.rs`, `records.rs` ile birlikte, aynı adımlarla 0.1.46
  ile 0.323 ila 0.369 ms, 0.1.45 ile 0.334 ila 0.369 ms'nin yanında.
- **Zaten saklanmış bir kayıt için form** 0.437 ila 0.439 ms sürer, 0.401 ila 0.422 ms'nin yanında;
  aralıklar ayrıdır, 0.017 ila 0.036 ms daha fazla; aynı depodan okunan liste örtüşür. Bu ölçüm
  programları sırayla çalıştırmadı. Kurulu 0.1.40, 0.1.45 ve 0.1.46 ile sırayla turlarda,
  `vorgaenge.rs` ile aynı sırayla 15 tur ve ters sırayla 15 turla ve `examples/ablage` içindeki aynı
  sayfayla, tur başına bu tür 300 formun medyanı 0.1.46 ile 0.526 ve 0.524 ms, 0.1.45 ile 0.528 ve
  0.525 ms, 0.1.40 ile 0.526 ve 0.525 ms sürer, listeninki 0.494 ve 0.491 ms, 0.494 ve 0.493 ms,
  0.495 ve 0.494 ms; fark yok (`research/2026-12-29-0.1.46/form/`). Bu turların istemcisi test
  değil, Python'daki bir betiktir; bu yüzden süreleri tablodakiler değildir.
- **İkili dosya, kurulduğu haliyle 0.1.45'inkinden 9,048 bayt daha büyüktür:** 2,839,176 bayt,
  2,830,128 baytın yanında; bir sebep ileri sürülmez.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.1 ila 35.4
  ms, sakin bir makinede dört sayfada dört istemciyle 35.6 ila 35.8 ms ve her işlemci meşgulken
  100.1 ila 100.9 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 63.2 ila 63.8 MiB
  anonim bellek tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.46 ile 134.2 MiB, 0.1.45 ile 136.1
  MiB.
- **Uzun çalıştırma, dört sayfada dört istemci,** 0.1.46 ile 100,000 ve 0.1.45 ile 20,000 hazırlık:
  20,000'den sonra analiz süreçleri birlikte 290.7 MiB anonim bellek tutar, 0.1.45 ise 292.5 MiB, ve
  100,000'den sonra 314.1 MiB; sunucuyla birlikte 316.8, 318.2 ve 344.4 MiB. Bir analiz süreci
  44,000 hazırlıkta 73.5 MiB ve 52,000 hazırlıkta 93.0 MiB tuttu ve onun yakınında kaldı; 0.1.44
  altında anlatılan türden bir basamak (M1).
- **Arayüz:** 8 satırlık sayfanın bir değişikliğinden sonraki ilk istek, dört yol ve üç çalıştırma
  üzerinden medyanda 5.976 ila 6.633 ms sürer; 0.1.45 ise 5.985 ila 6.776 ms vermişti.
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 21.30 ila 21.56 ms sürer; bir oturumun iki süreci ilk önizlemesinden sonra 131.1 ila
  131.2 MiB tutar. Aşamanın yaptığı gibi, `a17d97c7` checkout'unun release derlemesiyle ölçüldü.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 435 ila 443 ms'de hazırlar,
  sonraki başlatmalar 134.71 ila 138.18 ms sürer; sayfanın bir değişikliğinden sonraki istek
  medyanda 6.87 ila 7.02 ms, `Cargo.toml` değişikliğinden sonra 133.35 ila 134.08 ms sürer. Başka
  taşma denetimlerine sahip bir paketle sonraki başlatmalar 250.61 ila 252.41 ms, `Cargo.toml`
  değişikliğinden sonraki istek 246.81 ila 247.12 ms sürer. Bağımlılıkların ilk hazırlığı bir önceki
  akşam 0.1.45 ile 396 ila 423 ms sürmüştü ve bu ölçüm ikisini sırayla çalıştırmadı. Sırayla 15 tur
  ve ters sırayla 15 turda, her başlatma yeni bir önbellek klasörü, yeni bir proje ve yeni bir
  `CARGO_HOME` ile (hazırlanmış standart kütüphane yeni klasöre bağlanmış olarak), bağımlılıkların
  ilk hazırlığı turların medyanında 0.1.46 ile 412.0 ve 400.0 ms, 0.1.45 ile 422.0 ve 415.0 ms
  sürer, yüzde 2.4 ve 3.6 daha az; bir başlatma 0.1.46 ile ilk çalıştırmada 2.2 s, bir başka
  başlatma 0.1.45 ile ters sıralı çalıştırmada 2.6 s sürdü, ikisi de sayıldı
  (`research/2026-12-29-0.1.46/crate-start/`).

### 0.1.46'nın başlatılması

Başlatma, açık dosya sınırını sistemin iki çağrısıyla yükseltir; ölçüm bir değişiklik göstermez:
süreç başlangıcından portun açılmasına kadar 7.068 ila 7.201 ms, 6.997 ila 7.311 ms'nin yanında;
yeni bir sürecin ilk isteği 36.459 ila 37.914 ms, 35.705 ila 37.110 ms'nin yanında. `pause` aşaması,
ilk istekten önceki duraklama başına 15 başlatma, milisaniye cinsinden medyanlar:

| İlk istekten önceki duraklama, s | 0.1.45 | 0.1.46 |
| ---: | ---: | ---: |
| 0.0 | 36.2 | 36.5 |
| 0.2 | 24.8 | 24.8 |
| 0.5 | 24.7 | 24.6 |
| 1.0 | 24.8 | 24.8 |

### Cargo için bellek sınırının bedeli (H8)

Cargo'nun her çağrısı artık sınırı ayarlayan ya da seçenek olmadan hiçbir şey ayarlamayan bir
kabuktan geçer. Kurulu 0.1.45, kurulu 0.1.46 ve `--analysis-memory 4096` ile 0.1.46,
`research/2026-12-04-first-crate/project` içindeki bir crate'li projede: ısınmak için bir turdan
sonra sırayla 15 tur, ardından ters sırayla 15 tur; tur başına bir sunucunun başlatılmasından
sonraki ilk istek ve `Cargo.toml` dosyasının bir düzenlemesinden sonraki 10 isteğin medyanı, bu
düzenleme cargo'yu yeniden çalıştırır (`research/2026-12-29-0.1.46/h8-price/`). Turların medyanları,
milisaniye.

| Program | `Cargo.toml` düzenlemesinden sonra, ilk geçiş | ters | ilk istek, ilk geçiş | ters |
| --- | ---: | ---: | ---: | ---: |
| 0.1.45 | 124.9 | 125.6 | 37.8 | 38.6 |
| 0.1.46 | 125.6 | 125.8 | 37.3 | 37.7 |
| 0.1.46, `--analysis-memory 4096` ile | 126.4 | 125.9 | 38.0 | 38.5 |

`Cargo.toml` düzenlemesinden sonraki istek seçenek olmadan yüzde 0.2 ve 0.6, seçenekle yüzde 0.2 ve
1.2 daha uzun sürer. Standart kütüphaneyi aynı kabuk üzerinden hazırlayan, boş bir önbellek
klasörüyle ilk başlatma, `42` yanıtına kadar, sırayla üç kez: 0.1.45 ile 14.14, 15.06 ve 15.07 s,
0.1.46 ile 14.96, 14.95 ve 14.79 s, seçenekle 15.00, 14.73 ve 14.82 s; üç çalıştırmayla ölçümün
gösterebileceği bir fark yok.

### Analiz sürecinin arenaları

0.1.45'in açık bıraktığı soru için ölçüldü (`CONTRIBUTING.md` içinde M1): analiz sürecinde glibc'nin
arenalarını `MALLOC_ARENA_MAX` ile sınırlamanın zaman olarak neye mal olduğu. 0.1.46'da hiçbir şey
değiştirilmedi; bunlar ölçümlerdir. `e27d2df0` commit'inin paketlenmiş crate'inden kurulu 0.1.45;
değişken sunucu için ayarlandı ve böylece analiz süreci tarafından devralındı; tur başına beş ayar:
hiçbiri, 1, 2, 4 ve yeniden hiçbiri, ayarsız ikisi kontrol olarak. 15 tur ve ters sırayla 15 tur
daha, 2026-12-29 tarihinde 19:36'dan 20:23'e kadar, diskin baskısı en fazla yüzde 10.6, 300 s
boyunca (`research/2026-12-29-0.1.46/arenas/`). Tur başına: testlerin en büyük programı olan
`forms.rs` dosyasını hazırlayan yeni bir sürecin ilk isteği, 196 satırlık bir sayfanın 30
düzenlemesinin medyanı, bir crate'li projenin sayfasının 10 düzenlemesinin medyanı ve her biri kendi
sayfasında dört ve sekiz istemcinin saniye başına hazırlıkları. Bir ayar, iki kontrolün
ortalamasından, kontrollerin birbirinden uzak durduğundan daha fazla kötüyse bir bedeli vardır.

| Ayar | düzenleme, ms | ilk istek, ms | crate'li düzenleme, ms | dört istemci, saniye başına | sekiz istemci, saniye başına |
| --- | ---: | ---: | ---: | ---: | ---: |
| hiçbiri (A), ilk geçiş / ters | 34.64 / 34.71 | 113.08 / 114.52 | 7.06 / 6.97 | 109.33 / 108.57 | 103.63 / 103.56 |
| hiçbiri (B) | 35.05 / 34.54 | 114.00 / 114.61 | 6.91 / 6.93 | 109.68 / 108.87 | 104.67 / 103.79 |
| 1 | 39.53 / 39.52 | 127.28 / 127.55 | 6.87 / 6.98 | 97.62 / 97.53 | 94.72 / 94.88 |
| 2 | 34.10 / 34.58 | 112.40 / 110.68 | 6.98 / 6.89 | 109.36 / 110.10 | 107.51 / 106.71 |
| 4 | 34.66 / 34.81 | 114.07 / 114.60 | 6.92 / 7.01 | 108.75 / 108.40 | 103.78 / 103.56 |

İki kontrol birbirinden yüzde 0.08 ila 2.07 uzak durur. Bir arena, crate'li düzenleme dışındaki her
ölçüde yüzde 8.5 ila 14.1'e mal olur. İki arena hiçbir ölçüde ve hiçbir sırada bir şeye mal olmaz:
yüzde −3.4 ila +0.1, ve sekiz istemci saniyede yüzde 2.9 ve 3.2 daha fazla hazırlar. Dört arena
kontrollerin uzaklığı içinde kalır. Kurala göre iki, bedeli olmayan en küçük sayıdır. Kuralın ikinci
kısmı, iki arenayla ve arenasız 100,000 hazırlıktan sonraki bellek, ölçülmedi; 0.1.47'nin değişkeni
analiz süreci için ayarlayıp ayarlamayacağına o karar verir.

## 0.1.45

0.1.45, bir sayfanın ve bir crate'in ortamdan hangi değerleri okuduğunu, bir projenin birkaç
sınırının nasıl yanıtlandığını ve yorumlayıcının bir sayfayı durdurduktan sonra standart çıktının
tamponundan neyi dışarı yazdığını (W6) değiştirir. Bu kurtarma, analizin standart kütüphanenin
yerleşiminde bulduğu tampon alanlarının yerlerine ihtiyaç duyar; bu yüzden bir hazırlığın yoluna
dokunur. Etiketin kodu `e27d2df0` üzerinde, kurulu programların sırayla turları olarak ve
`measure.py` betiğinin her aşamasıyla ölçüldü; analiz sürecinin arenaları bu sürüm için ölçülmedi.

### 0.1.45'te sırayla kurulu programlar

| | |
| --- | --- |
| Tarih | 2026-12-28, 22:53'ten 22:59'a kadar |
| Donanım | Linux test makinesi, bkz. "Nasıl ölçülür" |
| Programlar | crates.io'dan kuruldukları haliyle 0.1.40 ve 0.1.44, 0.1.45 ise `e27d2df0` commit'inin paketlenmiş crate'inden checkout'un dışına kuruldu, 2,830,048 bayt, checkout'un bir release derlemesiyle aynı baytlar |
| Yük | `fib(27)`, ısınmak için 3 istekten sonra 30 istek, ve adım sınırının sona erdirdiği 5 istek; her program her turda yeniden başlatıldı |
| Çalıştırmalar | sırayla 15 tur, iki kez, ikincisi ters sırayla; turların medyanlarının medyanı |
| Makine | sakin: başka hiçbir süreç bir işlemcinin yüzde 1'inin üzerinde değil, yük 0.95 ila 0.97, diskin baskısı yüzde 0.01 ila 0.16, 60 s boyunca (`research/2026-12-28-0.1.45/measurement/`) |

| Program | fib(27), ilk geçiş, ms | ters, ms | adım sınırı, ilk geçiş, ms | ters, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.501 (31.034 ila 31.868) | 31.496 (31.368 ila 31.692) | 466.291 | 478.431 |
| 0.1.44 | 31.955 (31.579 ila 32.515) | 32.124 (31.727 ila 32.879) | 483.788 | 485.420 |
| 0.1.45 | 31.788 (31.475 ila 32.612) | 31.884 (31.668 ila 32.328) | 482.883 | 483.691 |

- **fib(27):** 0.1.45, 0.1.44'ün yüzde 0.5 ve 0.7 altında, sabit sürüm 0.1.40'ın yüzde 0.9 ve 1.2
  üzerindedir.
- **Adım sınırının durdurduğu istek:** 0.1.44'ün yüzde 0.2 ve 0.4 altında; 0.1.40'ın yanında,
  medyanların medyanı olarak 483.3 ms, 472.4 ms'ye karşı, yüzde 2.3 daha yüksek (iki çalıştırmada
  yüzde 3.6 ve 1.1). Hepsi yüzde 4'lük eşiğin altında: bu ölçümün söyleyebileceği bir fark yok.

### 0.1.45'in tam ölçümü

Sakin bir makinede, etiketten önce 2026-12-28 23:00'ten 00:37'ye kadar ölçüldü. `measure.py`
betiğinin her aşaması iki program kurulu olarak çalıştı: crates.io'dan 2,762,608 baytlık 0.1.44 ve
paketlenmiş crate'inden 2,830,048 baytlık 0.1.45 (`research/2026-12-28-0.1.45/measurement/`). 0.9'un
altında bir yük için 37 beklemenin hepsi ona ulaştı, en uzunu 125 s sonra, ve başka süreçler bir
çalıştırma sırasında 0.11 işlemciye kadar kullandı. Çekirdeğin bildirdiği girdi ve çıktı baskısı,
tüm çalıştırma boyunca her 30 s'de bir okundu: medyanda son 10 s'nin yüzde 0.1'i, p95'te yüzde 28.4
ve en fazla yüzde 55.2 idi. Sırayla üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
her birinden önce kütüphaneler sayfa önbelleğinden çıkarılarak, milisaniye.

| Ölçüm | Örnek sayısı | 0.1.44 medyan | 0.1.44 p95 | 0.1.45 medyan | 0.1.45 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.974 ila 7.784 | 9.999 ila 11.043 | 7.028 ila 7.173 | 7.685 ila 11.003 |
| yeni bir sürecin ilk isteği | 20 | 35.262 ila 37.382 | 49.304 ila 58.307 | 36.252 ila 36.917 | 50.879 ila 59.642 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.167 ila 0.200 | 0.197 ila 0.252 | 0.148 ila 0.176 | 0.181 ila 0.231 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.143 ila 6.203 | 9.105 ila 9.381 | 6.208 ila 6.450 | 7.504 ila 8.737 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.769 ila 7.912 | 8.497 ila 8.912 | 7.876 ila 8.159 | 9.009 ila 11.254 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.445 ila 10.482 | 11.168 ila 11.411 | 10.469 ila 10.522 | 13.318 ila 15.243 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.239 ila 35.772 | 44.437 ila 47.943 | 35.422 ila 35.684 | 42.924 ila 47.300 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.710 ila 24.878 | 32.844 ila 34.179 | 24.653 ila 24.690 | 33.160 ila 34.858 |
| fib(27) isteği, yorumlanmış | 30 | 31.613 ila 32.749 | 33.185 ila 37.940 | 31.078 ila 31.655 | 32.827 ila 33.251 |
| adım sınırının durdurduğu istek | 10 | 475.449 ila 491.510 | 495.587 ila 503.619 | 476.523 ila 486.511 | 492.364 ila 579.681 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.011 ila 67.030 | 68.068 ila 78.263 | 67.008 ila 67.049 | 67.997 ila 92.767 |
| zaten saklanmış bir kayıt için form | 300 | 0.408 ila 0.444 | 0.772 ila 0.785 | 0.433 ila 0.442 | 0.701 ila 0.803 |
| depodan okunan liste | 300 | 0.378 ila 0.398 | 0.424 ila 0.671 | 0.376 ila 0.436 | 0.432 ila 0.477 |

- **Küçük bir sayfanın düzenlemesinden sonraki istek 0.1.44'ün üzerindedir,** en düşük medyan en
  düşüğe ve en yüksek en yükseğe karşı: 7 satır için 6.208 ila 6.450 ms, 6.143 ila 6.203 ms'nin
  yanında; 59 satır için 7.876 ila 8.159 ms, 7.769 ila 7.912 ms'nin yanında; 0.065 ila 0.247 ms ya
  da yüzde 1.1 ila 4.0 daha fazla. Kütüphaneler hemen önce sayfa önbelleğine yazılmışken 5.496 ila
  5.643 ms, 5.461 ila 5.566 ms'nin yanında, ve 7.266 ila 7.369 ms, 7.181 ila 7.269 ms'nin yanında;
  0.035 ila 0.100 ms ya da yüzde 0.6 ila 1.4 daha fazla. Her hazırlıkta kalan standart çıktı adresi
  araması, aşağıdaki yoklamaya göre yaklaşık 0.05 ms'yi açıklar; geri kalanı açıklanmış değildir ve
  0.1.46 için açıktır (`CONTRIBUTING.md` içinde M18). W6'nın ilk hâlinin 4 ila 5 ms'lik bedeli
  ortadan kalktı; bkz. "Etiketten önce bulunan bir bedel".
- **Yorumlayıcının satırları örtüşür ya da daha düşüktür:** fib(27) 31.078 ila 31.655 ms sürer,
  31.613 ila 32.749 ms'nin yanında; adım sınırının durdurduğu istek 476.523 ila 486.511 ms, 475.449
  ila 491.510 ms'nin yanında. Bu, yukarıdaki sırayla turlarla uyuşur.
- **On bir örnek programdan biri dışarıda kalır,** `records.rs` ile birlikte `vorgaenge.rs`: aynı
  adımlarla 0.1.45 ile 0.335 ila 0.340 ms, 0.1.44 ile 0.316 ila 0.331 ms'nin yanında, yüzde 2.7 ila
  6.0 daha fazla. Aralıklar örtüşmez. Yorumlayıcısı aynı kod olan `5fd440a0` ölçümünde 0.1.44'ün
  altındaydı (0.327 ila 0.342 ms, 0.341 ila 0.373 ms'nin yanında); bu, çalıştırmalar arasındaki bir
  dağılımı düşündürür ama onu göstermez. Karar verilmedi; 0.1.46 için açıktır (`CONTRIBUTING.md`
  içinde M18).
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.45 ile 14.25, 14.83 ve 14.78 s, 0.1.44 ile 14.91,
  14.98 ve 14.58 s sürer; her biri için sırayla üçer başlatma.
- **İkili dosya, kurulduğu haliyle 0.1.44'ünkinden 67,440 bayt daha büyüktür:** 2,830,048 bayt,
  2,762,608 baytın yanında; bir sebep ileri sürülmez.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.4 ila 35.7
  ms, sakin bir makinede dört sayfada dört istemciyle 35.5 ila 35.7 ms ve her işlemci meşgulken
  100.3 ila 102.5 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 62.5 ila 63.6 MiB
  anonim bellek tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.45 ile 133.8 MiB, 0.1.44 ile 134.6
  MiB.
- **Uzun çalıştırma, dört sayfada dört istemci,** 0.1.45 ile 100,000 ve 0.1.44 ile 20,000 hazırlık:
  20,000'den sonra analiz süreçleri birlikte 292.7 MiB anonim bellek tutar, 0.1.44 ise 277.7 MiB, ve
  100,000'den sonra 353.5 MiB; sunucuyla birlikte 319.9, 306.1 ve 380.4 MiB. Bunlar 0.1.44 altında
  anlatılan dağılımdan (M1) tek tek çalıştırmalardır; sürümler arasında hiçbir fark göstermezler.
- **Arayüz:** 8 satırlık sayfanın bir değişikliğinden sonraki ilk istek, dört yol ve üç çalıştırma
  üzerinden medyanda 5.985 ila 6.776 ms sürer; `5fd440a0` ölçümü ise ilk çalıştırmasında 10.078 ila
  11.129 ms vermişti.
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 21.99 ila 22.33 ms sürer; bir oturumun iki süreci ilk önizlemesinden sonra 131.0 ila
  131.1 MiB tutar. Aşamanın yaptığı gibi, `e27d2df0` checkout'unun release derlemesiyle ölçüldü.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 396 ila 423 ms'de hazırlar,
  sonraki başlatmalar 134.16 ila 137.40 ms sürer; sayfanın bir değişikliğinden sonraki istek
  medyanda 6.86 ila 7.14 ms, `Cargo.toml` değişikliğinden sonra 132.59 ila 133.25 ms sürer. Başka
  taşma denetimlerine sahip bir paketle sonraki başlatmalar 246.58 ila 255.86 ms, `Cargo.toml`
  değişikliğinden sonraki istek 245.54 ila 248.78 ms sürer.

### 0.1.45'in başlatılması

0.1.45 sunucunun başlatılmasında hiçbir şeyi değiştirmez ve ölçüm de bir değişiklik göstermez: süreç
başlangıcından portun açılmasına kadar 7.028 ila 7.173 ms, 6.974 ila 7.784 ms'nin yanında; yeni bir
sürecin ilk isteği 36.252 ila 36.917 ms, 35.262 ila 37.382 ms'nin yanında; boş bir önbellek
klasörüyle ilk başlatma 14.25 ila 14.83 s, 14.58 ila 14.98 s'nin yanında. `pause` aşaması, ilk
istekten önceki duraklama başına 15 başlatma, milisaniye cinsinden medyanlar:

| İlk istekten önceki duraklama, s | 0.1.44 | 0.1.45 |
| ---: | ---: | ---: |
| 0.0 | 35.1 | 35.3 |
| 0.2 | 24.5 | 24.2 |
| 0.5 | 24.7 | 24.4 |
| 1.0 | 24.3 | 24.5 |

### Etiketten önce bulunan bir bedel

0.1.45'in ilk adayı `5fd440a0`, aynı akşam aynı şekilde, 17:46'dan itibaren ölçüldü
(`research/2026-12-28-0.1.45/measurement-5fd440a0/`), ve düzenlemeden sonraki isteği 7 satır için
9.798 ila 11.651 ms ve 59 satır için 11.480 ila 13.283 ms sürdü; 0.1.44 ise 5.457 ila 6.189 ms ve
7.235 ila 8.022 ms sürdü. Yorumlayıcının satırları, başlatma ve 196 satırlık program değişmemişti.
Bu sayılar 0.1.45'in sayıları değildir; düzeltmenin gerekçesidir. Sebep, W6 kurtarmasının ilk
hâliydi: standart çıktının yerleşimini her hazırlıkta arıyordu ve `flush_buf` adı için derleyiciye
her crate'in görünür yollarını hesaplatıyordu. `164c2e36`, `ef90dc9e` ve düzeltmeden aynı şekilde
derlenmiş programlar, her biri 100 düzenlemelik sırayla 5 tur, milisaniye cinsinden medyan
(`research/2026-12-28-0.1.45/edit/`):

| Program | kurtarmadan önce | kurtarmanın ilk hâli | 0.1.45 |
| --- | ---: | ---: | ---: |
| 7 satır | 5.435 | 9.588 | 5.505 |
| 59 satır | 6.963 | 11.163 | 6.989 |
| 196 satır | 32.768 | 33.240 | 32.773 |

Aramanın her parçasının bir yoklaması, 7 satırlık sayfa için `visible_parent_map` için 2.97 ms ve
kilidin yerleşimi için 0.46 ms verdi; hazırlığı bu tabloyu zaten hesaplamış olan 196 satırlık sayfa
için toplam 0.32 ms. Her hazırlıkta kalan adres araması orada 0.05 ms sürdü. 196 satırlık programın
tabloyu nasıl daha önce hesapladığı ayrıca çalıştırılmadı.

### Analiz sürecinin arenaları

0.1.45 için ölçülmedi. `5fd440a0` üzerinde bir çalıştırma var
(`research/2026-12-28-0.1.45/measurement-5fd440a0/arenas/`) ve bu sürüm için bir sonuç olarak
okunmaz; ölçüm 0.1.46 ile gelir.

### macOS'ta analiz süreçlerinin belleği (kurulduğu haliyle 0.1.44, 0.1.45 için ölçüldü)

"Rusterpret Debugger" ajanı tarafından bir Mac17,6 üzerinde (Apple M5 Max, 18 mantıksal işlemci, 64
GiB), macOS 27.3, 2026-12-28 tarihinde 02:30'dan itibaren,
`cargo +nightly-2026-11-14 install rusterpret@0.1.44 --locked` ile kurulmuş `rusterpret` 0.1.44 ile
çalıştırıldı (`research/2026-12-28-0.1.45/mac/memory/evidence/`). `measure.py` betiğinin `long`
aşamasının yöntemi: dört istemci, her biri 196 satırlık bir sayfanın kendi kopyasını kaydeder ve onu
sorar, toplam 100,000 hazırlık, her 4,000 hazırlıktan sonra bir örnek. İki seri. Her hazırlık
sunucunun günlüğünde doğrulandı, 200 dışında hiçbir yanıt ve hiçbir aktarım hatası olmadı. Mac'in
tamamı, ölçüm dahil, 10 s boyunca işlemcilerinin yüzde 13.4 ila 56.3'ünü kullandı, medyan 19.1.

macOS'ta Linux'taki gibi okunacak bir anonim bellek yoktur. Onun yerine iki sayı durur: ayak izi
(`phys_footprint`, sistemin bir sürece yüklediği bellek) ve `ps` komutunun yerleşik boyutu. İkisi de
yukarıdaki Linux satırlarının anonim belleğiyle karşılaştırılamaz, ve buradaki hiçbir toplam
sunucuyu içermez.

| | seri 1 | seri 2 |
| --- | ---: | ---: |
| hazırlıklar, süre | 100,000, 1,237.3 s içinde | 100,000, 1,004.6 s içinde |
| 20,000 hazırlıktan itibaren her analiz sürecinin ayak izi, MiB | 24.8 ila 31.8 | 28.4 ila 33.1 |
| 20,000'de ve 100,000'de dördünün birlikte ayak izi, MiB | 108.4 ve 105.8 | 117.3 ve 115.2 |
| 20,000'de ve 100,000'de dördünün birlikte yerleşik boyutu, MiB | 433.2 ve 501.5 | 481.3 ve 533.7 |
| 100,000'de sunucunun yerleşik boyutu, MiB | 50.7 | 52.3 |

Ayak izi süreç başına 24.8 ile 33.1 MiB arasında kalır ve ölçümün kuralına göre hiçbir basamak
göstermez (kendi dağılımı en çok 0.25 MiB olan iki nokta çifti arasında en az 1 MiB uzaklık); her
seride iki süreç tek noktalarda 3 MiB'den fazla dağıldı ve geri döndü, kural bunu açık olarak okur.
Yerleşik boyut iki seride de artar, 20,000'den 100,000 hazırlığa kadar süreç başına 12.3 ila 20.3
MiB, ve çalıştırma içinde dengelenmez. Neyden oluştuğu incelenmedi; açıktır.

### Bir Mac'te 0.1.45, 2026-12-29'da eklendi

Yayımlanan 0.1.45'in Apple Silicon'lu bir Mac'te (macOS 27.3, `aarch64-apple-darwin`) tek tek
çalıştırmaları; "Rusterpret Debugger" ajanı tarafından etiketin kabulünde alındı, `measure.py` ile
değil ve sakin olduğu bilinen bir makinede değil
(`research/2026-12-28-0.1.45/mac/v0.1.45/`).

| Ne | Saniye | 0.1.44, iki gün önce |
| --- | ---: | ---: |
| etiketin kurucusu, boş bir yere | 25.205 | 25.90 |
| `cargo install --locked rusterpret --version 0.1.45` | 23.674 | 18.87 |
| README'deki tek satır | 25.068 | 19.10 |
| boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 12.143 | 7.872 |
| aynı başlatma, ilk yanıt tamamlanana kadar | 12.347 | 8.015 |
| boş bir önbellek klasörüyle ikinci bir başlatma, adres yazdırılana kadar | 12.531 | çalıştırılmadı |
| aynı başlatma, ilk yanıt tamamlanana kadar | 12.740 | çalıştırılmadı |

İlk başlatma, iki gün önceki 0.1.44'ünkinden 4.3 saniye, cargo üzerinden iki kurulum yolu yaklaşık 5
saniye daha uzun sürdü. İki sürüm sırayla çalışmadı ve sistemin dosya önbelleği hiçbirinden önce
boşaltılmadı; inceleyici bundan bir sürümün kaybını okumaz. Linux'ta ilk başlatma iki sürümle de
aynıdır (bkz. "0.1.45'in tam ölçümü").

Ardından iki sürüm o Mac'te sırayla çalıştı (Mac17,6, Apple M5 Max, 18 işlemci, 64 GiB bellek), her
biri kendi etiketinden `cargo install --locked --path` ile kuruldu, `measure.py` ile değil,
inceleyicinin bir betiğiyle (`research/2026-12-28-0.1.45/mac/coldstart-ab/`). Sayfa
`pub fn run() -> i32 { 6 * 7 }`. Her başlatmanın yeni ve boş bir önbellek klasörü vardı, sistemin
dosya önbelleği olduğu gibi bırakıldı, bir çiftin içindeki sıra çiftten çifte değişti, ve her
serinin ısınma amaçlı iki başlatması sayılmadı. Bir seri rustup'ın araç zincirini, bir seri onun
bir kopyasını kullandı. Seri başına on çift, saniye cinsinden medyan ve tüm aralık; on çalıştırmayla p95
verilmez, ve değişim medyanların yuvarlanmadan önceki değerlerinden hesaplanmıştır. Her başlatma
200 ile `42` yanıtını verdi.

| Seri | Ne zamana kadar | 0.1.44 | Aralık | 0.1.45 | Aralık | Değişim |
| --- | --- | ---: | --- | ---: | --- | ---: |
| rustup'ın araç zinciri | adres yazdırılana kadar | 9.132 | 8.805 ila 9.793 | 9.081 | 8.839 ila 9.400 | −0.55 % |
| rustup'ın araç zinciri | ilk yanıt tamamlanana kadar | 9.307 | 8.969 ila 9.963 | 9.252 | 9.002 ila 9.566 | −0.59 % |
| araç zincirinin bir kopyası | adres yazdırılana kadar | 8.868 | 8.659 ila 10.297 | 8.824 | 8.680 ila 9.553 | −0.50 % |
| araç zincirinin bir kopyası | ilk yanıt tamamlanana kadar | 9.037 | 8.829 ila 10.503 | 8.991 | 8.842 ila 9.734 | −0.51 % |

Mac'te bir kayıp görülmüyor. Çalıştırmadan önce konan kural, aralıklar ayrıyken medyanda yüzde 5'ten
fazlasını bir kayıp olarak okur, ve sayılan bir başlatmada başka işlerin yükü tanınır tanınmaz
"karar verilmedi" der. Sayılan 40 başlatmanın her birinde başka işlerin sanal makineleri ve bir
tarayıcısı çalıştı, bir dakika boyunca 7.4 ila 12.6 yükle; bu yüzden kurala göre hüküm "karar
verilmedi"dir. Kabuldeki 12.1 ve 12.5 saniye sürüme ait değildi; bu iki başlatmanın nedeni
bilinmiyor.


## 0.1.44

0.1.44, kararsız bir özelliğin birkaç durumunda bir projenin sayfasının ne yanıtladığını değiştirir,
yorumlayıcıdan ise hiçbir şeyi. Etiketten önce kurulu programların sırayla turları olarak ve
`measure.py` betiğinin `crates` aşamasıyla ölçüldü; `measure.py` betiğinin tam çalıştırması ardından
gelir ve bu bölüme eklenir.

### 0.1.44'te sırayla kurulu programlar

| | |
| --- | --- |
| Tarih | 2026-12-27, 16:07'den 16:14'e kadar |
| Donanım | Linux test makinesi, bkz. "Nasıl ölçülür" |
| Programlar | crates.io'dan kuruldukları haliyle 0.1.40 ve 0.1.43 (0.1.43: 2,732,456 bayt), 0.1.44 ise `751b8159` commit'inin paketlenmiş crate'inden checkout'un dışına kuruldu, 2,762,512 bayt, checkout'tan kurulan bir derlemeyle aynı baytlar |
| Yük | `fib(27)`, ısınmak için 3 istekten sonra 30 istek, ve adım sınırının sona erdirdiği 5 istek; her program her turda yeniden başlatıldı |
| Çalıştırmalar | sırayla 15 tur, iki kez, ikincisi ters sırayla; turların medyanlarının medyanı |
| Makine | disk sakin (baskı yüzde 0 ila 3); **bunun dışında sakin değil:** başka bir kullanıcının bir Miri çalıştırması 32 işlemciden birini tüm süre boyunca kullandı, yük 2.0 ila 2.1 |

| Program | fib(27), ilk geçiş, ms | ters, ms | adım sınırı, ilk geçiş, ms | ters, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 32.179 (31.981 ila 32.681) | 32.084 (31.801 ila 32.394) | 486.597 | 485.713 |
| 0.1.43 | 32.039 (31.595 ila 32.323) | 31.978 (31.671 ila 32.180) | 485.783 | 484.918 |
| 0.1.44 | 32.317 (32.061 ila 32.749) | 32.331 (32.001 ila 33.186) | 489.880 | 488.997 |

- **fib(27):** 0.1.44, 0.1.43'ün yüzde 0.9 ve 1.1, sabit sürüm 0.1.40'ın yüzde 0.4 ve 0.8
  üzerindedir; adım sınırının durdurduğu istek iki çalıştırmada da 0.1.43'ün yüzde 0.8 üzerinde.
  Hepsi yüzde 4'lük eşiğin altında: bu ölçümün söyleyebileceği bir fark yok.
- **Üç programın üçü de** bir gün önceki sakin makinede olduğundan yaklaşık yüzde 1.6 daha uzun
  sürdü (o zaman 0.1.40: 31.619 ve 31.647 ms). Bu, başka bir kullanıcının tuttuğu işlemcidir ya da
  gündür; araştırılmadı.
  Mutlak sayılar bir gün öncekilerle karşılaştırılamaz; turların içindeki mesafeler
  karşılaştırılabilir, çünkü programlar aynı yük altında sırayla çalıştı.
- **Dört çalıştırmanın dördünde de 0.1.44, karşılaştırıldığı sürümlerin yüzde 0.4 ila 1.1
  üzerindedir.** Bu adlandırılır ve bir kayıp olarak okunmaz: yorumlayıcının hiçbir şeyi değişmedi,
  ve M16'nın kodun nereye düştüğü için gösterdiği büyüklüktedir.
- Bu satırlar için p95 verilmez: bir tur 30 isteğin medyanıdır, ve 15 turun aralığı parantez içinde
  durur.

### 0.1.44'te bir crate'li bir proje

Adayın tek bir ölçümü, sırayla turlar değil: `measure.py` betiğinin `crates` aşaması, yalnız 0.1.44'ün üç çalıştırması, aynı gün 16:20'den
16:22'ye kadar, aynı program, aynı başka kullanıcının aynı çalıştırmasından 1.0 ila 1.3'lük bir yük;
0.9'un altında bir yük için üç beklemenin hiçbiri ona ulaşmadı.

| Ölçüm | Çalıştırma başına sayı | Medyan, üç çalıştırma, ms | p95, üç çalıştırma, ms |
| --- | ---: | ---: | ---: |
| projede ilk başlatma, adres yazdırılana kadar | 1 | 424.58 ila 426.86 | aynı |
| onun bağımlılıkları hazırlaması, günlüğe yazıldığı gibi | 1 | 416 ila 418 | aynı |
| aynı projede sonraki başlatmalar | 4 | 132.63 ila 135.04 | 134.53 ila 136.31 |
| onların bağımlılıkları hazırlaması, günlüğe yazıldığı gibi | 4 | 124 ila 125 | 124 ila 127 |
| değişmemiş bir istek | 2,000 | 0.42 ila 0.43 | 0.51 ila 0.56 |
| sayfanın bir değişikliğinden sonraki ilk istek | 200 | 6.50 ila 6.66 | 7.27 ila 9.76 |
| `Cargo.toml` değişikliğinden sonraki ilk istek | 20 | 132.14 ila 133.81 | 134.51 ila 136.13 |

0.1.43'ün tam ölçümü ilk hazırlama için 392 ila 412 ms, sonrakiler için 125 ila 129 ms, sayfanın bir
değişikliğinden sonra 6.82 ila 6.92 ms ve `Cargo.toml` değişikliğinden sonra 131.7 ila 133.4 ms
verdi, başka bir günde ve sakin bir makinede. İkisi sırayla ölçülmedi, bu yüzden bu bir karşılaştırma
değildir.

### Analiz süreçlerinin belleği, 2026-12-27'de yeniden ölçüldü

Bu dosyanın analiz süreçlerinin uzun çalıştırmadaki belleği hakkında söylediklerinin bir
düzeltmesi. Dosya tek tek çalıştırmaları adlandırdı: 20,000 hazırlıktan sonra 0.1.42 ile 319.7 MiB
ve 0.1.43 ile 338.9 MiB, 100,000'den sonra 353.3 MiB, ve sunucu da sayıma dahil olduğu halde
bunlara analiz süreçlerinin belleği dedi. Bunlar bir dağılımın noktalarıydı, sürümler arasında bir
fark değil.

**Bu, bu dosyada 0.1.43'ün tam ölçümüne kadar uzun çalıştırmanın her toplamı için geçerlidir:** bir
cümlenin 20,000 ya da 100,000 hazırlıktan sonra analiz süreçlerinin bir miktar MiB tuttuğunu
söylediği yerde, sayı `measure.py` betiğinin "anonymous sum" sütunudur; bu sütun 0.1.1'den beri
sunucunun anonim belleğini, 2026-12-27 çalıştırmalarında 19 ila 29 MiB, analiz süreçlerininkine
ekler. Bu tür her cümle buraya işaret eder. Sayılar yeniden hesaplanmadı; `research/` altındaki
çalıştırmaların tabloları her sürecin değerini içerir.

Donanım "Nasıl ölçülür" bölümündeki gibi; 196 satırlık dört sayfada dört istemci, her hazırlık bir
düzenleme; sunucunun ve dört analiz sürecinin anonim belleği, her 4,000 hazırlıktan sonra okundu
(aşağıdaki toplamların 19 ila 29 MiB'ini sunucu tutar); 0.1.42, 0.1.43 ve 0.1.44 kuruldukları
haliyle. `measure.py` betiğinin `long` aşamasıyla 17:28'den 22:15'e kadar 36 çalıştırma
(`research/2026-12-27-0.1.45/memory/`). Makine sakin değildi, bu yüzden bu çalıştırmaların hiçbir
süresi verilmez.

| Ne | Çalıştırma | Sunucu ve dört analiz süreci, MiB | Bir analiz süreci, MiB |
| --- | ---: | --- | --- |
| 20,000'den sonra 0.1.42 | 8 | 303.6 ila 344.1 | 65.8 ila 101.1 |
| 20,000'den sonra 0.1.43 | 8 | 310.3 ila 375.1 | 65.2 ila 93.0 |
| 20,000'den sonra 0.1.44 | 8 | 301.2 ila 387.1 | 53.8 ila 105.2 |
| 100,000'den sonra 0.1.42 | 1 | 386.1 | 82.3 ila 95.2 |
| 100,000'den sonra 0.1.43 | 1 | 358.6 | 73.6 ila 93.5 |
| 100,000'den sonra 0.1.44 | 2 | 338.3 ve 441.2 | 74.2 ila 112.8 |
| 500,000'den sonra 0.1.44 | 1 | 405.3 | 93.6 ila 94.9 |
| `MALLOC_ARENA_MAX=1` ile 100,000'den sonra 0.1.44 | 2 | 169.5 ve 169.6 | 37.5 ila 37.6 |
| `MALLOC_ARENA_MAX=2` ile 100,000'den sonra 0.1.44 | 1 | 226.4 | 38.3 ila 56.5 |
| `MALLOC_ARENA_MAX=4` ile 100,000'den sonra 0.1.44 | 1 | 333.8 | 75.8 ila 78.4 |

- **Sürümler arasında fark yok.** 20,000 hazırlıktan sonra her sürüm, çalıştırmadan çalıştırmaya
  sürümlerin birbirinden uzak durduğu kadar dağılır. Çalıştırmaların beşinin yanında sabit bir derleme
  vardı; yüksek değerler onsuz da geldi.
- **Bellek basamaklar üzerinde durur.** Bir süreç 73 MiB, 93 veya 112 civarında durur ve basamağını
  çalıştırmanın bir anında değiştirir, yukarı ve aşağı da; görülen en yüksek tek değer 113.3
  MiB'dir. Bu yüzden 20,000'den sonraki sayı çok az şey söyler: ayarsız 100,000 üzerindeki dört
  çalıştırmanın her birinde toplam yüzde 2 ila 27 daha arttı.
- **Basamaklar glibc'nin bellek ayırıcısının arenalarıdır.** Bir arenayla her süreç 100,000 hazırlık
  boyunca 37.5 MiB tutar, iki çalıştırmada da, basamaksız; iki arenayla basamaklar 38 ve 56 MiB'dir.
  Bir arena fazlası yaklaşık 18 ila 19 MiB tutar, ve ayırıcı, derleyicinin iki iş parçacığı aynı anda
  istediğinde bir arena oluşturur; yüksekliğin bir zamanlama meselesi olmasının nedeni budur.
- **Hiçbir üst sınır görülmedi.** 500,000 hazırlık boyunca hiçbir süreç 95.4 MiB'nin üstüne çıkmadı,
  ama biri basamağını ancak 400,000'den sonra değiştirdi, ve başka bir çalıştırma 24,000 içinde 112
  MiB'ye ulaştı. Rusterpret bir analiz sürecini yaşı için asla yenilemez, ve `--analysis-memory`
  adres alanını 1,024 MiB'den itibaren sınırlar, bu yüzden bunu durdurmaz.
- **Bir işletmeci için:** programlar için arayüz olmadan sunucu ortamını aktarır, ve sunucu için
  ayarlanan `MALLOC_ARENA_MAX` analiz süreçlerinin arenalarını sınırlar. Bunun zaman olarak neye mal
  olduğu ölçülmedi: bir arenalı çalıştırmalar diğerlerinden yaklaşık yüzde 10 daha uzun sürdü, iki
  arenalı çalıştırma ise sürmedi, sakin olmayan bir makinede. Arayüzün arkasında değişken analiz
  sürecine ulaşmaz.
- **glibc'li Linux'ta ölçüldü.** O değişkenin hiçbir anlamı olmadığı macOS'ta ölçülmedi.

### Bir Mac'te 0.1.44, 2026-12-27'de eklendi

Yayımlanan 0.1.44'ün Apple Silicon'lu bir Mac'te (macOS 27.3, `aarch64-apple-darwin`) tek tek
çalıştırmaları; "Rusterpret Debugger" ajanı tarafından etiketin kabulünde alındı, `measure.py` ile
değil ve sakin olduğu bilinen bir makinede değil
(`research/2026-12-27-0.1.44/mac/v0.1.44/`).

| Ne | Saniye |
| --- | ---: |
| etiketin kurucusu, boş bir yere | 25.90 |
| `cargo install rusterpret@0.1.44 --locked` | 18.87 |
| README'deki tek satır | 19.10 |
| boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 7.872 |
| aynı başlatma, ilk yanıt tamamlanana kadar | 8.015 |

### Döngülerin hizalaması (M16): Linux'ta bulundu, alınmadı

Bir release'in ölçümü değil: 0.1.43'ün bulduğu yayılımın nedeninin araştırılması, 0.1.42'nin
kaynağından derlenen programlarla. Donanım ve yöntem 0.1.43'ün "Anlamsız bir işlev" bölümündeki
gibi: Linux test makinesi, `fib(27)`, programlar `ab.py` ile sırayla soruldu, 15 tur, her çalıştırma
bir kez ters sırayla tekrarlandı; ham çıktı `research/2026-12-27-0.1.44/alignment/` içinde.

| On bir kaynağın derlemesi (biri değiştirilmemiş, onu anlamsız bir işlevle) | Medyanların yayılımı | Programın boyutu |
| --- | ---: | ---: |
| yayımlandığı haliyle | yüzde 3.7 (0.1.43) | yayımlandığı haliyle |
| döngüler 64 bayta hizalı (`-C llvm-args=-align-loops=64`) | yüzde 0.5 ila 0.8 | 119 KB daha fazla |
| döngüler 32 bayta hizalı, kaynakların üçü | yüzde 0.4 ila 0.6 | 39 KB daha fazla |
| yalnızca işlevler 64 bayta hizalı, kaynakların beşi | yüzde 0.8 ila 1.0 | burada not edilmedi, dosyalara bakın |
| yalnızca sıcak işlev bir öznitelikle hizalı, kaynakların beşi | o olmadan olduğu gibi | yayımlandığı haliyle |

- **Ne söylüyor:** bu makinede yorumlayıcının zamanı, döngülerinin makine kodunun nereye düştüğüyle
  birlikte kayar, ve herhangi bir yere eklenen bir işlev bunu kaydırır. 16 baytla derlemeler bayt
  bayt olağan derlemelerdir.
- **Hangi koşullarda:** on bir kaynağın iki bayrakla, işlevlerin ve döngülerin ayrı ayrı ve
  özniteliğin çalıştırmaları, 2026-12-27'de 02:48 ile 04:19 arasında sakin bir makinede çalıştı. On
  bir kaynağın yalnızca döngülerle çalıştırması ve 32 ile 64 adımlarının çalıştırması, sistemin
  günlük denetimi diski yüklerken 04:27'den 05:24'e kadar çalıştı; bunlar aramadır, ve yukarıdaki
  32 baytın sayıları böyle bir çalıştırmadan gelir.
- **Bir Mac'te aynı bayrak durumu kötüleştirir.** Kaynakların beşi, Apple Silicon'lu bir Mac'te
  (`aarch64-apple-darwin`) "Rusterpret Debugger" ajanı tarafından derlendi, 15 tur, ilk geçiş ve
  ters, sakin olmayan bir makinede (medyan yük 3.5 ve 2.1):

| Döngüler şuna hizalı | Beş medyanın yayılımı, ilk geçiş ve ters | Medyan, ilk geçiş ve ters |
| --- | ---: | ---: |
| hiç | 0.983 ve 1.108 ms (yüzde 5.5 ve 6.4) | 18.240 ve 17.471 ms |
| 32 bayt | 3.250 ve 3.083 ms | 20.923 ve 20.489 ms |
| 64 bayt | 3.030 ve 2.697 ms | 18.719 ve 18.125 ms |

- **Bu yüzden hiçbir derleme değiştirilmedi.** Bir profildeki bayrak her hedef için geçerlidir, ve
  onu taşıyan bir manifest, Rusterpret'in bir checkout'unun altındaki her projeyi durdurur
  (değişiklik günlüğüne bakın). 0.1.44'ün bir release derlemesi 0.1.43'ünki gibi derlenir.

### Eşik yalnızca x86_64 üzerinde Linux için geçerlidir

Yüzde 4'lük eşik, Linux test makinesindeki on bir derlemeye dayanır. Mac'te bayraksız beş derleme,
sakin olmayan bir makinede, yüzde 5.5 ve 6.4 ayrı duruyordu. Sakin bir Mac'te bir deneme kendi
sayısını verene kadar, bu dosya macOS'ta iki sürüm arasında yorumlayıcının hızını o yayılımın
altındaki hiçbir ifadede karşılaştırmaz (envanterin M17 maddesi).

## 0.1.43

2026-12-26'da, 0.0.3 altında anlatılan Linux makinesinde, aynı toolchain'le ölçüldü. **Bir release'in
tam ölçümü değil:** 0.1.43 iki yanlış yanıtı düzeltir ve koordinatör, aşamaları ardından gelecek ve
aşağıya eklenecek olan `measure.py` betiğini beklemeyeceğine karar verdi. Burada duranlar, kurulu
programların sırayla turları ve release yönteminin bu sürümden itibaren sahip olduğu eşiğin
arkasındaki denemedir.

### 0.1.43'te sırayla kurulu programlar

15 tur, her program sırayla başlatıldı, tur başına 30 fib(27) isteğinin ve adım sınırının sona
erdirdiği 5 isteğin medyanı; turların medyanı, milisaniye. İki kez, ikincisi ters sırayla, 21:18'den
21:27'ye kadar, 1.1 ila 1.2'lik bir yükte. 0.1.40 ile 0.1.42 arası crates.io'dan kuruldukları
haliyle, 0.1.43 ise `084df2e4` commit'inin paketlenmiş crate'inden, checkout'un dışına kuruldu
(2,732,376 bayt) (`research/2026-12-26-0.1.43/rounds/`).

| Program | fib(27), ilk geçiş | fib(27), ters | adım sınırı, ilk geçiş | adım sınırı, ters |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.619 | 31.647 | 477.877 | 480.983 |
| 0.1.41 | 31.908 | 31.997 | 485.836 | 484.701 |
| 0.1.42 | 31.919 | 31.936 | 483.655 | 482.837 |
| 0.1.43 | 31.737 | 32.028 | 483.645 | 485.103 |

- **0.1.42'nin yanında 0.1.43:** fib(27) yüzde 0.6 daha düşük ve yüzde 0.3 daha yüksek, adım sınırı
  aynı ve yüzde 0.5 daha yüksek. Sabit sürüm 0.1.40'ın yanında: fib(27) yüzde 0.4 ve 1.2 daha
  yüksek, adım sınırı yüzde 1.2 ve 0.9 daha yüksek. Hepsi yüzde 4'lük eşiğin altında: bu ölçümün
  söyleyebileceği bir fark yok.
- **0.1.42'nin yüzde 3'ü burada yok.** 0.1.42'nin tam ölçümü fib(27)'yi 0.1.41'in yaklaşık yüzde 3
  üzerinde gösterdi, o öğleden sonranın turları ise yüzde 1 ila 2.5 üzerinde. Bu turlarda ikisi
  31.908 ve 31.919 ms, ardından 31.997 ve 31.936 ms sürer. Programlar o zamanki dosyaların aynısıdır.
- **Programın bir önceki durumu,** incelemenin son düzeltmesinden önce, 20:58'den 21:07'ye kadar:
  dört sürüm için 31.931, 31.986, 32.033 ve 31.858 ms, ardından 31.625, 31.977, 31.991 ve 31.937 ms
  (`research/2026-12-26-0.1.43/rounds/before-f25/`).

### Anlamsız bir işlev (M16)

Soru, bir yorumlayıcının hızının yanına kod eklendiğinde ne kadar kaydığıydı. 0.1.42'nin kaynağından
`cargo install --locked --path` ile, aynı klasörden birbiri ardına on bir program derlendi: kaynak
değiştirilmeden, ve on kez, kaynağa hiçbir şeyin ihtiyaç duymadığı bir işlev eklenerek; küçük bir
işlev (tek bir ifade) ya da büyük bir işlev (metin biçimlendiren beş kollu bir döngü), dosyanın beş
yerinden birinde (yorumlayıcının önünde, analizin süreçlerinin önünde, crate'lerin hazırlığının
önünde, komut satırının önünde, sonda), programın başlangıcında bir kez çağrılarak. Değiştirilmemiş
program, paketlenmiş crate'inden kurulan 0.1.42'nin baytlarına sahiptir ve iki kez derlendiğinde
aynı baytlara sahipti. Bir turun on iki programından ikisi olarak çalıştı. Sırayla 15 tur, iki kez,
ikincisi ters sırayla, 19:52'den 20:21'e kadar, 1.1'lik bir yükte; fib(27), turların medyanı,
milisaniye (`research/2026-12-26-0.1.43/one-function/`).

| Program | ilk geçiş | ters |
| --- | ---: | ---: |
| değiştirilmemiş | 32.126 | 32.376 |
| değiştirilmemiş, yine aynı dosya | 32.589 | 32.071 |
| küçük, yorumlayıcının önünde | 31.426 | 31.464 |
| büyük, yorumlayıcının önünde | 31.497 | 31.558 |
| küçük, analizin süreçlerinin önünde | 31.835 | 31.757 |
| büyük, analizin süreçlerinin önünde | 32.033 | 31.959 |
| küçük, crate'lerin hazırlığının önünde | 31.785 | 31.810 |
| büyük, crate'lerin hazırlığının önünde | 32.094 | 32.065 |
| küçük, komut satırının önünde | 31.865 | 31.897 |
| büyük, komut satırının önünde | 32.032 | 32.027 |
| küçük, sonda | 31.804 | 31.814 |
| büyük, sonda | 32.060 | 31.939 |

- **Bir program kendi yanında:** aynı dosyanın iki başlatması ilk geçişte yüzde 1.4, ikincisinde
  yüzde 1.0 ayrı durur ve biri geçişler arasında yüzde 1.6 kayar.
- **Tek bir işlev yorumlayıcıyı yaklaşık yüzde 2 kaydırır:** işlev yorumlayıcının önündeyken, küçük
  ya da büyük, fib(27) iki geçişte de 31.4 ila 31.6 ms sürer, değiştirilmemiş programın 32.1 ila
  32.6 ms'sinin yanında. Bunu bir turdaki programların sırası yapmaz: ters geçiş aynısını gösterir.
- **Bütün yayılım** on bir programda 31.426 ila 32.589 ms'dir, en düşüğün yüzde 3.7'si.
- **Eşik.** 0.1.43'ten itibaren, zamanı yorumlayıcının zamanı olan bir satır için iki sürüm
  arasındaki bir fark ancak yüzde 4'ün üzerinde bir kayıp ya da kazanç sayılır; kurulu programların
  sırayla turlarında, bir kez ters sırayla tekrarlanarak. Turlar ayrıca sabit bir sürüme, kurulduğu
  haliyle 0.1.40'a karşı da çalışır; ona olan uzaklık için de aynı eşik geçerlidir. Kural, bu
  ölçümün neyi ayırt edemediğini söyler; altında hiçbir şeyin olmadığını söylemez.
- **Aranmayan:** makine kodunun hangi özelliğinin zamanı kaydırdığı. Bunun kolları, döngünün ve
  işlevlerin hizalaması ve işlevlerin sırası, açıktır (M16). **0.1.44'te aranan:** Linux'ta bu,
  döngülerin nereye düştüğüdür, 0.1.44'teki "Döngülerin hizalaması" bölümüne bakın, ve eşik yalnızca
  x86_64 üzerinde Linux için gösterilir.

### 0.1.43'ün tam ölçümü, 2026-12-27'de eklendi

Sakin bir makinede, yayından sonra 2026-12-26 23:04'ten 00:39'a kadar ölçüldü. `measure.py`
betiğinin her aşaması, crates.io'dan kuruldukları haliyle iki programla çalıştı: 2,713,472 baytlık
0.1.42 ve 2,732,456 baytlık 0.1.43; günlük "built alike" der
(`research/2026-12-26-0.1.43/measurement-full/`). 0.9'un altında bir yük için 37 beklemenin hepsi ona
ulaştı, en uzunu 125 s sonra, ve başka süreçler bir çalıştırma sırasında 0.02 ila 0.06 işlemci
kullandı. Çekirdeğin bildirdiği girdi ve çıktı baskısı, tüm çalıştırma boyunca her 30 s'de bir
okundu: medyanda son 10 s'nin yüzde 0.1'i, p95'te yüzde 32.5 ve en fazla yüzde 67.6 idi. Sırayla üç
çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri, milisaniye.

| Ölçüm | Örnek sayısı | 0.1.42 medyan | 0.1.42 p95 | 0.1.43 medyan | 0.1.43 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.440 ila 7.734 | 7.844 ila 9.228 | 7.261 ila 7.405 | 8.131 ila 10.013 |
| yeni bir sürecin ilk isteği | 20 | 36.762 ila 43.773 | 55.036 ila 59.571 | 36.113 ila 38.825 | 45.850 ila 53.892 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.182 ila 0.190 | 0.240 ila 0.254 | 0.161 ila 0.199 | 0.202 ila 0.239 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.239 ila 6.281 | 8.779 ila 9.139 | 6.167 ila 6.279 | 7.710 ila 9.616 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.925 ila 8.017 | 10.648 ila 11.719 | 7.951 ila 8.020 | 9.214 ila 11.012 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.395 ila 10.568 | 11.598 ila 14.906 | 10.399 ila 10.516 | 12.537 ila 15.151 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.620 ila 36.155 | 45.862 ila 48.930 | 35.727 ila 36.115 | 45.803 ila 50.111 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.802 ila 24.908 | 33.791 ila 34.264 | 24.771 ila 24.868 | 32.709 ila 33.838 |
| fib(27) isteği, yorumlanmış | 30 | 31.549 ila 32.250 | 33.128 ila 34.580 | 31.696 ila 31.764 | 32.655 ila 33.166 |
| adım sınırının durdurduğu istek | 10 | 484.081 ila 491.646 | 496.290 ila 505.831 | 477.198 ila 486.877 | 486.261 ila 507.262 |
| bir kaydı saklayan form (`sync_all`) | 300 | 66.984 ila 67.043 | 78.158 ila 78.186 | 66.993 ila 67.096 | 78.152 ila 100.675 |
| zaten saklanmış bir kayıt için form | 300 | 0.424 ila 0.460 | 0.528 ila 0.769 | 0.414 ila 0.422 | 0.705 ila 0.735 |

- **On satırın medyanları 0.1.42'ninkilerle örtüşür, ikisi daha düşüktür ve hiçbiri daha yüksek
  değildir:** süreç başlangıcı, 7.440 ila 7.734 ms'nin yanında 7.261 ila 7.405 ms, ve zaten
  saklanmış bir kayıt için form, 0.424 ila 0.460 ms'nin yanında 0.414 ila 0.422 ms. 0.1.43'te
  ikisinden biri için hiçbir şey değiştirilmedi, ve hiçbiri bir kazanç sayılmaz.
- **Yorumlayıcının satırları örtüşür:** fib(27) 31.549 ila 32.250 ms'nin yanında 31.696 ila 31.764
  ms, adım sınırının durdurduğu istek 484.081 ila 491.646 ms'nin yanında 477.198 ila 486.877 ms
  sürer. Bu, yukarıdaki sırayla turlarla uyuşur.
- **On bir örnek programdan biri dışarıda kalır,** `math.rs`, 3.215 ila 3.252 ms'nin yanında 3.267
  ila 3.315 ms, aynı adımlarla yüzde 1.6 daha yüksek: yüzde 4'lük eşiğin altında, adlandırıldı ve
  bir kayıp olarak okunmadı.
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.43 ile 14.29 ila 14.96 s, 0.1.42 ile 14.61 ila
  14.74 s sürer; her biri için sırayla üçer başlatma.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.4 ila 35.6
  ms, sakin bir makinede dört sayfada dört istemciyle 35.5 ila 35.7 ms ve her işlemci meşgulken
  100.9 ila 101.6 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 62.2 ila 62.7 MiB
  anonim bellek tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.43 ile 132.2 MiB, 0.1.42 ile 135.1
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.43 ile 100,000 ve
  0.1.42 ile 20,000 hazırlık: 20,000'den sonra analiz süreçleri 338.9 MiB anonim bellek tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme),
  0.1.42 ise 319.7 MiB, ve 100,000'den sonra 353.3 MiB. 0.1.43'ün dördünden biri 20,000'den itibaren
  yaklaşık 93 MiB'lik üst basamakta durdu, diğerleri 0.1.42'nin dördü gibi 73 MiB civarında
  (envanterin M1 maddesi). **2026-12-27'de düzeltildi:** bunlar bir dağılımdan tek tek
  çalıştırmalardır ve sürümler arasında hiçbir fark göstermez; 0.1.44'teki "Analiz süreçlerinin
  belleği, yeniden ölçüldü" bölümüne bakın.
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 20.9 ila 21.1 ms sürer; bir oturumun iki süreci 200 kaydetmeden sonra 147.3 ila 147.9 MiB
  tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 392 ila 412 ms'de hazırlar,
  sonraki başlatmalar 125 ila 129 ms sürer; sayfanın bir değişikliğinden sonraki istek medyanda 6.82
  ila 6.92 ms, `Cargo.toml` değişikliğinden sonra 131.7 ila 133.4 ms sürer. Başka taşma
  denetimlerine sahip bir paketle sonraki başlatmalar 248.48 ila 248.94 ms, `Cargo.toml`
  değişikliğinden sonraki istek 246.29 ila 248.21 ms sürer.

### Bir Mac'te 0.1.43, 2026-12-26'da eklendi

Yayımlanan 0.1.43'ün Apple Silicon'lu bir Mac'te (macOS 27.3, `aarch64-apple-darwin`) tek tek
çalıştırmaları; "Rusterpret Debugger" ajanı tarafından etiketin kabulünde alındı, `measure.py` ile
değil ve sakin olduğu bilinen bir makinede değil: ilk iki kurulum bir süre yan yana çalıştı
(`research/2026-12-26-0.1.43/mac-v0.1.43/`).

| Ne | Saniye |
| --- | ---: |
| etiketin kurucusu, boş bir yere | 18.62 |
| `cargo install rusterpret@0.1.43 --locked` | 18.62 |
| README'deki tek satır | 18.14 |
| `cargo install --locked` ile 0.1.42'den güncelleme | 17.63 |
| boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 8.702 |
| aynı başlatma, ilk yanıt tamamlanana kadar | 8.864 |

## 0.1.42

2026-12-26'da, 0.0.3 altında anlatılan Linux makinesinde, aynı toolchain'le, 15:39'dan 17:18'e
kadar, sakin bir makinede ölçüldü: sistemin günlük denetimi bir saat önce bitmişti, 0.9'un altında
bir yük için 37 beklemenin tümü ona ulaştı, en uzunu 120 s sonra, ve başka süreçler bir çalıştırma
sırasında 0.01 ila 0.05 işlemci kullandı. Çekirdeğin bildirdiği, her 30 s'de bir okunan girdi ve
çıktı baskısı medyanda son 10 s'nin yüzde 0.1'i, p95'te yüzde 43.4 ve en fazla yüzde 76.0 idi. İki
programın da bir kullanıcının kurduğu haliyle ilk tam ölçümüdür: `measure.py` betiğinin her aşaması
crates.io'dan 0.1.41 (2,712,784 bayt) ve paketlenmiş crate'inden, checkout'un dışına kurulan 0.1.42
(2,713,392 bayt) ile çalıştı. Bir isteğin yolunda değişen: hiçbir şey; program 0.1.41'den `about`
içindeki bir alanda ve macOS'ta yaptığı şeyde ayrılır
(`research/2026-12-26-0.1.42/measurement/`).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-25 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | `codegen-units = 1` ile `release` profili, `55c3be90` commit'inin paketlenmiş crate'inden kuruldu, 2,713,392 bayt |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.41, 2,712,784 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 37 beklemenin tümü 0.9'un altında bir yüke ulaştı; başka süreçler bir çalıştırma sırasında 0.01 ila 0.05 işlemci kullandı; hiçbir çalıştırma tekrarlanmadı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

### 0.1.42'de istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.41 medyan | 0.1.41 p95 | 0.1.42 medyan | 0.1.42 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.063 ila 7.211 | 8.012 ila 11.171 | 7.008 ila 7.579 | 10.160 ila 10.706 |
| yeni bir sürecin ilk isteği | 20 | 36.958 ila 43.299 | 58.220 ila 61.837 | 34.421 ila 36.118 | 46.112 ila 49.371 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.147 ila 0.197 | 0.177 ila 0.257 | 0.147 ila 0.211 | 0.180 ila 0.277 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.119 ila 6.278 | 7.072 ila 9.016 | 6.165 ila 6.304 | 8.214 ila 8.867 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.862 ila 7.965 | 10.226 ila 11.810 | 7.748 ila 7.936 | 8.565 ila 10.705 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.369 ila 10.468 | 12.930 ila 14.543 | 10.408 ila 10.444 | 11.381 ila 14.196 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.498 ila 35.687 | 45.312 ila 47.789 | 35.496 ila 35.578 | 44.973 ila 47.931 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.590 ila 24.927 | 32.646 ila 34.094 | 24.713 ila 24.769 | 33.436 ila 34.465 |
| fib(27) isteği, yorumlanmış | 30 | 31.123 ila 31.776 | 32.700 ila 32.940 | 32.400 ila 32.751 | 33.493 ila 34.334 |
| adım sınırının durdurduğu istek | 10 | 477.383 ila 493.654 | 493.527 ila 506.611 | 485.802 ila 496.059 | 504.489 ila 508.129 |
| bir kaydı saklayan form (`sync_all`) | 300 | 77.609 ila 89.265 | 79.053 ila 101.091 | 77.990 ila 144.610 | 79.044 ila 223.396 |
| zaten saklanmış bir kayıt için form | 300 | 0.427 ila 0.447 | 0.541 ila 0.766 | 0.410 ila 0.440 | 0.729 ila 0.786 |

- **fib(27) 0.1.42 ile daha yüksektir ve yorumlayıcının hiçbir satırı değişmedi:** 31.123 ila
  31.776 ms'nin yanında 32.400 ila 32.751 ms, yaklaşık yüzde 3. Kurulu programlarla sırayla bir kez
  daha bakıldı, 15 tur, turların medyanı, iki kez: 0.1.40 ile 31.563 ms, 0.1.41 ile 31.887 ms ve
  0.1.42 ile 32.679 ms, ikinci geçişte ise 31.451, 31.773 ve 32.122 ms; 0.1.42'nin checkout
  derlemesi o geçişte 32.120 ms sürdü, kurulu olanla aynı. Yani yorumlayıcı, değişiklikleri başka
  yerde olan iki sürümün her biriyle yüzde 1 ila 2.5 daha yavaşladı. Tek birim, 0.1.42'nin iki
  derlemesinin gösterdiği gibi, derlemeyi her klasörde aynı yaptı; yorumlayıcının hızını başka
  yerde eklenen koddan ayrı tutmadı, oysa 0.1.40 bunu yapacağını söylemişti. Neden araştırılmadı
  (envanterin M16 maddesi).
- **Adım sınırının durdurduğu istek örtüşür,** 477.383 ila 493.654 ms'nin yanında 485.802 ila
  496.059 ms, ve sırayla turlarda 478.736, 476.336 ve 481.956 ms, ardından 474.455, 477.209 ve
  485.617 ms sürdü: aynı yöne eğilir, daha az.
- **Yeni bir sürecin ilk isteği daha düşüktür,** 36.958 ila 43.299 ms'nin yanında 34.421 ila
  36.118 ms; bir kazanç sayılmaz. Diğer on satır örtüşür.
- **On bir örnek programdan ikisi daha düşük, biri daha yüksektir:** `doubled.rs` 0.167 ila
  0.199 ms'nin yanında 0.148 ila 0.162 ms ile, `abstractions.rs` 0.414 ila 0.433 ms'nin yanında
  0.375 ila 0.386 ms ile ve `details.rs` 0.805 ila 0.813 ms'nin yanında 0.836 ila 0.857 ms ile.
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.42 ile 14.57 ila 14.86 s, 0.1.41 ile 14.73 ila
  14.83 s sürer; her biri için sırayla üçer başlatma.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.3 ila 35.7
  ms, sakin bir makinede dört sayfada dört istemciyle 35.4 ila 35.7 ms ve her işlemci meşgulken 98.6
  ila 100.9 ms sürer.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.42 ile 133.2 MiB, 0.1.41 ile 133.1
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.42 ile 100,000 ve
  0.1.41 ile 20,000 hazırlık: 100,000'den sonra 0.1.42'nin dört analiz süreci 94.0, 75.4, 68.0 ve
  93.5 MiB anonim bellek tutar, sunucuyla birlikte 358.6 MiB; 20,000'den sonra 0.1.41'inkiler 72.3,
  73.8, 73.4 ve 72.4 MiB tutar, sunucuyla birlikte 317.5 MiB (envanterin M1 maddesi).
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 20.7 ila 21.0 ms sürer; bir oturumun iki süreci 200 kaydetmeden sonra 148.3 ila 148.4 MiB
  tutar.

### 0.1.42'de bir projenin sayfası

- **Paketleri sayfanın denetimlerini paylaşan bir proje, üç çalıştırma:** ilk başlatma
  bağımlılıkları 436 ila 458 ms'de hazırlar, sonraki başlatmalar 126 ila 127 ms'de; sayfanın bir
  değişikliğinden sonraki istek medyanda 6.78 ila 6.93 ms, `Cargo.toml` değişikliğinden sonra 132.0
  ila 133.3 ms sürer.
- **Bir paketin başka taşma denetimlerine sahip olduğu bir proje, üç çalıştırma:** ilk başlatma
  adres yazdırılana kadar 703.50 ila 735.94 ms sürer, sonraki başlatmalar medyanda 245.98 ila 249.25
  ms, `Cargo.toml` değişikliğinden sonraki istek 245.05 ila 247.57 ms.

### Bir Mac'te 0.1.42, 2026-12-26'da eklendi

Yayımlanan 0.1.42'nin Apple Silicon'lu bir Mac'te (macOS 27.3, `aarch64-apple-darwin`) tek tek
çalıştırmaları; "Rusterpret Debugger" ajanı tarafından etiketin kabulünde alındı, `measure.py` ile
değil ve sakin olduğu bilinen bir makinede değil: kurulumların bazıları bir testin derlemesiyle
çakıştı (`research/2026-12-26-0.1.42/mac-v0.1.42/`).

| Ne | Saniye |
| --- | ---: |
| etiketin kurucusu, boş bir yere | 17.080 |
| `cargo install rusterpret@0.1.42 --locked` | 17.056 |
| README'deki tek satır | 18.650 |
| `cargo install --locked` ile 0.1.41'den güncelleme | 15.540 |
| boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 7.455 |
| aynı başlatma, ilk yanıt tamamlanana kadar | 7.594 |

0.1.41'in boş bir önbellek klasörüyle ilk başlatması orada adres yazdırılana kadar 7.484 s sürdü,
o da tek bir başlatma.

## 0.1.41

**Sakin bir makinede değil ve release'in tam ölçümü değil.** Sistemin günlük denetimi (`aide`) diski
2026-12-26'da 04:24'ten öğleden sonraya kadar yükledi: 0.9'un altında bir yük için 12 beklemenin
hiçbiri ona ulaşmadı ve çekirdeğin bildirdiği, her 30 s'de bir okunan girdi ve çıktı baskısı
medyanda son 10 s'nin yüzde 67.6'sı, p95'te yüzde 91.5 ve en fazla yüzde 94.5 idi. 0.1.41 bir
güvenlik hatasını düzeltir ve koordinatör onun sakin bir diski beklemeyeceğine karar verdi. Burada
duranlar, `measure.py` betiğinin `benchmarks`, `crates` ve `instances` aşamalarıdır, 12:07'den
12:40'a kadar; başka süreçler bir çalıştırma sırasında 0.02 ila 0.08 işlemci kullandı. Tam ölçüm
sakin bir diskte izler ve aşağıya eklenir.

İki programın da bir kullanıcının kurduğu haliyle ilk ölçümüdür: crates.io'dan 0.1.40 (2,705,784
bayt) ve paketlenmiş crate'inden, checkout'un dışına kurulan 0.1.41 (2,712,704 bayt); günlük ikisini
hash'lerinin ilk haneleriyle adlandırır ve "built alike" der
(`research/2026-12-26-0.1.41/measurement-under-pressure/`). Bir isteğin yolunda değişen: standart
kütüphanenin kapatılması, bir sayfa bir sınırda durdurulduktan sonra çalışır; geri kalanı, bir
hazırlıktan önceki retler ve kapalı olan bir seçenektir.

### 0.1.41'de istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye, yukarıda adı geçen baskı altında.

| Ölçüm | Örnek sayısı | 0.1.40 medyan | 0.1.40 p95 | 0.1.41 medyan | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.917 ila 6.997 | 7.660 ila 11.367 | 6.957 ila 7.094 | 7.827 ila 10.442 |
| yeni bir sürecin ilk isteği | 20 | 36.049 ila 37.556 | 48.926 ila 50.612 | 35.254 ila 35.891 | 37.749 ila 59.295 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.147 ila 0.198 | 0.181 ila 0.223 | 0.169 ila 0.182 | 0.221 ila 0.246 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.229 ila 6.305 | 8.925 ila 9.374 | 6.146 ila 6.223 | 7.192 ila 9.218 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.851 ila 8.020 | 8.775 ila 10.376 | 7.905 ila 8.104 | 8.935 ila 11.254 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.390 ila 10.648 | 13.710 ila 14.866 | 10.472 ila 10.543 | 12.977 ila 15.384 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.588 ila 35.919 | 46.752 ila 48.629 | 35.513 ila 35.815 | 47.568 ila 49.943 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.710 ila 25.016 | 32.897 ila 81.562 | 24.758 ila 24.919 | 34.300 ila 34.659 |
| fib(27) isteği, yorumlanmış | 30 | 31.258 ila 31.627 | 32.412 ila 33.679 | 31.302 ila 31.817 | 33.108 ila 34.488 |
| adım sınırının durdurduğu istek | 10 | 482.519 ila 491.702 | 494.629 ila 534.813 | 472.963 ila 491.730 | 492.743 ila 500.573 |
| bir kaydı saklayan form (`sync_all`) | 300 | 167.165 ila 211.928 | 199.733 ila 268.426 | 133.283 ila 233.704 | 156.012 ila 437.192 |
| zaten saklanmış bir kayıt için form | 300 | 0.402 ila 0.441 | 0.762 ila 0.806 | 0.413 ila 0.446 | 0.545 ila 0.771 |

- **On satırın medyanları 0.1.40'ınkilerle örtüşür, ikisi daha düşüktür ve hiçbiri daha yüksek
  değildir:** yeni bir sürecin ilk isteği, 36.049 ila 37.556 ms'nin yanında 35.254 ila 35.891 ms, ve
  7 satırlık bir düzenlemeden sonraki istek, 6.229 ila 6.305 ms'nin yanında 6.146 ila 6.223 ms. Bu
  baskı altında hiçbiri bir kazanç sayılmaz.
- **Bir kaydı saklayan form diski gösterir:** 0.1.41 ile 133 ila 234 ms ve 0.1.40 ile 167 ila 212
  ms; oysa ikisi de sakin bir diskte 78 ms sürer. `sync_all` için bekler.
- **On bir örnek programdan biri daha yüksektir,** `collections.rs`, 1.021 ila 1.028 ms'nin yanında
  1.036 ila 1.080 ms ile, aynı adımlarla; incelenmedi.

### 0.1.41'de bir projenin sayfası

- **Paketleri sayfanın denetimlerini paylaşan bir proje, üç çalıştırma:** sonraki başlatmalar
  medyanda 132.70 ila 133.91 ms, sayfanın bir değişikliğinden sonraki istek 6.76 ila 6.94 ms,
  `Cargo.toml` değişikliğinden sonra 132.18 ila 137.93 ms sürer; ilk başlatma, yüklü diskte, adres
  yazdırılana kadar 673 ila 1,485 ms sürdü.
- **Bir paketin başka taşma denetimlerine sahip olduğu bir proje, üç çalıştırma:** sonraki
  başlatmalar medyanda 246.08 ila 250.55 ms, `Cargo.toml` değişikliğinden sonraki istek 244.83 ila
  246.76 ms sürer: 0.1.39 ve 0.1.40'taki gibi.
- **Bir analizin bellek sınırı** (`--analysis-memory 4096`): sunucunun başlatılmasından bir sayfanın
  ilk yanıtına kadar onunla medyanda 41.47 ms, onsuz 40.23 ms sürdü; checkout derlemesi üzerinde
  sırayla 20 başlatma, inceleme makinede takımını çalıştırırken (5 ila 6'lık bir yük). Aşağıdaki tam
  ölçümde sakin bir makinede tekrarlandı (`research/2026-12-26-0.1.41/analysis-memory/`).

### 0.1.41'in tam ölçümü, 2026-12-26'da eklendi

Sakin makinede, 0.1.42'nin ölçümünden sonra 17:32'den 19:15'e kadar ölçüldü. `measure.py` betiğinin
her aşaması, crates.io'dan kuruldukları haliyle iki programla çalıştı: 2,705,784 baytlık 0.1.40 ve
2,712,784 baytlık 0.1.41; günlük "built alike" der
(`research/2026-12-26-0.1.41/measurement-full/`). 0.9'un altında bir yük için 37 beklemenin 34'ü
ona ulaştı. Ulaşmayan üçünün her biri, ölçümün kendisinin her işlemciyi meşgul tutmuş bir aşamasının
ardından geldi: `endurance` aşamasının ikinci ve üçüncü çalıştırması 1.16 ve 1.81'lik bir yükte,
`interface` aşamasının ilk çalıştırması uzun çalıştırmadan sonra 2.02'de başladı. Başka süreçler bir
çalıştırma sırasında 0.02 ila 0.13 işlemci kullandı. Çekirdeğin bildirdiği girdi ve çıktı baskısı,
tüm çalıştırma boyunca her 30 s'de bir okundu: medyanda son 10 s'nin yüzde 0.2'si, p95'te yüzde 53.6
ve en fazla yüzde 70.2 idi. Sırayla üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye; bir karşılaştırma için bu sayılar, baskı altında alınmış olan yukarıdakilerin yerini
alır.

| Ölçüm | Örnek sayısı | 0.1.40 medyan | 0.1.40 p95 | 0.1.41 medyan | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.969 ila 7.285 | 7.711 ila 11.144 | 6.867 ila 7.103 | 7.636 ila 9.402 |
| yeni bir sürecin ilk isteği | 20 | 36.399 ila 38.035 | 53.353 ila 61.046 | 35.968 ila 37.815 | 52.196 ila 53.458 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.148 ila 0.159 | 0.183 ila 0.224 | 0.171 ila 0.209 | 0.225 ila 0.250 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.208 ila 6.281 | 7.045 ila 9.018 | 6.250 ila 6.358 | 8.758 ila 9.268 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.816 ila 8.042 | 8.941 ila 11.622 | 7.932 ila 8.034 | 8.963 ila 11.137 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.401 ila 10.522 | 14.464 ila 16.102 | 10.415 ila 10.555 | 11.620 ila 15.281 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.716 ila 36.236 | 45.387 ila 49.581 | 35.406 ila 36.746 | 44.068 ila 50.033 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.640 ila 24.861 | 33.356 ila 33.851 | 24.686 ila 24.908 | 33.240 ila 33.709 |
| fib(27) isteği, yorumlanmış | 30 | 31.234 ila 31.744 | 32.498 ila 33.248 | 31.099 ila 31.846 | 32.641 ila 34.058 |
| adım sınırının durdurduğu istek | 10 | 471.059 ila 482.168 | 487.590 ila 499.204 | 483.371 ila 489.046 | 491.090 ila 502.126 |
| bir kaydı saklayan form (`sync_all`) | 300 | 78.121 ila 89.461 | 78.983 ila 101.140 | 78.106 ila 211.394 | 79.029 ila 245.138 |
| zaten saklanmış bir kayıt için form | 300 | 0.415 ila 0.440 | 0.681 ila 0.772 | 0.425 ila 0.448 | 0.700 ila 0.766 |

- **On satırın medyanları 0.1.40'ınkilerle örtüşür, ikisi daha yüksektir.** Adım sınırının
  durdurduğu istek 471.059 ila 482.168 ms'nin yanında 483.371 ila 489.046 ms sürer, yaklaşık yüzde
  1.5 daha fazla; fib(27) örtüşür. 0.1.42'nin sırayla turları 0.1.41'in yorumlayıcısını 0.1.40'ınkinden
  yaklaşık yüzde 1 daha yavaş gösterir (envanterin M16 maddesi), ve bu satır da aynı yöne eğilir.
- **Yeniden kullanılan bir sürümde istek, programlar arasında bir fark göstermez:** burada 0.1.41
  ile daha yüksektir, 0.148 ila 0.159 ms'nin yanında 0.171 ila 0.209 ms, oysa aynı çalıştırmaların
  örnekler tablosunda sorulan aynı 7 satırlık program ters yönde durur, 0.172 ila 0.198 ms'nin
  yanında 0.1.41 ile 0.148 ila 0.172 ms. 0.1.42'nin ölçümünde aynı kurulu 0.1.41, 0.147 ila 0.197
  ms sürdü. Satır çalıştırmadan çalıştırmaya iki düzey arasında hareket eder (envanterin M5 maddesi).
- **Bir kaydı saklayan form, her programın bir çalıştırmasında diski gösterir:** 0.1.41'in ikinci
  çalıştırmasında 211.394 ms ve 0.1.40'ın üçüncüsünde 89.461 ms'lik bir medyan; diğer çalıştırmalar
  ise 78.1 ms sürer. `sync_all` için bekler.
- **On bir örnek programdan üçü dışarıda kalır:** `collections.rs` ve `math.rs` 0.1.41 ile daha
  düşük, 1.043 ila 1.075 ms'nin yanında 1.030 ila 1.037 ms ve 3.279 ila 3.300 ms'nin yanında 3.234
  ila 3.246 ms, ve `integers.rs` daha yüksek, 8.499 ila 8.542 ms'nin yanında 8.624 ila 9.245 ms, her
  biri aynı adımlarla (envanterin M5 maddesi).
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.41 ile 14.70 ila 14.81 s, 0.1.40 ile 14.30 ila
  14.92 s sürer; her biri için sırayla üçer başlatma.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.3 ila 35.7
  ms, sakin bir makinede dört sayfada dört istemciyle 35.6 ila 35.7 ms ve her işlemci meşgulken 99.1
  ila 101.7 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 61.9 ila 63.9 MiB
  anonim bellek tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.41 ile 134.9 MiB, 0.1.40 ile 132.3
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.41 ile 100,000 ve
  0.1.40 ile 20,000 hazırlık: 20,000'den sonra analiz süreçleri 321.1 MiB anonim bellek tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme),
  0.1.40 ise 331.9 MiB, ve 100,000'den sonra 364.1 MiB (envanterin M1 maddesi).
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 21.8 ila 21.9 ms sürer; bir oturumun iki süreci 200 kaydetmeden sonra 148.3 ila 163.3 MiB
  tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 398 ila 431 ms'de hazırlar,
  sonraki başlatmalar 123 ila 125 ms sürer; sayfanın bir değişikliğinden sonraki istek medyanda 6.80
  ila 6.91 ms, `Cargo.toml` değişikliğinden sonra 132.6 ila 133.6 ms sürer. Başka taşma
  denetimlerine sahip bir paketle sonraki başlatmalar 246.32 ila 255.71 ms, `Cargo.toml`
  değişikliğinden sonraki istek 244.51 ila 246.90 ms sürer.
- **Sakin bir makinede bir analizin bellek sınırı** (`--analysis-memory 4096`): sunucunun
  başlatılmasından bir sayfanın ilk yanıtına kadar onunla medyanda 42.69 ms, onsuz 41.42 ms sürdü;
  Linux'taki yolu 0.1.41'inki olan kurulu 0.1.42 ile sırayla 20 başlatma
  (`research/2026-12-26-0.1.41/analysis-memory/price-quiet.txt`). Bir sunucunun her başlatılmasında
  yaklaşık 1.3 ms, yük altındaki gibi.

## 0.1.40

**Yayından sonra düzeltildi:** bu bölümün sayıları checkout derlemelerini karşılaştırır. Ardından
sırayla 15 turda sorulan kurulu programlar fib(27) için 32.185 ms (0.1.38), 31.485 ms (0.1.39) ve
31.758 ms (0.1.40) sürdü: 16 birimle her derleme yaklaşık yüzde 2.5'lik bir aralık içinde bir yere
düşer ve aşağıda adı geçen kayıp, kullanıcıların kurduğu programın değil, 0.1.39'un checkout
derlemesinin kaybıydı (değişiklik günlüğü, "0.1.40'ın yayını").

2026-12-25 ve 2026-12-26'da, 0.0.3 altında anlatılan Linux makinesinde, 0.1.39 ile aynı
toolchain'le, sakin bir makinede ölçüldü. Değişen: programın hiçbir satırı; release derlemesi, 16
birime bölündüğü yerde artık tek bir birimdir (`codegen-units = 1`). İlk kez bir ölçümün iki
programı aynı biçimde derlendi: `measure.py` betiğinin her aşaması, programı etiketin programı olan
`c674ffa8` release derlemesi üzerinde, 0.1.38'in checkout'unun (`e5876431`) release derlemesine
karşı, 21:04'ten 22:38'e kadar çalıştı: 0.9'un altında bir yük için 37 beklemenin tümü ona ulaştı,
en uzunu 115 s sonra, ve başka süreçler bir çalıştırma sırasında 0.01 ila 0.04 işlemci kullandı;
bu artık her aşamada sayılır (değişiklik günlüğüne bakın). Çekirdeğin bildirdiği girdi ve çıktı
baskısı her 30 s'de bir okundu: medyanda son 10 s'nin yüzde 0.1'i, p95'te yüzde 38.9 ve en fazla
yüzde 71.9 idi. 0.1.39'un release derlemesine (`4dfd9470`, 3,081,352 bayt) karşı aynısı 00:25'ten
02:05'e kadar çalıştı: 38 beklemenin tümü yüke ulaştı, en uzunu 185 s sonra; `reread` aşamasının bir
çalıştırması tekrarlandı, çünkü başka süreçler onun sırasında 1.41 işlemci kullanmıştı, ve tutulan
çalıştırmalar sırasında başka süreçler 0.02 ila 0.04 işlemci kullandı; baskı medyanda yüzde 0.1,
p95'te yüzde 40.7 ve en fazla yüzde 68.9 idi (`research/2026-12-25-0.1.40/`).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-25 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | `codegen-units = 1` ile `release` profili, 2,705,688 baytlık ikili dosya, `c674ffa8` commit'inin derlemesi |
| Karşılaştırılan | 0.1.38'in (`e5876431`, 3,036,104 bayt) ve 0.1.39'un (`4dfd9470`, 3,081,352 bayt) checkout'larının release derlemeleri, cargo varsayılanları |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 37 ve 38 beklemenin tümü 0.9'un altında bir yüke ulaştı; tutulan çalıştırmalar sırasında başka süreçler 0.01 ila 0.04 işlemci kullandı; ikinci ölçümde `reread` aşamasının bir çalıştırması tekrarlandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

### 0.1.40'ta istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.38 medyan | 0.1.38 p95 | 0.1.40 medyan | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.955 ila 7.089 | 7.686 ila 11.188 | 7.049 ila 7.577 | 8.001 ila 9.904 |
| yeni bir sürecin ilk isteği | 20 | 36.181 ila 43.890 | 51.057 ila 61.108 | 35.597 ila 44.195 | 50.947 ila 55.521 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.160 ila 0.184 | 0.209 ila 0.239 | 0.190 ila 0.197 | 0.227 ila 0.234 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.171 ila 6.234 | 6.761 ila 9.340 | 6.080 ila 6.322 | 7.052 ila 9.504 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.810 ila 8.056 | 9.233 ila 10.997 | 7.909 ila 7.914 | 8.829 ila 19.594 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.374 ila 10.582 | 11.533 ila 12.017 | 10.464 ila 10.625 | 11.568 ila 13.794 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.543 ila 36.896 | 45.275 ila 50.656 | 35.370 ila 35.937 | 43.212 ila 48.640 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.566 ila 25.006 | 32.645 ila 34.363 | 24.746 ila 24.852 | 26.301 ila 34.802 |
| fib(27) isteği, yorumlanmış | 30 | 31.138 ila 32.143 | 32.538 ila 42.855 | 31.251 ila 31.602 | 32.593 ila 32.647 |
| adım sınırının durdurduğu istek | 10 | 476.649 ila 487.668 | 489.447 ila 519.144 | 476.515 ila 482.145 | 484.635 ila 494.499 |
| bir kaydı saklayan form (`sync_all`) | 300 | 78.093 ila 78.177 | 78.975 ila 89.184 | 78.085 ila 78.101 | 79.206 ila 89.947 |
| zaten saklanmış bir kayıt için form | 300 | 0.408 ila 0.438 | 0.640 ila 0.777 | 0.415 ila 0.436 | 0.659 ila 0.716 |

- **On bir satırın medyanları 0.1.38'inkilerle örtüşür,** aralarında fib(27), 31.138 ila 32.143
  ms'nin yanında 31.251 ila 31.602 ms, ve adım sınırının durdurduğu istek, 476.649 ila 487.668 ms'nin
  yanında 476.515 ila 482.145 ms: derlemeye karşı derleme, 0.1.39'un yüzde 3.9 ve 2.5 daha yüksek
  olduğu iki satır.
- **Bir satır daha yüksektir: 7 satırlık yeniden kullanılan bir sürümde istek,** 0.160 ila 0.184
  ms'nin yanında 0.190 ila 0.197 ms. On bir örnek programdan ikisi daha yüksektir, `shapes.rs` 0.346
  ila 0.369 ms'nin yanında 0.372 ila 0.396 ms ile ve `integers.rs` 8.331 ila 8.476 ms'nin yanında
  8.563 ila 8.638 ms ile, ayrıca depodan okunan liste, 0.373 ila 0.390 ms'nin yanında 0.392 ila
  0.404 ms. Program başına sırayla 15 turla incelendi, her turda üç derleme art arda, turların
  medyanı: 7 satırlık sayfa 0.1.38 ile 0.345 ms, 0.1.39 ile 0.344 ms ve 0.1.40 ile 0.345 ms;
  `shapes.rs` 0.538, 0.539 ve 0.540 ms; `math.rs` 3.406, 3.372 ve 3.400 ms; `integers.rs` 8.723,
  8.772 ve 8.857 ms. Yani dördünden üçü aynıdır, ve `integers.rs` tek birim olarak derlendiğinde
  0.1.38'den yüzde 1.5, 0.1.39'dan yüzde 1.0 daha yavaştır, turlarının yayılımı içinde (8.648 ila
  9.116, 8.678 ila 8.925 ve 8.735 ila 9.475 ms). Tek birim, fib(27) ve adım sınırına 0.1.38'in
  hızını geri verir ve her programı daha hızlı yapmaz (`interpreter-speed/rounds-7-pages.txt`).

0.1.39'un release derlemesine karşı:

| Ölçüm | Örnek sayısı | 0.1.39 medyan | 0.1.39 p95 | 0.1.40 medyan | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.019 ila 7.049 | 7.827 ila 7.840 | 7.042 ila 7.219 | 7.967 ila 8.006 |
| yeni bir sürecin ilk isteği | 20 | 37.140 ila 39.416 | 47.076 ila 59.883 | 36.040 ila 46.635 | 49.816 ila 59.186 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.163 ila 0.183 | 0.215 ila 0.227 | 0.159 ila 0.207 | 0.209 ila 0.262 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.153 ila 6.313 | 7.138 ila 8.637 | 6.229 ila 6.333 | 6.976 ila 8.897 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.936 ila 8.083 | 9.190 ila 11.022 | 7.912 ila 8.060 | 9.032 ila 11.495 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.352 ila 10.613 | 11.123 ila 15.514 | 10.316 ila 10.501 | 11.000 ila 11.784 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.883 ila 36.007 | 47.265 ila 49.326 | 35.720 ila 35.817 | 43.931 ila 49.109 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.629 ila 24.805 | 33.080 ila 33.883 | 24.552 ila 24.939 | 32.611 ila 34.918 |
| fib(27) isteği, yorumlanmış | 30 | 31.692 ila 32.241 | 32.830 ila 36.758 | 31.089 ila 31.117 | 32.559 ila 32.773 |
| adım sınırının durdurduğu istek | 10 | 486.391 ila 491.181 | 493.962 ila 506.474 | 472.841 ila 477.433 | 484.453 ila 490.227 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.156 ila 78.110 | 78.979 ila 79.062 | 77.784 ila 78.124 | 78.990 ila 79.306 |
| zaten saklanmış bir kayıt için form | 300 | 0.415 ila 0.457 | 0.743 ila 0.777 | 0.419 ila 0.443 | 0.524 ila 0.791 |

- **0.1.40 ile üç satır daha düşüktür ve hiçbiri daha yüksek değildir:** fib(27), 31.692 ila 32.241
  ms'nin yanında 31.089 ila 31.117 ms, adım sınırının durdurduğu istek, 486.391 ila 491.181 ms'nin
  yanında 472.841 ila 477.433 ms, ve 196 satırlık bir düzenlemeden sonraki istek, 35.883 ila 36.007
  ms'nin yanında 35.720 ila 35.817 ms. Bu, 0.1.39'un kaybının geri verilmesidir.
- **On bir örnek programdan ikisi 0.1.39 ile olduğundan daha yüksektir:** adımları çalıştırmadan
  çalıştırmaya değişen `system.rs`, 0.480 ila 0.487 ms'nin yanında 0.495 ila 0.519 ms ile, ve
  `math.rs` 3.115 ila 3.219 ms'nin yanında 3.232 ila 3.250 ms ile; 0.1.38'e karşı `math.rs`
  örtüşmüştü, ve sırayla 15 turda 0.1.39'un 3.372 ms'sinin yanında 3.400 ms sürdü, yüzde 0.8 daha
  fazla.
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.40 ile 14.49 ila 14.79 s, 0.1.38 ile 14.69 ila
  14.85 s sürer; her biri için sırayla üçer başlatma; ikinci ölçümde 0.1.39 ile 14.64 ila 14.83
  s'nin yanında 14.49 ila 14.79 s.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.3 ila 35.6
  ms, sakin bir makinede dört sayfada dört istemciyle 35.5 ila 35.7 ms ve her işlemci meşgulken 97.9
  ila 101.7 ms sürer.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.40 ile 135.1 MiB, 0.1.38 ile 135.7
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.40 ile 100,000 ve
  0.1.38 ile 20,000 hazırlık: 100,000'den sonra 0.1.40'ın dört analiz süreci 75.0, 73.4, 73.5 ve
  93.2 MiB anonim bellek tutar, sunucuyla birlikte 343.5 MiB; 20,000'den sonra 0.1.38'inkiler 92.9, 73.9, 73.0
  ve 93.1 MiB tutar, sunucuyla birlikte 361.0 MiB. İkinci ölçümde 0.1.40'ınkiler 100,000'den sonra 92.4, 93.4,
  92.2 ve 87.0 MiB tutar, sunucuyla birlikte 393.4 MiB, 0.1.39'unkiler ise 20,000'den sonra 72.7, 65.3, 57.0 ve
  86.9 MiB: aynı program, iki çalıştırma arasında 50 MiB fark (envanterin M1 maddesi: yaklaşık 19
  MiB'lık basamaklar her çalıştırmada başka bir anda gelir).
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 20.8 ila 21.1 ms, ikinci ölçümde 21.5 ila 21.7 ms sürer; bir oturumun iki süreci 200
  kaydetmeden sonra 147.6 ila 162.6 MiB tutar.

### 0.1.40'ta bir projenin sayfası

- **Paketleri sayfanın denetimlerini paylaşan bir proje, üç çalıştırma:** ilk başlatma
  bağımlılıkları 425 ila 429 ms'de hazırlar, sonraki başlatmalar 125 ila 128 ms'de; sayfanın bir
  değişikliğinden sonraki istek medyanda 6.86 ila 6.96 ms, `Cargo.toml` değişikliğinden sonra 131.8
  ila 132.2 ms sürer.
- **Bir paketin başka taşma denetimlerine sahip olduğu bir proje, üç çalıştırma:** ilk başlatma
  adres yazdırılana kadar 707.99 ila 805.61 ms sürer, sonraki başlatmalar medyanda 243.77 ila 249.33
  ms, sayfanın bir değişikliğinden sonraki istek 6.82 ila 6.97 ms, `Cargo.toml` değişikliğinden
  sonra 245.94 ila 246.79 ms: 0.1.39'daki gibi.

### 0.1.40'ta derleme ve kurulum

- **Programın derlemesi** boş bir target dizininden 23.5 s sürer, 0.1.39'un derlemesi ise 16.9 s
  sürmüştü; sakin makinede her biri için birer çalıştırma.
- **Bir kurulum,** `cargo install --locked --path` ile boş bir dizine, boş bir target dizinle, her
  biri sırayla üç kez: 0.1.40 ile 24.2 ila 24.4 s ve 0.1.39 ile 17.1 ila 17.5 s, 7 s ya da yüzde 41
  daha fazla. Paketlendiği haliyle crate checkout'un dışında 24.5 s'de kurulur ve boş bir önbellek
  klasörüyle ilk başlatması adresi 14.9 s sonra yazdırır
  (`research/2026-12-25-0.1.40/installation.txt`). Tek satırlık kurucu, aynı derlemeden önce
  crate'i indirir; 0.1.40 ile süresi değişiklik günlüğünde, yayının altında yer alır.
- **2026-12-26'da eklendi, bir Mac'te** (M5 Max, `aarch64-apple-darwin`, şebeke elektriğiyle,
  makinede başka işler varken ve karşılaştırma için sakin bir çalıştırma olmadan;
  `research/2026-12-25-0.1.40/mac-published/`): `cargo install --locked`, her biri dört eşli
  kurulum, indirmeler sıcakken, medyanda 0.1.39 ile 11.326 s ve 0.1.40 ile 15.477 s sürdü, 4.157 s
  ya da yüzde 36.7 daha fazla. fib(27), kurulu iki programın her birine 120 istek, medyanda 0.1.39
  ile 21.637 ms ve 0.1.40 ile 20.668 ms, p95'te 22.945 ve 21.909 ms sürdü: tek birimle yüzde 4.1
  daha az.

## 0.1.39

2026-12-25'te, 0.0.3 altında anlatılan Linux makinesinde, 0.1.38 ile aynı toolchain'le, sakin bir
makinede, `testctl.py full`'dan hemen sonra ölçüldü: 0.9'un altında bir yük için 12 beklemenin
tümü ona ulaştı, en uzunu 35 s sonra, ve başka süreçler bir çalıştırma sırasında 0.03 ila 0.45
işlemci kullandı. Çekirdeğin bildirdiği girdi ve çıktı baskısı her 30 s'de bir okundu: medyanda son
10 s'nin yüzde 0.9'u ve en fazla yüzde 55.6 idi; bu, bir çalıştırmanın sayfa önbelleğinden attığı
kütüphaneyi okuduğu anlardaydı. Bir isteğin yolunda değişen: paketleri sayfanın taşma denetimlerini
paylaşan bir proje için hiçbir şey; paketleri farklı olan bir proje için bağımlılıkların her
hazırlığında cargo'ya bir kez, bir derlemede her crate'e verdiği kimlik sorulur ve cargo bunun için
hiçbir derleyici başlatmaz. `measure.py` betiğinin `benchmarks`, `crates` ve `instances` aşamaları,
crates.io'dan kurulduğu haliyle 0.1.38'e karşı, 15:50'den 16:07'ye kadar, programı etiketin programı
olan `4dfd9470` release derlemesi üzerinde çalıştı. `crates` ve `instances` aşamaları yalnızca yeni
programı ölçer, bu yüzden 16:10'dan 16:11'e kadar 0.1.38'in programı olan `e5876431` release
derlemesi üzerinde bir kez daha çalıştılar (`research/2026-12-25-0.1.39/measurement/`, orada
`older-0.1.38-build/`).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-25 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 3,081,352 baytlık ikili dosya, `4dfd9470` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.38, 3,036,296 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 12 beklemenin tümü 0.9'un altında bir yüke ulaştı; başka süreçler bir çalıştırma sırasında 0.03 ila 0.45 işlemci kullandı; hiçbir çalıştırma tekrarlanmadı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

### 0.1.39'da istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.38 medyan | 0.1.38 p95 | 0.1.39 medyan | 0.1.39 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.127 ila 7.586 | 7.726 ila 10.107 | 7.029 ila 7.614 | 7.871 ila 10.873 |
| yeni bir sürecin ilk isteği | 20 | 37.561 ila 38.710 | 40.800 ila 60.001 | 37.694 ila 39.608 | 51.813 ila 62.215 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.160 ila 0.163 | 0.194 ila 0.223 | 0.149 ila 0.181 | 0.177 ila 0.230 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.284 ila 6.349 | 7.318 ila 8.985 | 6.179 ila 6.246 | 8.392 ila 9.215 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.790 ila 8.033 | 8.583 ila 9.089 | 7.934 ila 7.973 | 9.000 ila 10.945 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.397 ila 10.475 | 11.384 ila 14.649 | 10.381 ila 10.471 | 11.826 ila 15.251 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.289 ila 35.610 | 43.203 ila 47.128 | 35.655 ila 36.062 | 45.438 ila 48.703 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.771 ila 24.943 | 33.921 ila 34.040 | 24.786 ila 24.819 | 33.597 ila 34.239 |
| fib(27) isteği, yorumlanmış | 30 | 31.762 ila 31.955 | 32.996 ila 33.581 | 31.993 ila 32.148 | 32.905 ila 38.998 |
| adım sınırının durdurduğu istek | 10 | 479.142 ila 485.841 | 489.443 ila 500.221 | 481.632 ila 494.895 | 500.155 ila 523.376 |
| bir kaydı saklayan form (`sync_all`) | 300 | 77.749 ila 78.125 | 78.873 ila 78.996 | 67.697 ila 78.084 | 78.898 ila 79.050 |
| zaten saklanmış bir kayıt için form | 300 | 0.425 ila 0.438 | 0.739 ila 0.778 | 0.421 ila 0.436 | 0.754 ila 0.770 |

- **Dokuz satırın medyanları 0.1.38'inkilerle örtüşür, 0.1.39 ile biri daha düşük ve ikisi daha
  yüksektir.** Daha düşük: 7 satırlık bir düzenlemeden sonraki istek, 6.179 ila 6.246 ms ile 6.284
  ila 6.349 ms'nin yanında. Daha yüksek: 196 satırlık bir düzenlemeden sonraki istek, 35.655 ila
  36.062 ms ile 35.289 ila 35.610 ms'nin yanında, ve fib(27), 31.993 ila 32.148 ms ile 31.762 ila
  31.955 ms'nin yanında; 0.04 ila 0.77 ms ve 0.04 ila 0.39 ms daha fazla, yaklaşık yüzde 1 ve 0.7.
  Hiçbiri incelenmedi ve nedeni açıktır (envanterin M13 maddesi). Bir açıklama olarak değil, yalnızca
  büyüklük için, çünkü iki program aynı zaman aralığında çalıştı: 0.1.38'in derlemesi bu iki satırda
  sabah 35.376 ila 35.884 ms ve 30.232 ila 31.088 ms sürmüştü. Testin sürecindeki native fib(27)
  örtüşür, 0.1.39'un çalıştırmalarında 0.535 ila 0.547 ms ile 0.1.38'inkilerde 0.523 ila 0.556
  ms'nin yanında.
- **18:08'den 18:22'ye kadar tekrarlandı, yalnızca `benchmarks` aşaması,** 6 beklemenin tümü
  ulaştı, başka süreçler 0.03 ila 0.04 işlemci kullandı (ölçümün klasöründe `repeated/`):
  196 satırlık bir düzenlemeden sonraki istek örtüşür, 35.483 ila 35.874 ms ile 35.446 ila 35.643
  ms'nin yanında, ve fib(27) 0.05 ms ile örtüşür, 31.783 ila 32.417 ms ile 31.140 ila 31.830 ms'nin
  yanında. İlk ölçümde örtüşen iki satır bu ölçümde daha yüksektir: adım sınırının durdurduğu
  istek, 486.584 ila 486.645 ms ile 472.075 ila 484.745 ms'nin yanında, ve süreç başlangıcı, 7.282
  ila 7.464 ms ile 6.969 ila 7.071 ms'nin yanında. Her iki ölçümde de yalnızca yorumlayan iki istek
  0.1.39 ile daha yükseğe eğilim gösterir, en fazla yüzde 1; bunun programdan kaynaklanıp
  kaynaklanmadığı açıktır ve bir sonraki sürümde daraltılır (M13).
- **2026-12-26'da, 0.1.40'ın yayınından sonra düzeltildi:** aşağıdaki, checkout'ların iki
  derlemesi için geçerlidir. crates.io'dan kurulduğu haliyle 0.1.39 fib(27) için 31.485 ms sürdü,
  0.1.38 ise 32.185 ms, sırayla 15 turun medyanı: kurulu 0.1.39 daha yavaş değildi (0.1.40'ın
  değişiklik günlüğü, "Yayın").
- **2026-12-26'da eklendi, neden:** iki program aynı biçimde, checkout'larının release derlemeleri
  olarak derlendiğinde, 0.1.39 fib(27) için 31.998 ms sürdü, 0.1.38 ise 31.279 ms, sırayla 15
  turun medyanı, ve adım sınırında 475.868 ms'nin yanında 482.641 ms. Yorumlayıcının hiçbir satırı
  ikisi arasında farklı değildir; hazırlığın yeni kodu, derleyicinin programı bir release
  derlemesinin 16 birimine nasıl böldüğünü kaydırmıştı. Tek birim olarak derlendiğinde 0.1.39 ve
  0.1.38 31.374 ve 31.336 ms sürdü. 0.1.40 tek birim olarak derlenir (oraya bakın). Yukarıdaki tablonun sayıları,
  0.1.39'un checkout'unun derlemesini kurulduğu haliyle 0.1.38 ile karşılaştırır, yani farklı olan
  iki derlemeyi; bu yüzden daha az gösterdiler (`research/2026-12-25-0.1.40/interpreter-speed/`).
- **On bir örnek programdan ikisi daha düşüktür ve hiçbiri daha yüksek değildir,** aynı adımlarla:
  `abstractions.rs`, 0.377 ila 0.381 ms ile 0.383 ila 0.392 ms'nin yanında, ve `math.rs`, 3.196 ila
  3.244 ms ile 3.259 ila 3.310 ms'nin yanında.
- **İkili dosya, kurulduğu haliyle 0.1.38'inkinden 45,056 bayt daha büyüktür.**

### 0.1.39'da bir projenin sayfası

Her biri üç çalıştırma, milisaniye; bir başlatma adres yazdırılana kadar ölçülür, üç çalıştırmanın
en düşük ve en yüksek değeri. "0.1.38", `e5876431` release derlemesidir ve 0.1.39'dan üç dakika
sonra aynı `measure.py` ile ölçüldü.

| Ölçüm | Örnek sayısı | 0.1.38 | 0.1.39 |
| --- | ---: | ---: | ---: |
| paketler sayfanın denetimlerini paylaşır (`crates`): ilk başlatma | 1 | 405.16 ila 1,675.66 | 421.49 ila 450.17 |
| sonraki başlatmalar, medyan | 4 | 131.63 ila 133.90 | 132.63 ila 134.36 |
| değişmemiş bir istek, medyan | 2,000 | 0.42 ila 0.44 | 0.42 ila 0.51 |
| sayfanın bir değişikliğinden sonraki istek, medyan | 200 | 6.83 ila 6.99 | 6.77 ila 6.92 |
| `Cargo.toml` değişikliğinden sonraki istek, medyan | 20 | 131.50 ila 132.50 | 131.34 ila 132.71 |
| başka taşma denetimlerine sahip bir paket (`instances`): ilk başlatma | 1 | 587.78 ila 602.33 | 701.35 ila 723.14 |
| sonraki başlatmalar, medyan | 4 | 129.74 ila 131.28 | 244.17 ila 245.90 |
| değişmemiş bir istek, medyan | 2,000 | 0.43 ila 0.44 | 0.42 ila 0.55 |
| sayfanın bir değişikliğinden sonraki istek, medyan | 200 | 6.86 ila 6.92 | 6.75 ila 6.96 |
| `Cargo.toml` değişikliğinden sonraki istek, medyan | 20 | 130.24 ila 131.21 | 243.12 ila 244.29 |

- **Paketleri sayfanın denetimlerini paylaşan bir proje,** dışa aktaranın seçimi için hiçbir bedel
  ödemez: her satır örtüşür. 0.1.38'in üç ilk başlatmasından ilki 1,675.66 ms sürdü, diğer ikisi
  405.16 ve 429.34 ms; bu incelenmedi.
- **Bir paketin başka taşma denetimlerine sahip olduğu bir proje, bağımlılıkların her hazırlığında
  yaklaşık 113 ms öder;** bu, cargo'ya kimlikleri soran çağrının bedelidir: sonraki başlatmalar
  129.74 ila 131.28 ms'nin yanında 244.17 ila 245.90 ms, `Cargo.toml` değişikliğinden sonraki istek
  130.24 ila 131.21 ms'nin yanında 243.12 ila 244.29 ms, ilk başlatma 587.78 ila 602.33 ms'nin
  yanında 701.35 ila 723.14 ms sürer. Sayfanın bir değişikliğinden sonraki istek ve değişmemiş bir
  istek hiçbir bedel ödemez. Bu, envanterin M12 maddesinin istediği sayıdır: program,
  `[profile.dev.package.strsim] overflow-checks = false` ile `examples/crates`'tir, tek bir
  bağımlılık; daha fazla paketi olan bir proje ölçülmedi.
- **İki program tablonun ikinci yarısında aynı işi yapmaz:** 0.1.38, paylaşılan bir örneğin dışa
  aktaranını 0.1.39'dan başka türlü seçiyordu ve böyle bir örneğe başlatmadan başlatmaya farklı
  yanıt veriyordu. Fark, aynı işte bir hız kaybı değil, çağrının bedelidir.

## 0.1.38

2026-12-25'te, 0.0.3 altında anlatılan Linux makinesinde, 0.1.37 ile aynı toolchain'le, sakin bir
makinede ölçüldü: 05:31'deki bir yeniden başlatma sistemin günlük denetimini bitirmişti, 0.9'un
altında bir yük için 9 beklemenin tümü ona ulaştı, en uzunu 30 s sonra, ve başka süreçler bir
çalıştırma sırasında 0.03 ila 0.45 işlemci kullandı. Çekirdeğin bildirdiği girdi ve çıktı baskısı
her 30 s'de bir okundu: medyanda son 10 s'nin yüzde 2.1'i ve en fazla yüzde 42.2 idi; en yüksek
değerler, bir çalıştırmanın sayfa önbelleğinden attığı kütüphaneyi okuduğu anlardaydı. Bir isteğin
yolunda değişen: paketleri sayfanın taşma denetimlerini paylaşan bir proje için hiçbir şey;
paketleri farklı olan bir proje için derleyiciye her crate'in dışa aktardığı örnekler sorulur.
`measure.py` betiğinin `benchmarks` ve `crates` aşamaları, crates.io'dan kurulduğu haliyle 0.1.37'ye
karşı, 08:40'tan 08:54'e kadar, programı etiketin programı olan `e5876431` release derlemesi
üzerinde çalıştı (`research/2026-12-24-0.1.38/measurement/`).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-25 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 3,036,104 baytlık ikili dosya, `e5876431` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.37, 2,952,240 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 9 beklemenin tümü 0.9'un altında bir yüke ulaştı; başka süreçler bir çalıştırma sırasında 0.03 ila 0.45 işlemci kullandı; hiçbir çalıştırma tekrarlanmadı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

### 0.1.38'de istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.37 medyan | 0.1.37 p95 | 0.1.38 medyan | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.752 ila 7.336 | 10.373 ila 11.021 | 7.122 ila 7.142 | 7.766 ila 9.073 |
| yeni bir sürecin ilk isteği | 20 | 35.607 ila 37.700 | 46.288 ila 51.981 | 37.050 ila 49.078 | 58.654 ila 59.400 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.146 ila 0.169 | 0.182 ila 0.230 | 0.161 ila 0.189 | 0.203 ila 0.241 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.129 ila 6.334 | 7.866 ila 20.316 | 6.134 ila 6.300 | 8.635 ila 9.441 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.880 ila 7.996 | 8.789 ila 11.268 | 7.867 ila 7.975 | 9.022 ila 11.609 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.423 ila 10.568 | 11.734 ila 25.377 | 10.391 ila 10.432 | 11.078 ila 14.910 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.474 ila 35.578 | 45.376 ila 46.983 | 35.376 ila 35.884 | 44.233 ila 49.116 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.765 ila 24.943 | 33.476 ila 34.668 | 24.664 ila 24.818 | 31.752 ila 33.239 |
| fib(27) isteği, yorumlanmış | 30 | 31.199 ila 31.603 | 32.820 ila 37.698 | 30.232 ila 31.088 | 31.599 ila 32.729 |
| adım sınırının durdurduğu istek | 10 | 468.910 ila 487.772 | 494.761 ila 498.330 | 475.254 ila 480.590 | 482.513 ila 487.034 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.107 ila 67.132 | 78.274 ila 78.911 | 67.122 ila 67.154 | 78.471 ila 78.576 |
| zaten saklanmış bir kayıt için form | 300 | 0.398 ila 0.442 | 0.758 ila 0.809 | 0.438 ila 0.441 | 0.759 ila 0.795 |

- **On bir satırın medyanları 0.1.37'ninkilerle örtüşür, biri 0.1.38 ile daha düşüktür:** fib(27),
  30.232 ila 31.088 ms ile 31.199 ila 31.603 ms'nin yanında. Testin sürecinde, Rusterpret'in hiçbir
  kodunu çalıştırmayan native fib(27) aynı çalıştırmalarda daha yüksektir, 0.662 ila 0.669 ms ile
  0.633 ila 0.649 ms'nin yanında; bu yüzden bu, 0.1.38'in bir kazancı değildir (envanterin M5
  maddesi). Hiçbir satır daha yüksek değildir.
- **On bir örnek programdan hiçbiri dışarıda kalmaz,** aynı adımlarla.
- **İkili dosya 0.1.37'ninkinden 83,864 bayt daha büyüktür;** her crate'in dışa aktardığı örneklerin
  analizi yeni koddur, başka bir neden öne sürülmez.

### 0.1.38'de bir projenin sayfası

- **`crates` aşaması, yeni programın üç çalıştırması,** paketleri sayfanın ayarlarını paylaşan bir
  proje: ilk başlatma bağımlılıkları 383 ila 611 ms'de hazırlar, sonraki başlatmalar 121 ila 124
  ms'de; sayfanın bir değişikliğinden sonraki istek medyanda 6.92 ila 6.95 ms, `Cargo.toml`
  değişikliğinden sonra 127.8 ila 128.7 ms sürer, 0.1.37 ise 132.1 ila 133.2 ms sürmüştü, 2026-12-24
  akşamı; değişmemiş bir istek 0.44 ila 0.54 ms sürer.
- **Paketleri başka taşma denetimlerine sahip bir proje** ölçülmedi: böyle bir proje 0.1.37'ye kadar
  501 ile reddediliyordu, dolayısıyla karşılaştırılacak bir şey yok; bedeli, yani derleyiciye
  kendine ait bir derleme klasöründe her crate'in dışa aktardığı örneklerin sorulması, açıktır
  (envanterin M12 maddesi).

### 0.1.38'in tam ölçümü, 2026-12-25'te eklendi

Sakin makinede 16:30'dan 18:06'ya kadar ölçüldü. `measure.py` betiğinin her aşaması, crates.io'dan
kurulduğu haliyle 0.1.37'ye karşı, programı etiketin programı olan `e5876431` release derlemesi
üzerinde, 3,036,104 baytlık bir ikili dosyayla çalıştı
(`research/2026-12-24-0.1.38/measurement-full/`). 0.9'un altında bir yük için 34 beklemenin tümü
ona ulaştı, en uzunu 135 s sonra. Başka süreçler, `long` aşamasına kadarki aşamaların ve `crates`
aşamasının bir çalıştırması sırasında 0.03 ila 0.46 işlemci kullandı. `interface` ve `playground`
aşamalarının üç çalıştırmasında `measure.py` 0.95 ila 1.02 işlemciyi başkalarınca kullanılmış
saydı; iki aşama 18:23'ten 18:27'ye kadar aynı sayımla, 0.96 ila 1.01, yeniden çalıştırıldı, süreç
listesi ise başka hiçbir iş göstermiyordu; dolayısıyla bu sayım ölçümün sayımıdır, başka bir
programın değil. Neden böyle saydığı incelenmedi (`repeated/`). Çekirdeğin bildirdiği girdi ve
çıktı baskısı, tüm çalıştırma boyunca her 30 s'de bir okundu: medyanda son 10 s'nin yüzde 0.1'i,
p95'te yüzde 43.5 ve en fazla yüzde 77.5 idi; bu, bir çalıştırmanın sayfa önbelleğinden attığı
kütüphaneyi okuduğu anlardaydı. Sırayla üç çalıştırmanın en düşük ve en yüksek medyanı ve p95
değeri, milisaniye; bu sayılar, yine sakin bir makinede alınan yukarıdakilerin yanında durur.

| Ölçüm | Örnek sayısı | 0.1.37 medyan | 0.1.37 p95 | 0.1.38 medyan | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.329 ila 7.532 | 7.885 ila 11.029 | 7.033 ila 7.534 | 8.212 ila 10.548 |
| yeni bir sürecin ilk isteği | 20 | 37.635 ila 37.808 | 50.510 ila 56.503 | 37.178 ila 44.109 | 51.383 ila 60.904 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.176 ila 0.187 | 0.232 ila 0.245 | 0.170 ila 0.198 | 0.220 ila 0.254 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.171 ila 6.256 | 7.843 ila 9.345 | 6.227 ila 6.358 | 9.396 ila 9.657 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.803 ila 7.954 | 9.885 ila 11.166 | 7.964 ila 7.976 | 11.416 ila 11.576 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.446 ila 10.585 | 11.508 ila 14.637 | 10.412 ila 10.612 | 11.478 ila 14.798 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.674 ila 35.928 | 45.602 ila 47.815 | 35.700 ila 35.996 | 46.077 ila 48.457 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.748 ila 25.040 | 33.849 ila 34.213 | 24.873 ila 25.100 | 32.985 ila 35.054 |
| fib(27) isteği, yorumlanmış | 30 | 30.852 ila 33.396 | 32.373 ila 38.930 | 31.188 ila 31.475 | 32.391 ila 33.357 |
| adım sınırının durdurduğu istek | 10 | 479.547 ila 510.676 | 488.802 ila 532.450 | 478.779 ila 479.909 | 486.494 ila 495.580 |
| bir kaydı saklayan form (`sync_all`) | 300 | 77.940 ila 78.142 | 78.890 ila 79.084 | 78.014 ila 78.185 | 78.903 ila 79.126 |
| zaten saklanmış bir kayıt için form | 300 | 0.433 ila 0.439 | 0.756 ila 0.781 | 0.408 ila 0.435 | 0.616 ila 0.754 |

- **On bir satırın medyanları 0.1.37'ninkilerle örtüşür.** 59 satırlık bir düzenlemeden sonraki
  istek 0.1.38 ile daha yüksektir, 7.964 ila 7.976 ms ile 7.803 ila 7.954 ms'nin yanında; sabahki
  ölçümde ikisi örtüşüyordu, 7.867 ila 7.975 ms ile 7.880 ila 7.996 ms'nin yanında, dolayısıyla
  ikisi birlikte programlar arasında bir fark göstermez. Sabah 0.1.38 ile daha düşük olan fib(27)
  burada örtüşür.
- **On bir örnek programdan ikisi dışarıda kalır,** ikisi de 0.1.38 ile daha yüksek:
  `abstractions.rs` 0.380 ila 0.384 ms ile 0.373 ila 0.379 ms'nin yanında, aynı adımlarla, ve
  `system.rs` 0.488 ila 0.524 ms ile 0.476 ila 0.485 ms'nin yanında, adımları çalıştırmadan
  çalıştırmaya değişir. Sabah hiçbiri dışarıda kalmamıştı (envanterin M5 maddesi).
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.38 ile 14.12 ila 14.63 s, 0.1.37 ile 14.37 ila
  14.56 s sürer; her biri için sırayla üçer başlatma.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.3 ila 35.5
  ms, sakin bir makinede dört sayfada dört istemciyle 35.7 ms ve her işlemci meşgulken 98.4 ila
  101.7 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 62.6 ila 63.6 MiB anonim
  bellek tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.38 ile 131.3 MiB, 0.1.37 ile 130.7
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.38 ile 100,000 ve
  0.1.37 ile 20,000 hazırlık: 20,000'den sonra analiz süreçleri 345.5 MiB anonim bellek tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme),
  0.1.37 ise 303.8 MiB, ve 100,000'den sonra 358.4 MiB; 0.1.37 ise 383.2 MiB tutmuştu,
  2026-12-24'te. Bir analiz sürecinin anonim belleği yaklaşık 19 MiB'lık basamaklarla
  hareket eder, okumaların çoğu 53, 73 ve 92 MiB civarında, tek tük okumalar iki basamak arasında: 20,000'den sonra 0.1.37'nin dördü 73.2, 72.8, 59.8 ve 72.4 MiB'da,
  0.1.38'in dördü 72.8, 83.2, 73.9 ve 92.1 MiB'da duruyordu, biri ilk okumadan itibaren 91.8 MiB'da;
  100,000'den sonra 0.1.38'inkiler 73.2, 92.5, 74.1 ve 92.5 MiB'da duruyordu. Her biri için birer
  çalıştırma, 0.1.38'in bir basamağa daha erken ulaşıp ulaşmadığını göstermez: 0.1.37 ile 2026-12-24'te
  100,000'den sonra dördünden üçü en yüksek basamakta duruyordu (envanterin M1 maddesi).
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 20.8 ila 20.9 ms sürer, 0.1.37 ise 22.0 ila 22.2 ms sürmüştü, 2026-12-24'te; bir oturumun
  iki süreci 200 kaydetmeden sonra 147.6 ila 163.1 MiB tutar. Yeniden çalıştırıldı: 20.8 ila 20.9 ms
  ve 148.0 ila 162.3 MiB.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 422 ila 450 ms'de hazırlar,
  sonraki başlatmalar 124 ila 125 ms'de, 0.1.37 ise 123 ila 124 ms'de; sayfanın bir değişikliğinden
  sonraki istek medyanda 6.87 ila 6.93 ms, `Cargo.toml` değişikliğinden sonra 131.0 ila 132.1 ms
  sürer, 0.1.37 ise 132.1 ila 133.2 ms sürmüştü.

## 0.1.37

2026-12-24'te, 0.0.3 altında anlatılan Linux makinesinde, 0.1.36 ile aynı toolchain'le ölçüldü. Bir
isteğin yolunda değişen: manifestin ya da bir cargo yapılandırmasının değişikliğinden sonraki bir
istek `cargo config get --show-origin` komutuna bir kez daha sorar ve anlık görüntüyü yazar; bir
sayfanın değişikliğinden sonraki bir istek bunu yapmaz. **Bu ölçüm sakin bir makinede çalışmadı ve
sürümün tam ölçümü değildir.** Sistemin dosyalarını her gün denetlemesi (`aide`) çalıştı ve diske
yük bindirdi (çekirdeğin bildirdiği girdi ve çıktı baskısı sonunda yüzde 58 ila 65'ti) ve 0.9'un
altında bir yük için 9 beklemenin hiçbiri ona ulaşmadı. `measure.py` betiğinin `benchmarks` ve
`crates` aşamaları, crates.io'dan kurulduğu haliyle 0.1.36'ya karşı, 05:54'ten 06:22'ye kadar,
programı etiketin programı olan `3760904c` release derlemesi üzerinde çalıştı
(`research/2026-12-24-0.1.37/measurement/`). İki program sırayla çalıştı, bu yüzden disk ikisine de
aynı şekilde yük bindirdi: **medyanlar karşılaştırılabilir, p95 ve en yüksek değerler
karşılaştırılamaz.** Eski programın ilk çalıştırması sırasında aynı makinede birkaç dakika boyunca
başka bir dalın testleri çalıştı; başka süreçler o çalıştırmada 0.16 işlemci kullandı. Aynı akşam
`aide` olmadan alınan tam ölçüm, bu bölümün son kısmıdır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,951,976 baytlık ikili dosya, `3760904c` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.36, 2,875,848 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 9 beklemenin hiçbiri ona ulaşmadı, bir çalıştırma başladığında yük 1.29 ila 1.87 idi; başka süreçler bir çalıştırma sırasında 0.05 ila 0.23 işlemci kullandı; hiçbir çalıştırma tekrarlanmadı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

### 0.1.37'de istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.36 medyan | 0.1.36 p95 | 0.1.37 medyan | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.554 ila 7.817 | 8.394 ila 10.052 | 7.212 ila 7.435 | 7.981 ila 11.035 |
| yeni bir sürecin ilk isteği | 20 | 36.120 ila 45.146 | 48.248 ila 60.048 | 36.451 ila 44.995 | 49.482 ila 60.851 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.168 ila 0.199 | 0.199 ila 0.243 | 0.149 ila 0.164 | 0.183 ila 0.228 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.181 ila 6.259 | 8.504 ila 9.287 | 6.177 ila 6.280 | 8.741 ila 9.406 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.812 ila 7.928 | 8.576 ila 10.919 | 7.821 ila 8.056 | 8.799 ila 9.943 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.492 ila 10.553 | 14.803 ila 16.040 | 10.336 ila 10.534 | 13.489 ila 15.456 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.599 ila 36.169 | 44.948 ila 55.345 | 35.384 ila 36.098 | 47.123 ila 49.515 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.602 ila 24.823 | 33.863 ila 35.314 | 24.665 ila 24.767 | 32.685 ila 35.317 |
| fib(27) isteği, yorumlanmış | 30 | 31.471 ila 31.710 | 32.802 ila 34.769 | 30.843 ila 31.467 | 32.255 ila 32.595 |
| adım sınırının durdurduğu istek | 10 | 481.791 ila 488.226 | 491.775 ila 496.542 | 471.717 ila 484.402 | 485.967 ila 491.291 |
| bir kaydı saklayan form (`sync_all`) | 300 | 122.540 ila 177.658 | 144.855 ila 268.522 | 122.607 ila 166.506 | 135.039 ila 211.573 |
| zaten saklanmış bir kayıt için form | 300 | 0.409 ila 0.427 | 0.689 ila 0.718 | 0.409 ila 0.440 | 0.681 ila 0.803 |

- **Dokuz satırın medyanları 0.1.36'nınkilerle örtüşür, üçü 0.1.37 ile daha düşüktür:** süreç
  başlangıcı, 7.212 ila 7.435 ms ile 7.554 ila 7.817 ms'nin yanında; yeniden kullanılan bir sürümde
  istek, 0.149 ila 0.164 ms ile 0.168 ila 0.199 ms'nin yanında; ve fib(27), 30.843 ila 31.467 ms ile
  31.471 ila 31.710 ms'nin yanında. Hiçbir satır daha yüksek değildir. Yalnızca yorumlayan istekler
  derlemeden derlemeye yüzde birkaç kayar (envanterin M5 maddesi); bu yüzden bu, 0.1.37'nin bir
  kazancı değildir.
- **Disk iki programda da aynı şekilde görünür:** bir kaydı saklayan form medyanda 122.540 ila
  177.658 ms ve 122.607 ila 166.506 ms sürer; sakin makinede 77 ila 78 ms sürmüştü.
- **On bir örnek programdan ikisi dışarıda kalır,** aynı adımlarla: `abstractions.rs` 0.1.37 ile
  daha yüksektir, 0.381 ila 0.409 ms ile 0.375 ila 0.379 ms'nin yanında, `math.rs` ise daha
  düşüktür, 3.103 ila 3.183 ms ile 3.192 ila 3.224 ms'nin yanında. Testin sürecinde, Rusterpret'in
  hiçbir kodunu çalıştırmayan native fib(27) de daha yüksektir, 0.547 ila 0.552 ms ile 0.521 ila
  0.545 ms'nin yanında.
- **İkili dosya 0.1.36'nınkinden 76,128 bayt daha büyüktür;** hiçbir neden öne sürülmez.

### 0.1.37'de bir projenin sayfası

- **`crates` aşaması, yeni programın üç çalıştırması:** `Cargo.toml` dosyasının bir değişikliğinden
  sonraki istek medyanda 134.74 ila 135.34 ms sürer; 0.1.36 sakin makinede 120.4 ila 121.7 ms
  sürmüştü; bu, anlık görüntünün bedelidir, cargo'nun bir çağrısı daha. Sonraki başlatmalar
  bağımlılıkları 129 ila 200 ms'de hazırlar (iki çalıştırmada 129 ms, birinde 200 ms), sayfanın bir
  değişikliğinden sonraki istek 6.85 ila 7.04 ms, değişmemiş bir istek 0.42 ila 0.50 ms sürer.
- **Yolda, herhangi bir sürümden önce,** ölçüm, anlık görüntünün ilk yapımının `Cargo.toml`
  dosyasının her değişikliğinde analiz sürecini yeniden başlattığını buldu, 120 ms yerine 170 ms;
  neden ve düzeltme, değişiklik günlüğünde 0.1.37 altında ve
  `research/2026-12-24-snapshot/pwd-and-the-analysis.md` içindedir.

### 0.1.37'nin tam ölçümü, 2026-12-24'te eklendi

Akşam penceresinde, 20:55'ten 22:43'e kadar, sistemin her gün denetlenmesi diske sabahtan akşama
kadar yük bindirdikten sonra ölçüldü. `measure.py` betiğinin her aşaması, crates.io'dan kurulduğu
haliyle 0.1.36'ya karşı, programı etiketin programı olan `3760904c` release derlemesi üzerinde,
2,951,976 baytlık bir ikili dosyayla çalıştı (`research/2026-12-24-0.1.37/measurement-full/`).
0.9'un altında bir yük için 35 beklemenin 32'si ona ulaştı; ulaşmayan üçü `endurance` aşamasının
ikinci ve üçüncü çalıştırmasından önce (yük 1.26 ve 3.46) ve `interface` aşamasının ilk
çalıştırmasından önceydi (yük 2.15), ve başka süreçler bir çalıştırma sırasında 0.02 ila 0.40
işlemci kullandı. Çekirdeğin bildirdiği girdi ve çıktı baskısı, tüm çalıştırma boyunca her 30 s'de
bir okundu: medyanda son 10 s'nin yüzde 2.8'i, p95'te yüzde 65 ve en fazla yüzde 81.6 idi; en yüksek
değerinde, `endurance` aşamasının ilk çalıştırmasından sonra, ikincisi beklerken beş dakika kaldı.
İlk geçiş 21:14'te `written` aşamasında sona erdi: az önce KILL ile sonlandırılmış bir 0.1.37
sunucusunun analiz süreci, tohumunu kaldırılmakta olan önbellek klasörüne yazdı. Bu geçişin
benchmark'ının üç çalıştırması korundu ve diğer aşamalar yeniden çalıştırıldı; neden, 0.1.38 için
bir bulgudur (değişiklik günlüğüne bakın). Sırayla üç çalıştırmanın en düşük ve en yüksek medyanı ve
p95 değeri, milisaniye; bu sayılar, diskin yükü altında alınan yukarıdakilerin yerini alır.

| Ölçüm | Örnek sayısı | 0.1.36 medyan | 0.1.36 p95 | 0.1.37 medyan | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.928 ila 7.174 | 8.019 ila 10.885 | 7.410 ila 7.529 | 10.661 ila 11.400 |
| yeni bir sürecin ilk isteği | 20 | 36.594 ila 38.299 | 47.690 ila 56.919 | 37.163 ila 48.687 | 54.498 ila 60.175 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.149 ila 0.192 | 0.188 ila 0.244 | 0.148 ila 0.179 | 0.193 ila 0.249 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.118 ila 6.216 | 6.807 ila 9.192 | 6.174 ila 6.353 | 6.711 ila 10.064 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.803 ila 7.942 | 8.471 ila 9.156 | 7.713 ila 7.969 | 8.237 ila 22.775 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.449 ila 10.528 | 11.339 ila 14.120 | 10.244 ila 10.587 | 14.156 ila 26.989 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.471 ila 35.738 | 45.541 ila 48.441 | 35.253 ila 35.651 | 46.940 ila 48.627 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.593 ila 24.770 | 33.307 ila 33.936 | 24.492 ila 24.638 | 33.110 ila 34.033 |
| fib(27) isteği, yorumlanmış | 30 | 36.626 ila 37.695 | 37.548 ila 38.658 | 31.155 ila 31.647 | 32.896 ila 40.685 |
| adım sınırının durdurduğu istek | 10 | 568.137 ila 580.722 | 574.692 ila 590.688 | 476.503 ila 484.981 | 486.623 ila 504.963 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.886 ila 78.123 | 78.884 ila 80.250 | 67.864 ila 78.121 | 78.920 ila 79.050 |
| zaten saklanmış bir kayıt için form | 300 | 0.413 ila 0.436 | 0.747 ila 0.765 | 0.406 ila 0.438 | 0.678 ila 0.768 |

- **Dokuz satırın medyanları 0.1.36'nınkilerle örtüşür.** Süreç başlangıcı 0.1.37 ile daha
  yüksektir, 7.410 ila 7.529 ms ile 6.928 ila 7.174 ms'nin yanında; sabahki ölçümde daha düşüktü,
  7.212 ila 7.435 ms ile 7.554 ila 7.817 ms'nin yanında, dolayısıyla ikisi birlikte programlar
  arasında bir fark göstermez.
- **fib(27) ve adım sınırının durdurduğu istek 0.1.37 ile daha düşüktür,** 31.155 ila 31.647 ms ile
  36.626 ila 37.695 ms'nin yanında ve 476.503 ila 484.981 ms ile 568.137 ila 580.722 ms'nin yanında.
  Bu, 0.1.37'nin bir kazancı değildir: kurulu aynı 0.1.36 sabah 31.471 ila 31.710 ms ve 481.791 ila
  488.226 ms sürmüştü, etiketin derlemesi ise 31.609 ila 32.701 ms ve 477.603 ila 489.563 ms,
  2026-12-23'te. Bu akşam kurulu 0.1.36'nın üç çalıştırmasının tümü yalnızca yorumlayan isteklerde
  daha yavaştı; bir neden ileri sürülmüyor.
- **On bir örnek programdan ikisi dışarıda kalır,** ikisi de 0.1.37 ile daha düşük ve aynı
  adımlarla: `doubled.rs` 0.148 ila 0.149 ms ile 0.160 ila 0.195 ms'nin yanında, `numbers.rs` 0.442
  ila 0.449 ms ile 0.452 ila 0.490 ms'nin yanında (envanterin M5 maddesi).
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.37 ile 14.59 ila 15.02 s, 0.1.36 ile 14.31 ila
  15.22 s sürer; her biri için sırayla üçer başlatma.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.0 ila 35.5
  ms, sakin bir makinede dört sayfada dört istemciyle 35.6 ila 35.7 ms ve her işlemci meşgulken 97.8
  ila 99.9 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 62.6 ila 81.8 MiB anonim
  bellek tutar; üç çalıştırmadan birinde bu, diğerlerinden yaklaşık 20 MiB fazladır (envanterin M1
  maddesi).
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.37 ile 127.8 MiB, 0.1.36 ile 131.7
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.37 ile 100,000 ve
  0.1.36 ile 20,000 hazırlık: 20,000'den sonra analiz süreçleri 304.6 MiB anonim bellek tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme),
  0.1.36 ise 315.5 MiB, ve 100,000'den sonra 383.2 MiB; 0.1.36 ise 339.5 MiB tutmuştu,
  2026-12-23'te. Bu çalıştırmada 0.1.37'nin dört analiz sürecinden üçü sonunda dördüncüsünden
  yaklaşık 20 MiB fazla tutuyordu; bu, envanterin M1 maddesindeki basamaktır.
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 22.0 ila 22.2 ms sürer, 0.1.36 ise 20.9 ila 21.1 ms sürmüştü, 2026-12-23'te; bir oturumun
  iki süreci 200 kaydetmeden sonra 148.1 ila 163.5 MiB tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 386 ila 430 ms'de hazırlar,
  sonraki başlatmalar 123 ila 124 ms'de, 0.1.36 ise 111 ila 117 ms'de; sayfanın bir değişikliğinden
  sonraki istek medyanda 6.73 ila 6.97 ms, `Cargo.toml` değişikliğinden sonra 132.1 ila 133.2 ms
  sürer, 0.1.36 ise 120.4 ila 121.7 ms sürmüştü: sabahki gibi, anlık görüntünün bedeli.

## 0.1.36

2026-12-23'te, 0.0.3 altında anlatılan Linux makinesinde, 0.1.35 ile aynı toolchain'le ölçüldü. Bir
isteğin yolunda değişen: hiçbir şeyin değişmesi amaçlanmıyor; cargo çağrıları daha fazla geçersiz
kılma ve denetlenen bayrakları taşır, gizlenen adların kuralı bir tablo okur ve standart
kütüphanenin taşma denetimleri sayfayı izler. **Bu ölçüm sakin bir makinede çalışmadı ve sürümün tam
ölçümü değildir.** Sistemin dosyalarını her gün denetlemesi (`aide`) 03:34'ten beri çalıştı ve diske
yük bindirdi: çekirdeğin bildirdiği girdi ve çıktı baskısı (`/proc/pressure/io`) yüzde 33 ila 50,
sonunda yüzde 90'dı ve 0.9'un altında bir yük için 16 beklemenin hiçbiri ona ulaşmadı. `measure.py`
betiğinin `benchmarks`, `starts` ve `crates` aşamaları, crates.io'dan kurulduğu haliyle 0.1.35'e
karşı, 12:36'dan 13:15'e kadar, programı etiketin programı olan `bbd8773e` derlemesi üzerinde
çalıştı (`research/2026-12-23-0.1.36/measurement/`). İki program sırayla çalıştı, bu yüzden disk
ikisine de aynı şekilde yük bindirdi: **medyanlar karşılaştırılabilir, p95 ve en yüksek değerler
karşılaştırılamaz.** Aynı akşam `aide` olmadan alınan tam ölçüm, bu bölümün son kısmıdır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,875,832 baytlık ikili dosya, `bbd8773e` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.35, 2,796,608 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 16 beklemenin hiçbiri ona ulaşmadı, bir çalıştırma başladığında yük 1.55 ila 6.95 idi; başka süreçler benchmark'ın bir çalıştırması sırasında 0.13 ila 0.90 işlemci, `crates` aşamasının bir çalıştırması sırasında 0.70 ila 2.27 işlemci kullandı; hiçbir çalıştırma tekrarlanmadı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

### 0.1.36'da istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.35 medyan | 0.1.35 p95 | 0.1.36 medyan | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.202 ila 7.444 | 7.980 ila 8.381 | 7.043 ila 7.573 | 8.112 ila 10.036 |
| yeni bir sürecin ilk isteği | 20 | 37.002 ila 39.542 | 48.318 ila 52.061 | 35.817 ila 38.213 | 51.747 ila 61.092 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.147 ila 0.209 | 0.180 ila 0.253 | 0.148 ila 0.165 | 0.187 ila 0.226 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.282 ila 6.339 | 8.214 ila 9.060 | 6.003 ila 6.363 | 8.175 ila 10.012 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.941 ila 7.974 | 8.961 ila 11.712 | 7.938 ila 8.062 | 9.030 ila 34.231 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.484 ila 10.710 | 13.714 ila 14.785 | 9.962 ila 10.636 | 11.056 ila 44.530 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.897 ila 37.926 | 48.367 ila 116.833 | 35.075 ila 36.395 | 46.690 ila 51.749 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.704 ila 25.029 | 32.938 ila 34.573 | 24.229 ila 24.825 | 32.785 ila 34.680 |
| fib(27) isteği, yorumlanmış | 30 | 31.690 ila 32.252 | 32.831 ila 34.761 | 31.920 ila 32.178 | 33.454 ila 34.775 |
| adım sınırının durdurduğu istek | 10 | 485.179 ila 491.650 | 499.208 ila 503.501 | 490.350 ila 496.424 | 499.143 ila 505.397 |
| bir kaydı saklayan form (`sync_all`) | 300 | 144.611 ila 189.219 | 167.538 ila 884.718 | 144.717 ila 189.014 | 166.969 ila 244.713 |
| zaten saklanmış bir kayıt için form | 300 | 0.426 ila 0.434 | 0.497 ila 0.565 | 0.425 ila 0.441 | 0.599 ila 0.748 |

- **Her satırın medyanları 0.1.35'inkilerle örtüşür.** 0.1.36 ile hiçbir satır daha yüksek
  değildir.
- **Disk iki programda da aynı şekilde görünür:** bir kaydı saklayan form medyanda 144.611 ila
  189.219 ms ve 144.717 ila 189.014 ms sürer; 0.1.34 ve 0.1.33 sakin makinede 78 ms sürmüştü; birkaç
  satırın p95 değeri de medyanlarının birkaç katına yayıldı.
- **On bir örnek program** iki programla da aynı adımları atar. Sekizinin medyanları örtüşür, üçü
  0.1.36 ile daha düşüktür: `integers.rs` 8.508 ila 8.560 ms ile 8.611 ila 8.937 ms'nin yanında,
  `collections.rs` 1.024 ila 1.029 ms ile 1.033 ila 1.075 ms'nin yanında ve `details.rs` 0.809 ila
  0.810 ms ile 0.824 ila 0.864 ms'nin yanında. Yalnızca yorumlayan istekler derlemeden derlemeye
  yüzde birkaç kayar (envanterin M5 maddesi); bu yüzden bu, 0.1.36'nın bir kazancı değildir.
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.35 ile 15.12 ila 17.80 s, 0.1.36 ile 15.12 ila
  17.83 s sürdü; her biri için sırayla üçer başlatma, önbellek klasöründe 104,914,179 bayt.

### 0.1.36'da bir projenin sayfası

- **`crates` aşaması, üç çalıştırmadan biri:** sayfanın bir değişikliğinden sonraki istek medyanda
  7.15 ms, `Cargo.toml` dosyasının bir değişikliğinden sonra 120.20 ms sürer; sonraki başlatmalar
  bağımlılıkları 115 ms'de hazırlar, değişmemiş bir istek 0.48 ms sürer. Başka süreçler o çalıştırma
  sırasında 0.83 işlemci kullandı. Diğer iki çalıştırma, başkalarının kullandığı 0.70 ve 2.27
  işlemciyle ve medyanda 336 ms ve 1.5 s süren sonraki başlatmalarla daha fazla bozuldu ve burada
  aktarılmaz; üçü de ölçümün klasöründedir.

### 0.1.36'nın tam ölçümü, 2026-12-23'te eklendi

Akşam penceresinde, 20:15'ten 21:56'ya kadar, sakin makinede ölçüldü: sistemin her gün denetlenmesi
16:54'te sona ermişti, 0.9'un altında bir yük için 34 beklemenin tümü ona ulaştı, en uzunu 195 s
sonra, ve başka süreçler bir çalıştırma sırasında 0.02 ila 0.06 işlemci kullandı. `measure.py`
betiğinin her aşaması, crates.io'dan kurulduğu haliyle 0.1.35'e karşı, `5621704` etiketinin release
derlemesi üzerinde, 2,875,832 baytlık bir ikili dosyayla çalıştı
(`research/2026-12-23-0.1.36/measurement-full/`). Sırayla üç çalıştırmanın en düşük ve en yüksek
medyanı ve p95 değeri, milisaniye; bu sayılar, diskin yükü altında alınan yukarıdakilerin yerini
alır.

| Ölçüm | Örnek sayısı | 0.1.35 medyan | 0.1.35 p95 | 0.1.36 medyan | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.044 ila 7.331 | 8.138 ila 10.242 | 7.227 ila 7.709 | 7.833 ila 10.245 |
| yeni bir sürecin ilk isteği | 20 | 37.063 ila 39.879 | 52.815 ila 61.550 | 37.534 ila 44.512 | 56.206 ila 60.976 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.170 ila 0.207 | 0.219 ila 0.274 | 0.165 ila 0.188 | 0.213 ila 0.244 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.289 ila 6.325 | 8.481 ila 9.364 | 6.114 ila 6.263 | 7.144 ila 9.476 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.975 ila 8.097 | 10.086 ila 11.552 | 7.920 ila 7.980 | 11.005 ila 11.623 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.448 ila 10.558 | 14.825 ila 15.614 | 10.408 ila 10.542 | 11.649 ila 15.565 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.400 ila 36.327 | 45.798 ila 51.973 | 35.667 ila 35.874 | 47.533 ila 48.794 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.829 ila 24.898 | 33.083 ila 33.597 | 24.790 ila 25.018 | 35.377 ila 37.553 |
| fib(27) isteği, yorumlanmış | 30 | 31.476 ila 31.882 | 32.949 ila 40.521 | 31.609 ila 32.701 | 34.136 ila 39.423 |
| adım sınırının durdurduğu istek | 10 | 487.992 ila 492.727 | 492.865 ila 509.213 | 477.603 ila 489.563 | 494.104 ila 510.528 |
| bir kaydı saklayan form (`sync_all`) | 300 | 68.292 ila 78.022 | 78.928 ila 107.185 | 77.415 ila 78.188 | 78.960 ila 111.942 |
| zaten saklanmış bir kayıt için form | 300 | 0.428 ila 0.440 | 0.766 ila 0.799 | 0.418 ila 0.441 | 0.760 ila 0.765 |

- **Her satırın medyanları, biri dışında, 0.1.35'inkilerle örtüşür;** o satır 0.1.36 ile daha
  düşüktür: 7 satırlık bir düzenlemeden sonraki istek, 6.114 ila 6.263 ms ile 6.289 ila 6.325 ms'nin
  yanında. Bir kaydı saklayan form yeniden 77.415 ila 78.188 ms'dedir.
- **On bir örnek programdan ikisi dışarıda kalır,** aynı adımlarla: `collections.rs` 0.1.36 ile daha
  yüksektir, 1.062 ila 1.080 ms ile 1.034 ila 1.040 ms'nin yanında, `waiting.rs` ise daha düşüktür,
  0.226 ila 0.236 ms ile 0.240 ila 0.275 ms'nin yanında. Yalnızca yorumlayan istekler derlemeden
  derlemeye yüzde birkaç kayar (envanterin M5 maddesi).
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.36 ile 14.87 ila 14.91 s, 0.1.35 ile 14.87 ila
  15.00 s sürer; her biri için sırayla üçer başlatma.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.2 ila 35.4
  ms, sakin bir makinede dört sayfada dört istemciyle 35.7 ms ve her işlemci meşgulken 97.6 ila
  100.9 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 62.3 ila 63.5 MiB anonim
  bellek tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.36 ile 133.9 MiB, 0.1.35 ile 134.2
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.36 ile 100,000 ve
  0.1.35 ile 20,000 hazırlık: 20,000'den sonra analiz süreçleri 317.7 MiB anonim bellek tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme),
  0.1.35 ise 319.3 MiB, ve 100,000'den sonra 339.5 MiB.
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 20.9 ila 21.1 ms sürer; bir oturumun iki süreci 200 kaydetmeden sonra 147.4 ila 147.9
  MiB tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 406 ila 422 ms'de hazırlar,
  sonraki başlatmalar 111 ila 117 ms'de; sayfanın bir değişikliğinden sonraki istek medyanda 6.84
  ila 6.91 ms, `Cargo.toml` değişikliğinden sonra 120.4 ila 121.7 ms sürer.

## 0.1.35

2026-12-23'te, 0.0.3 altında anlatılan Linux makinesinde, 0.1.34 ile aynı toolchain'le ölçüldü.
Değişen: `cache` komutu, her sunucu ve analiz sürecinin tuttuğu bir `in-use` kilidi, adresten sonra
diğer sürümlerin kütüphaneleriyle ilgili bir satır ve kütüphane yokken ikinci bir analiz. **Bu,
sürümün tam ölçümü değildir.** Sistemin dosyalarını her gün denetlemesi (`aide`) 03:33'ten itibaren
saatlerce diske yük bindirerek çalıştı, bu yüzden `measure.py` aşamaları etiketin kodu üzerinde
çalıştırılmadı. Koordinatörün kararıyla burada yer alanlar:

- `aide` çalışmadan önce, 02:57'den 03:23'e kadar, `6dbfb71` derlemesi üzerinde, crates.io'dan
  kurulduğu haliyle 0.1.34'e karşı `measure.py` betiğinin `benchmarks` ve `crates` aşaması; bir
  isteğin yolu o zamandan beri değişmedi, başlatma değişti
  (`research/2026-12-23-0.1.35/measurement-6dbfb71/`);
- `aide` çalışırken etiketin kodu üzerinde 0.1.34 ile sırayla, her biri için 60 başlatmayla ölçülen
  başlatma (`research/2026-12-23-0.1.35/start/`).

Aynı günün akşamı alınan tam ölçüm, bu bölümün son kısmıdır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili; etiketin kodu üzerinde 2,795,872 baytlık ikili dosya |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.34, 2,718,136 bayt |
| Yük | `benchmarks` aşamasında 0.9'un altında bir yük için 17 beklemenin tümü ona ulaştı, başka süreçler bir çalıştırma sırasında 0.10 ila 0.12 işlemci kullandı; sıralı başlatmalar `aide` çalışırken 2.3 ila 2.4 yükte çalıştı, iki program için de aynı |

### 0.1.35'te istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, `6dbfb71` üzerinde; üç
çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri, milisaniye. Başlatma satırı burada
dışarıda bırakıldı, aşağıya bakın.

| Ölçüm | Örnek sayısı | 0.1.34 medyan | 0.1.34 p95 | 0.1.35 medyan | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| yeni bir sürecin ilk isteği | 20 | 35.317 ila 36.434 | 37.439 ila 53.234 | 35.808 ila 36.207 | 43.733 ila 50.666 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.167 ila 0.169 | 0.204 ila 0.241 | 0.148 ila 0.188 | 0.167 ila 0.224 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.183 ila 6.185 | 8.484 ila 9.045 | 6.153 ila 6.192 | 6.838 ila 8.687 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.787 ila 7.900 | 10.408 ila 10.742 | 7.806 ila 7.922 | 8.264 ila 10.991 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.413 ila 10.612 | 11.019 ila 14.625 | 10.596 ila 10.651 | 11.016 ila 14.749 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.316 ila 35.776 | 44.566 ila 49.141 | 35.805 ila 37.762 | 49.237 ila 50.450 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.507 ila 24.934 | 33.022 ila 34.286 | 24.543 ila 24.754 | 32.877 ila 34.390 |
| fib(27) isteği, yorumlanmış | 30 | 31.895 ila 32.140 | 33.120 ila 33.788 | 31.094 ila 31.774 | 32.634 ila 42.595 |
| adım sınırının durdurduğu istek | 10 | 469.032 ila 486.033 | 495.650 ila 502.575 | 477.896 ila 485.999 | 486.603 ila 497.005 |
| bir kaydı saklayan form (`sync_all`) | 300 | 77.869 ila 78.055 | 78.989 ila 79.093 | 77.629 ila 78.074 | 78.998 ila 79.034 |
| zaten saklanmış bir kayıt için form | 300 | 0.436 ila 0.456 | 0.759 ila 0.778 | 0.407 ila 0.432 | 0.587 ila 0.766 |

- **Medyanlar, üçü dışında her satırda 0.1.34 ile örtüşür.** 0.1.35 ile daha yüksek olan, 196
  satırlık programın düzenlenmesinden sonraki istektir: 35.805 ila 37.762 ms'ye karşı 35.316 ila
  35.776 ms, en düşük medyan 0.03 ms ile 0.1.34'ün en yükseğinin üzerinde; p95 değeri de 49.237 ila
  50.450'ye karşı 44.566 ila 49.141 ms. Daha düşük olanlar yorumlanmış fib(27) isteği, 31.094 ila
  31.774'e karşı 31.895 ila 32.140 ms, ve zaten saklanmış bir kayıt için form, 0.407 ila 0.432'ye
  karşı 0.436 ila 0.456 ms. Bu yollarda hiçbir şey değişmedi; satırlar burada daha fazla
  daraltılmadı.
- **On bir örnek program** aynı adımları atar ve her medyan örtüşür.
- **`crates` aşaması:** sayfanın bir değişikliğinden sonraki istek medyanda 6.86 ila 6.97 ms,
  `Cargo.toml` dosyasının bir değişikliğinden sonra 115.5 ila 116.9 ms, değişmemiş bir istek 0.43
  ila 0.51 ms sürer.

### 0.1.35'te başlatma

Sürecin başlatılmasından adresin yazdırılmasına kadar geçen süre, aynı sayfada her programın sırayla
60 başlatması, milisaniye, etiketin kodu üzerinde:

| Önbellek klasörü | 0.1.34 medyan / p95 / en düşük | 0.1.35 medyan / p95 / en düşük |
| --- | --- | --- |
| kullanılmış: bu sürüm ve birçok projenin bağımlılıklarıyla 0.1.34 | 7.59 / 8.30 / 6.23 | 7.61 / 8.39 / 6.48 |
| başka bir sürümün bir klasörü | 7.63 / 8.27 / 6.41 | 7.61 / 8.17 / 6.76 |
| her sürüm tek başına | 7.49 / 8.22 / 6.87 | 7.51 / 8.25 / 6.87 |

- **Başlatma, 0.1.34'teki kadar hızlıdır.** Diğer sürümlerle ilgili satır adresten önce gelirken
  öyle değildi: kullanılmış önbellek klasöründe 8.68 / 9.20 / 7.77 ms ve tek başına 8.04 / 8.59 /
  7.23 ms; diğer sürümlerin klasörlerinin tamamı toplanırken de `benchmarks` aşamasında 1,002 ila
  1,005 ms. Port her durumda aynı erkenlikte açıktır, medyanda 7.54 ila 7.64 ms.

### 0.1.35'in tam ölçümü, 2026-12-23'te eklendi

2026-12-23 akşam penceresinde, 21:57'den 23:52'ye kadar, sakin makinede, 0.1.36'nın ölçümünden sonra
ölçüldü: 0.9'un altında bir yük için 36 beklemenin tümü ona ulaştı, en uzunu 110 s sonra, ve başka
süreçler bir çalıştırma sırasında 0.02 ila 0.45 işlemci kullandı; bu yüzden `endurance` aşamasının
bir çalıştırması tekrarlandı. `measure.py` betiğinin her aşaması, crates.io'dan kurulduğu haliyle
0.1.34'e karşı, etiketin kodunun release derlemesi üzerinde, 2,795,872 baytlık bir ikili dosyayla
çalıştı (`research/2026-12-23-0.1.35/measurement-full/`). İlk geçiş, 0.1.34'ün analiz süreci
kaldırılmakta olan önbellek klasörüne bir klasör koyduğunda `older_written` aşamasında sona erdi;
0.1.35 artık bunu yapmaz. Bu geçişte benchmark'ın ve `written` aşamasının üç çalıştırması tutuldu,
diğer aşamalar yeniden çalıştırıldı. Sırayla üç çalıştırmanın en düşük ve en yüksek medyanı ve p95
değeri, milisaniye.

| Ölçüm | Örnek sayısı | 0.1.34 medyan | 0.1.34 p95 | 0.1.35 medyan | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.057 ila 7.277 | 8.249 ila 10.807 | 7.061 ila 7.172 | 8.096 ila 10.197 |
| yeni bir sürecin ilk isteği | 20 | 35.558 ila 36.049 | 47.246 ila 48.381 | 35.965 ila 43.713 | 49.696 ila 58.220 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.150 ila 0.198 | 0.196 ila 0.233 | 0.168 ila 0.200 | 0.224 ila 0.246 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.205 ila 6.266 | 8.824 ila 9.521 | 6.145 ila 6.283 | 6.682 ila 8.773 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.791 ila 7.998 | 9.936 ila 11.646 | 7.785 ila 7.955 | 8.665 ila 10.726 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.299 ila 10.606 | 11.571 ila 15.582 | 10.260 ila 10.438 | 10.986 ila 12.047 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.338 ila 35.862 | 43.377 ila 48.786 | 35.520 ila 35.708 | 45.043 ila 48.296 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.635 ila 24.770 | 33.181 ila 33.791 | 24.739 ila 24.909 | 33.610 ila 33.969 |
| fib(27) isteği, yorumlanmış | 30 | 31.370 ila 32.299 | 32.837 ila 39.577 | 30.454 ila 31.091 | 31.465 ila 32.505 |
| adım sınırının durdurduğu istek | 10 | 485.772 ila 490.188 | 491.559 ila 503.514 | 466.326 ila 474.515 | 478.916 ila 482.372 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.625 ila 78.070 | 78.890 ila 78.958 | 67.818 ila 78.058 | 78.942 ila 79.025 |
| zaten saklanmış bir kayıt için form | 300 | 0.408 ila 0.440 | 0.557 ila 0.765 | 0.399 ila 0.436 | 0.713 ila 0.771 |

- **Her satırın medyanları, ikisi dışında, 0.1.34'ünkilerle örtüşür;** ikisi de 0.1.35 ile daha
  düşüktür: fib(27) 30.454 ila 31.091 ms ile 31.370 ila 32.299 ms'nin yanında, adım sınırının
  durdurduğu istek 466.326 ila 474.515 ms ile 485.772 ila 490.188 ms'nin yanında. Etiketten önceki
  ölçümde daha yüksek olan 196 satırlık bir düzenlemeden sonraki istek örtüşür: 35.520 ila 35.708 ms
  ile 35.338 ila 35.862 ms'nin yanında.
- **On bir örnek programdan ikisi dışarıda kalır,** ikisi de 0.1.35 ile daha düşüktür ve aynı
  adımlarla: `numbers.rs` 0.441 ila 0.449 ms ile 0.451 ila 0.459 ms'nin yanında, `collections.rs`
  0.998 ila 1.006 ms ile 1.030 ila 1.064 ms'nin yanında (envanterin M5 maddesi).
- **Boş bir önbellek klasörüyle ilk başlatma** 0.1.35 ile 14.58 ila 14.95 s, 0.1.34 ile 14.50 ila
  14.74 s sürer; her biri için sırayla üçer başlatma.
- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.3 ila 35.6
  ms, sakin bir makinede dört sayfada dört istemciyle 35.6 ila 35.7 ms ve her işlemci meşgulken 98.0
  ila 101.3 ms sürer.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.35 ile 136.0 MiB, 0.1.34 ile 134.3
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.35 ile 100,000 ve
  0.1.34 ile 20,000 hazırlık: 20,000'den sonra analiz süreçleri 327.5 MiB anonim bellek tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme),
  0.1.34 ise 317.1 MiB, ve 100,000'den sonra 361.8 MiB. Bu çalıştırmada 0.1.35'in dört analiz
  sürecinden ikisi diğerlerinden yaklaşık 20 MiB fazla tuttu; 0.1.36'nın çalıştırmasında ise biri,
  88,000 hazırlıktan sonra (envanterin M1'i).
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 20.8 ila 21.0 ms sürer.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 411 ila 451 ms'de hazırlar,
  sonraki başlatmalar 109 ila 110 ms'de; sayfanın bir değişikliğinden sonraki istek medyanda 6.80
  ila 6.96 ms, `Cargo.toml` değişikliğinden sonra 116.2 ila 117.0 ms sürer.

## 0.1.34

2026-12-22'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.33 ile aynı toolchain'le ölçüldü.
Değişen: arayüzün arkasında bir sayfanın oturumu `/<placeholder>` yolunu `<placeholder>` yoluna
eşler ve UTF-8 olmayan bir argüman başlangıçta reddedilir; ikisi de arayüz olmadan bir isteğin
yolunda çalışmaz. `measure.py` betiğinin `benchmarks` ve `crates` aşamaları, crates.io'dan kurulduğu
haliyle 0.1.33'e karşı, 23:02'den 23:19'a kadar, programı adayın programı olan `5571a8c` derlemesi
üzerinde çalıştı. İki program dışarıda kaldı; ardından üç program ve sonra altı program, hepsi aynı
şekilde derlenmiş olarak, sırayla karşılaştırıldı (`research/2026-12-22-0.1.34/three-arms/`).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,717,992 baytlık ikili dosya, `5571a8c` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.33, 2,713,144 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 9 beklemenin tümü ona ulaştı, en uzunu 75 s sonra; başka süreçler benchmark'ın bir çalıştırması sırasında 0.10 ila 0.12 işlemci, `crates` aşamasının bir çalıştırması sırasında 0.01 ila 0.03 işlemci kullandı ve hiçbir çalıştırma tekrarlanmadı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

### 0.1.34'te istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.33 medyan | 0.1.33 p95 | 0.1.34 medyan | 0.1.34 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.964 ila 7.032 | 8.269 ila 10.328 | 6.989 ila 7.089 | 8.249 ila 10.111 |
| yeni bir sürecin ilk isteği | 20 | 34.948 ila 36.442 | 51.165 ila 52.440 | 35.162 ila 36.531 | 48.529 ila 52.470 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.167 ila 0.184 | 0.219 ila 0.227 | 0.147 ila 0.167 | 0.189 ila 0.225 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.205 ila 6.310 | 7.075 ila 7.913 | 6.196 ila 6.218 | 6.802 ila 9.026 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.885 ila 8.011 | 8.862 ila 10.640 | 7.870 ila 8.004 | 10.676 ila 11.305 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.411 ila 10.445 | 11.435 ila 15.476 | 10.329 ila 10.463 | 11.123 ila 15.016 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.219 ila 35.470 | 44.595 ila 46.087 | 35.244 ila 35.757 | 40.631 ila 48.344 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.460 ila 24.876 | 33.341 ila 35.091 | 24.607 ila 24.947 | 28.556 ila 34.323 |
| fib(27) isteği, yorumlanmış | 30 | 30.618 ila 30.803 | 31.885 ila 34.906 | 30.758 ila 32.084 | 32.114 ila 36.194 |
| adım sınırının durdurduğu istek | 10 | 470.065 ila 480.351 | 485.464 ila 506.744 | 475.533 ila 499.927 | 481.583 ila 511.830 |
| bir kaydı saklayan form (`sync_all`) | 300 | 77.321 ila 78.069 | 78.875 ila 79.026 | 77.950 ila 78.060 | 78.940 ila 79.205 |
| zaten saklanmış bir kayıt için form | 300 | 0.410 ila 0.438 | 0.511 ila 0.771 | 0.417 ila 0.429 | 0.743 ila 0.761 |

- **Her satırın medyanları 0.1.33'ünkilerle örtüşür,** yeniden kullanılan bir sürümdeki istek ise
  paylaştıkları değer dışında 0.1.34 ile daha düşüktür: 0.147 ila 0.167 ms, 0.167 ila 0.184 ms'nin
  yanında. Bir p95 dışarıda kalır: 59 satırlık bir düzenlemeden sonraki istek, aynı medyanla 10.676
  ila 11.305 ms, 8.862 ila 10.640 ms'nin yanında.
- **On bir örnek programdan ikisi dışarıda kalır,** ikisi de 0.1.34 ile daha yüksek: medyanda
  `collections.rs` 1.043 ila 1.052 ms ile 0.997 ila 1.027 ms'nin yanında, `integers.rs` 8.544 ila
  9.272 ms ile 8.425 ila 8.452 ms'nin yanında. Adımlar aynıdır.
- **Bu, kodu değil derlemeyi izler.** Aynı şekilde derlenmiş altı program, sayfa ve program başına
  300 değişmemiş istek, 0.9'un altında bir yükte sırayla altı tur: `integers.rs`, kurulduğu haliyle
  0.1.33 ile 8.429 ila 8.863 ms, etiketinden derlenmiş 0.1.33 ile 8.325 ila 9.113 ms, 0.1.33'ün kodu
  ve yalnızca 0.1.34 numarasıyla 8.532 ila 9.122 ms, argümanlardaki değişikliği olmayan 0.1.34 ile
  8.620 ila 9.124 ms, arayüzün arkasındaki değişikliği olmayan 0.1.34 ile 8.337 ila 8.437 ms ve
  0.1.34 ile 8.515 ila 8.666 ms sürer. Başka bir numara altındaki 0.1.33 kodu 0.1.34'ün durduğu
  yerde durur, arayüzün arkasındaki değişikliği olmayan 0.1.34 ise etiketinden derlenmiş 0.1.33'ün
  başladığı yerde durur. Bu, envanterin açık M5 maddesidir: yalnızca yorumlayan istekler derlemeden
  derlemeye yüzde birkaç kayar.

### 0.1.34'te bir projenin sayfası

- **`crates` aşaması, üç çalıştırma:** sayfanın bir değişikliğinden sonraki istek medyanda 6.89 ila
  6.99 ms, `Cargo.toml` dosyasının bir değişikliğinden sonra 115.8 ila 117.8 ms sürer; sonraki
  başlatmalar bağımlılıkları 109 ila 119 ms'de hazırlar, değişmemiş bir istek 0.43 ila 0.49 ms
  sürer.

## 0.1.33

2026-12-22'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.32 ile aynı toolchain'le ölçüldü.
Değişen: paketinin bir hedefinin dosyası olan bir sayfa, cargo'nun o hedefe verdiği adla derlenir.
`measure.py` betiğinin `benchmarks` ve `crates` aşamaları, crates.io'dan kurulduğu haliyle 0.1.32'ye
karşı, 20:36'dan 20:53'e kadar, yayımlanan program üzerinde çalıştı; diğer aşamalar çalışmadı, çünkü
ölçtükleri hiçbir şey değişmedi. Bundan önce adın maliyeti, bir projenin bir sayfasında 0.1.32 ile
sırayla ölçüldü (`research/2026-12-22-0.1.33/cost/`).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,712,920 baytlık ikili dosya, `8c51c10` commit'inin derlemesi, yayımlanan program |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.32, 2,694,128 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 9 beklemenin tümü ona ulaştı, en uzunu 130 s sonra; tutulan bir çalıştırma sırasında başka süreçler 0.03 ila 0.05 işlemci kullandı ve hiçbir çalıştırma tekrarlanmadı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

### 0.1.33'te istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye. Bu sayfalar tek dosyalardır ve `rusterpret_source` adını korur.

| Ölçüm | Örnek sayısı | 0.1.32 medyan | 0.1.32 p95 | 0.1.33 medyan | 0.1.33 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.936 ila 7.001 | 8.088 ila 11.212 | 6.957 ila 7.705 | 7.672 ila 10.816 |
| yeni bir sürecin ilk isteği | 20 | 34.807 ila 37.783 | 48.995 ila 51.218 | 35.024 ila 36.822 | 48.317 ila 53.183 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.164 ila 0.206 | 0.228 ila 0.246 | 0.161 ila 0.203 | 0.224 ila 0.234 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.194 ila 6.257 | 7.999 ila 9.430 | 6.160 ila 6.319 | 8.585 ila 8.933 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.915 ila 8.064 | 9.574 ila 11.746 | 7.949 ila 8.044 | 9.071 ila 11.170 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.455 ila 10.575 | 11.397 ila 14.329 | 10.461 ila 10.616 | 12.310 ila 15.621 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.547 ila 35.754 | 44.571 ila 47.546 | 35.334 ila 35.797 | 44.283 ila 45.227 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.892 ila 25.008 | 34.189 ila 35.367 | 24.890 ila 25.070 | 33.218 ila 34.461 |
| fib(27) isteği, yorumlanmış | 30 | 31.060 ila 33.169 | 32.533 ila 34.644 | 31.532 ila 31.918 | 32.353 ila 33.194 |
| adım sınırının durdurduğu istek | 10 | 476.036 ila 501.862 | 489.463 ila 511.486 | 482.320 ila 490.384 | 489.696 ila 495.885 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.744 ila 78.030 | 78.995 ila 79.045 | 67.700 ila 77.731 | 79.007 ila 79.081 |
| zaten saklanmış bir kayıt için form | 300 | 0.412 ila 0.434 | 0.701 ila 0.762 | 0.404 ila 0.436 | 0.568 ila 0.766 |

- **Her satır 0.1.32 ile örtüşür.** On bir örnek program ikisinde de aynı sayıda adım atar, yalnızca
  `system.rs` hariç; onun sayısı her iki programla da çalıştırmadan çalıştırmaya değişir.

### 0.1.33'te kendine ait bir adı olan bir projenin sayfası

- **`crates` aşaması, üç çalıştırma,** sayfası kütüphanesi olan ve bu sürümden beri `crate_page`
  adını taşıyan, `strsim` içeren bir proje: sayfanın bir değişikliğinden sonraki istek medyanda 6.92
  ila 7.01 ms, `Cargo.toml` dosyasının bir değişikliğinden sonra 116.3 ila 117.7 ms sürer; sonraki
  başlatmalar bağımlılıkları 109 ms'de hazırlar.
- **Adın maliyeti,** kütüphanenin generic tiplerini kullanan bir projenin bir sayfası, sırayla üç
  program, altı tur, sayfaların klasörleri aralarında dönerek: kurulduğu haliyle 0.1.32, bu makinede
  etiketinden derlenen 0.1.32 ve 0.1.33. Bir düzenlemeden sonraki istek medyanda 24.812 ila 25.510
  ms, 24.660 ila 25.827 ms ve 24.645 ila 26.068 ms sürer, bunlar örtüşür. Bir başlatmadan sonraki
  ilk istek 59.189 ila 61.587 ms, 58.173 ila 61.699 ms ve 62.751 ila 63.607 ms sürer: bir kez 2 ila
  4 ms daha fazla, çünkü kütüphanenin 61 yerine 104 işlevi çevrilir. Her program için kendine ait
  bir klasörle yapılan iki önceki çalıştırma, düzenlemeyi 0.1.33 ile önce 1.5 ms daha düşük, sonra
  1.2 ms daha yüksek verdi; bu klasörü izliyordu.

## 0.1.32

2026-12-22'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.31 ile aynı toolchain'le ölçüldü.
Değişen: bir başlatmanın ve bir isteğin standart kütüphanenin hazırlığını nasıl beklediği;
kütüphanesi hazırlanmış bir sunucuya giden bir istek, kütüphanenin durumuna bir kez daha bakılması
dışında aynı kodu çalıştırır. `measure.py` betiğinin `benchmarks`, `starts` ve `pause` aşamaları,
crates.io'dan kurulduğu haliyle 0.1.31'e karşı, 16:54'ten 17:17'ye kadar, yayımlanan program
üzerinde çalıştı; diğer aşamalar çalışmadı, çünkü ölçtükleri hiçbir şey değişmedi. Ardından bir
soğuk başlatma ve ilk istek 0.1.31 ile sırayla ölçüldü, ayrıca kütüphane olmadan bir başlatmadan
sonraki ilk istek (`research/2026-12-22-0.1.32/`).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,694,152 baytlık ikili dosya, `d2a08c3` commit'inin derlemesi, yayımlanan program |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.31, 2,684,312 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 14 beklemenin tümü ona ulaştı, en uzunu 75 s sonra; tutulan bir çalıştırma sırasında başka süreçler 0.11 ila 0.19 işlemci kullandı (1.44 gören bir çalıştırma tekrarlandı) |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu aşamaların 16:14'te başlayan ilk çalıştırması atıldı: inceleme bu sırada makinede derleme ve test
yaptı.

### 0.1.32'de istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.31 medyan | 0.1.31 p95 | 0.1.32 medyan | 0.1.32 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.066 ila 7.523 | 7.541 ila 10.254 | 6.933 ila 7.046 | 7.868 ila 8.059 |
| yeni bir sürecin ilk isteği | 20 | 36.085 ila 48.341 | 50.483 ila 59.702 | 34.479 ila 40.201 | 44.145 ila 51.458 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.169 ila 0.205 | 0.237 ila 0.257 | 0.189 ila 0.207 | 0.244 ila 0.255 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.154 ila 6.252 | 8.403 ila 9.638 | 6.192 ila 6.276 | 8.466 ila 9.327 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.829 ila 7.954 | 8.736 ila 10.011 | 7.840 ila 7.943 | 8.701 ila 9.038 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.299 ila 10.555 | 10.888 ila 13.461 | 10.506 ila 10.663 | 11.499 ila 12.322 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.271 ila 35.917 | 46.475 ila 49.359 | 35.940 ila 36.650 | 48.490 ila 49.994 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.822 ila 25.034 | 33.782 ila 35.144 | 24.504 ila 24.817 | 28.492 ila 35.079 |
| fib(27) isteği, yorumlanmış | 30 | 30.900 ila 31.813 | 32.257 ila 33.051 | 30.687 ila 30.931 | 31.791 ila 41.035 |
| adım sınırının durdurduğu istek | 10 | 473.261 ila 490.688 | 485.665 ila 500.624 | 470.691 ila 481.656 | 487.708 ila 491.964 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.111 ila 77.522 | 79.033 ila 100.813 | 67.188 ila 68.250 | 78.952 ila 112.097 |
| zaten saklanmış bir kayıt için form | 300 | 0.428 ila 0.444 | 0.730 ila 0.769 | 0.414 ila 0.437 | 0.500 ila 0.765 |

- **Biri dışında her satır 0.1.32 ile örtüşür ya da daha aşağıdadır:** 196 satırlık bir düzenlemeden
  sonraki istek 0.02 ila 1.38 ms daha yüksekti, 35.940 ila 36.650 ms, 35.271 ila 35.917 ms'nin
  yanında. Bir kez daha bakıldı, yalnızca bu satırda sırayla üç program, her biri 300 düzenlemelik
  beş tur, sıra her turda değiştirildi (`research/2026-12-22-0.1.32/three-arms/`): kurulduğu haliyle
  0.1.31, bu makinede etiketinden derlenen 0.1.31 ve 0.1.32, 32.860 ila 34.925 ms, 32.684 ila 34.450
  ms ve 32.552 ila 34.239 ms medyanlar verdi. Örtüşürler; bu, çalıştırmalar arasındaki saçılmadır.
- On bir örnek program ikisinde de aynı sayıda adım atar, yalnızca `system.rs` hariç; onun sayısı
  her iki programla da çalıştırmadan çalıştırmaya değişir.

### 0.1.32'de başlatmalar

- **Boş bir önbellek klasörüyle ilk başlatma,** standart kütüphanenin hazırlığıyla birlikte,
  `starts` aşamasında 0.1.32 ile 14.58 ila 14.95 s ve 0.1.31 ile 14.32 ila 14.81 s sürdü, ardından
  sırayla ölçüldüğünde 14.923 ila 15.054 s'nin yanında 14.736 ila 14.785 s
  (`research/2026-12-22-0.1.32/cold/`). Ondan sonraki ilk istek 0.1.32 ile 116.9 ila 124.4 ms,
  0.1.31 ile 117.2 ila 121.1 ms sürdü. Adresten önceki başlatma ikisinde de aynı koddur.
- **Kütüphane olmadan bir başlatmadan sonra kütüphaneyi hazırlayan bir istek,** 0.1.32'de yeni:
  kilidi başka bir süreç tarafından `--cargo-limit 30` süresinden uzun tutulmuş bulan bir başlatma
  portunu 30.011 ila 30.049 s sonra açar; kilit geri verildiğinde ilk istek hazırlığı arka planda
  başlatır ve yanıtını 14.807 ila 15.124 s sonra, bir hazırlığın süresinde, alır, sonraki istek ise
  0.454 ila 0.505 ms sonra. Üç tekil çalıştırma.
- **İlk istekten önceki duraklama** 0.1.31 ile olduğu gibidir: duraklama olmadan medyanda 34.6 ms ve
  0.2 ila 1 saniyeden sonra 25.2 ila 25.5 ms, 35.4 ve 25.3 ila 26.0 ms'nin yanında.

## 0.1.31

2026-12-22'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.30 ile aynı toolchain'le ölçüldü.
Değişen: arayüzün arkasında artık bir yanıtın hiçbir metni aranmaz ve değiştirilmez; yorumlayıcının
ve bir sayfanın hazırlığının hiçbir satırı değişmedi. `measure.py` betiğinin her aşaması,
crates.io'dan kurulduğu haliyle 0.1.30'a karşı, 12:44'ten 14:27'ye kadar çalıştı; `install`
çalışmadı, çünkü ne kurucu ne de toolchain değişti.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,684,368 baytlık ikili dosya, `bdb1562` commit'inin derlemesi, yayımlanan program |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.30, 2,686,800 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 35 beklemenin tümü ona ulaştı, en uzunu 130 s sonra; tutulan bir çalıştırma sırasında başka süreçler 0.07 ila 0.20 işlemci kullandı (üç çalıştırma tekrarlandı) |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Aşamalar, içinde hiçbir şeyin düzenlenmediği kendi çalışma ağacında çalıştı ve çalıştıkları sürece
geliştirici hiçbir şey derlemedi ve test etmedi. Ham çıktı ve rapor
`research/2026-12-22-0.1.31/measurement/` içindedir.

### 0.1.31'da istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.30 medyan | 0.1.30 p95 | 0.1.31 medyan | 0.1.31 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.764 ila 7.097 | 8.405 ila 10.537 | 7.118 ila 7.405 | 8.010 ila 11.079 |
| yeni bir sürecin ilk isteği | 20 | 34.671 ila 37.335 | 41.169 ila 58.245 | 36.426 ila 42.127 | 50.427 ila 51.618 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.159 ila 0.197 | 0.189 ila 0.230 | 0.171 ila 0.207 | 0.219 ila 0.233 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.205 ila 6.283 | 8.456 ila 8.964 | 6.181 ila 6.295 | 8.761 ila 25.585 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.824 ila 8.057 | 11.215 ila 11.939 | 7.892 ila 7.958 | 9.014 ila 11.991 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.434 ila 10.583 | 14.819 ila 27.453 | 10.399 ila 10.595 | 12.804 ila 16.100 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.550 ila 36.546 | 45.105 ila 52.464 | 35.360 ila 36.137 | 46.021 ila 48.693 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.625 ila 24.824 | 33.432 ila 34.222 | 24.790 ila 25.086 | 32.784 ila 35.233 |
| fib(27) isteği, yorumlanmış | 30 | 30.593 ila 31.087 | 32.379 ila 43.819 | 31.341 ila 31.717 | 32.417 ila 42.063 |
| adım sınırının durdurduğu istek | 10 | 472.433 ila 474.635 | 478.384 ila 492.987 | 478.006 ila 485.586 | 490.520 ila 492.748 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.078 ila 67.362 | 78.308 ila 97.760 | 67.060 ila 67.549 | 78.810 ila 111.586 |
| zaten saklanmış bir kayıt için form | 300 | 0.417 ila 0.432 | 0.489 ila 0.763 | 0.390 ila 0.425 | 0.511 ila 0.749 |

- **Bir düzenlemeden sonraki istek 0.1.30 ile olduğu kadar hızlıdır:** üç çalıştırmanın aralıkları
  bir düzenlemenin beş satırının hepsinde örtüşür. On bir örnek program ikisinde de aynı sayıda adım
  atar, yalnızca `system.rs` hariç; onun sayısı her iki programla da çalıştırmadan çalıştırmaya
  değişir.
- **Üç satır 0.1.31 ile daha yüksektir ve aralıkların dışındadır:** süreç başlangıcı 0.02 ila 0.64
  ms, fib(27) 0.25 ila 1.12 ms ve adım sınırının durdurduğu istek 3 ila 13 ms kadar. 0.1.31, bir
  başlangıcın ya da yorumlayıcının çalıştırdığı hiçbir satırı değiştirmez. Bir kez daha bakıldı,
  sırayla üç program, altı tur, sıra her turda değiştirildi
  (`research/2026-12-22-0.1.31/three-arms/`): kurulduğu haliyle 0.1.30, bu makinede etiketinden
  derlenen 0.1.30 ve 0.1.31. Başlangıcın medyanları 6.620 ila 7.258 ms, 6.619 ila 7.281 ms ve 6.636
  ila 7.315 ms'dedir, fib(27) medyanları 30.578 ila 31.560 ms, 31.327 ila 32.088 ms ve 31.139 ila
  31.921 ms'dedir. Hepsi örtüşür ve fib(27) için 0.1.31, 0.1.30'un iki derlemesinin arasındadır:
  fark koda değil, 0.1.28 ve 0.1.29 ölçümlerindeki gibi programın derlemesine bağlıdır. Ardından
  aynı şekilde kendi sayfasıyla çalıştırılan, adım sınırının durdurduğu bir istek 423.000 ila
  439.708 ms, 423.369 ila 437.587 ms ve 429.373 ila 437.976 ms medyanları verdi; bunlar da örtüşür.
- Her iki programın her çalıştırmasında yeni bir sürecin bir ilk isteği, önceki sürümlerde olduğu
  gibi, yaklaşık bir saniye sürdü (0.1.31 ile 1,156 ila 1,200 ms).
- Yeniden yazılan kütüphane 0.1.31 ile 14.21 ila 14.91 s, 0.1.30 ile 14.58 ila 14.77 s sürdü.

### 0.1.31'de arayüzün arkası ve yanlış bir tahminin yanında doğru bir tahmin

- **`interface`, üç çalıştırma:** HTTP API üzerinden 8 satırlık bir yazma ve bir çalıştırma medyanda
  6.520 ila 6.575 ms, 196 satırlık olanı 34.398 ila 34.538 ms sürer (0.1.30 kendi ölçümünde: 6.436
  ila 6.657 ms ve 33.322 ila 34.619 ms); 8 satırlık değişmemiş bir sayfa 0.416 ila 0.423 ms. Her
  yanıtta yol araması kalktı ve bu sayıların hiçbirinde görünmez.
- **Yanlış bir tahminin yanında doğru bir tahminin süresi** (envanterin P9'u, daha önce hiç
  ölçülmedi; `research/2026-12-22-0.1.31/timing/`): arayüzün arkasında `evaluate` üzerinden, tahmin
  edilen yolu bir `compile_error!` içinde taşıyan bir sayfa ve onunla bir dosyayı adlandıran bir
  sayfa, önbellek klasörü, cargo home ve toolchain için, sakin bir makinede her biri sırayla 1,000
  çift. Medyanlar 4.689 ila 5.092 ms'dedir ve doğru tahminin medyanı yanlış tahmininkinden -0.021
  ila +0.013 ms farklıdır, üç kez 0.005 ms'nin altında, bir yönü olmadan: altı farktan beşi doğru
  tahminin daha hızlı olduğunu söyler, biri daha yavaş olduğunu. Yük altında 300 çiftlik bir ilk
  çalıştırma -0.024 ila +0.059 ms verdi. Bir programın birkaç bin istekte okuyabileceği bir fark
  görünmez; daha küçük bir fark bununla dışlanmış değildir.

### 0.1.31'de dayanıklılık, playground ve bir crate'li bir proje

- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.2 ila 35.5
  ms, sakin bir makinede dört sayfada dört istemciyle 35.6 ila 35.8 ms ve her işlemci meşgulken 97.9
  ila 100.8 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 62.2 ila 63.5 MiB
  anonim bellek tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar, analiz süreci 0.1.31 ile 134.6 MiB, 0.1.30 ile 137.2
  MiB.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.31 ile 100,000 ve
  0.1.30 ile 20,000 hazırlık: 20,000'den sonra analiz süreçleri 311.3 MiB anonim bellek tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme),
  0.1.30 ise 337.6 MiB, ve 100,000'den sonra 343.5 MiB. Süreçlerin 0.1.27'den beri fazladan
  tuttukları değişmedi ve açıklanmadı (envanterin M1'i).
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 21.7 ila 22.2 ms sürer; bir oturumun iki süreci ilk önizlemeden sonra 130.5 ila 130.6 MiB
  tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 381 ila 417 ms'de hazırlar,
  sonraki başlatmalar 106 ila 110 ms'de; sayfanın bir değişikliğinden sonraki istek medyanda 6.85
  ila 6.94 ms, `Cargo.toml` değişikliğinden sonra 116.2 ila 116.6 ms sürer.

## 0.1.30

2026-12-22'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.29 ile aynı toolchain'le ölçüldü.
Değişen: bir crate'in içinde fırlatılan bir yükün yeri kütüphaneden okunur, bu da tohuma
kütüphanenin iki fonksiyonunu ekler, ve `.ctors` ya da `.dtors` içindeki bir öğe reddedilir.
`measure.py` betiğinin her aşaması, crates.io'dan kurulduğu haliyle 0.1.29'a karşı, 02:44'ten
04:26'ya kadar çalıştı; `install` çalışmadı, çünkü ne kurucu ne de toolchain değişti.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,687,080 baytlık ikili dosya, `9a0ad0c` commit'inin derlemesi; yayımlanan program ondan, ölçülen hiçbir isteğin geçmediği, çağıranın izlendiği yerde fırlatılan bir yükün yeriyle ve çıktı şemasının açıklamasındaki bir cümleyle ayrılır, 2,686,760 bayt |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.29, 2,682,048 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 35 beklemenin tümü ona ulaştı, en uzunu 145 s sonra; tutulan bir çalıştırma sırasında başka süreçler 0.02 ila 0.08 işlemci kullandı (0.65 gören bir çalıştırma tekrarlandı) |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Aşamalar, içinde hiçbir şeyin düzenlenmediği kendi çalışma ağacında çalıştı ve çalıştıkları sürece
geliştirici hiçbir şey derlemedi ve test etmedi. Ham çıktı ve rapor
`research/2026-12-22-0.1.30/measurement/` içindedir.

### 0.1.30'da istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.29 medyan | 0.1.29 p95 | 0.1.30 medyan | 0.1.30 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.287 ila 7.571 | 8.120 ila 11.395 | 6.973 ila 7.587 | 8.173 ila 10.882 |
| yeni bir sürecin ilk isteği | 20 | 35.516 ila 42.543 | 51.285 ila 57.866 | 35.068 ila 42.250 | 48.937 ila 50.911 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.145 ila 0.171 | 0.181 ila 0.227 | 0.147 ila 0.171 | 0.190 ila 0.220 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.187 ila 6.284 | 7.074 ila 8.829 | 6.151 ila 6.162 | 6.625 ila 8.792 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.944 ila 8.043 | 11.206 ila 11.706 | 7.881 ila 8.014 | 9.072 ila 11.433 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.332 ila 10.527 | 11.733 ila 13.676 | 10.407 ila 10.495 | 11.343 ila 14.744 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.294 ila 35.997 | 43.898 ila 48.903 | 35.295 ila 36.017 | 45.284 ila 48.325 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.789 ila 24.997 | 32.481 ila 33.119 | 24.587 ila 24.785 | 32.456 ila 33.759 |
| fib(27) isteği, yorumlanmış | 30 | 31.585 ila 32.115 | 33.054 ila 33.608 | 31.843 ila 33.747 | 32.679 ila 51.376 |
| adım sınırının durdurduğu istek | 10 | 479.079 ila 494.404 | 493.574 ila 500.550 | 487.900 ila 493.148 | 491.964 ila 499.315 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.075 ila 67.392 | 78.366 ila 104.258 | 67.038 ila 67.184 | 78.059 ila 78.598 |
| zaten saklanmış bir kayıt için form | 300 | 0.409 ila 0.450 | 0.645 ila 0.749 | 0.410 ila 0.441 | 0.584 ila 0.784 |

- **Hiçbir istek 0.1.29'dakinden yavaş değildir:** üç çalıştırmanın aralıkları ikisi dışında her
  satırda örtüşür; bu ikisi 7 satırlık bir düzenlemeden ve bir modülün düzenlenmesinden sonraki
  istektir ve 0.1.30 orada 0.03 ve 0.004 ms daha düşüktür. On bir örnek program ikisinde de aynı
  sayıda adım atar, yalnızca `system.rs` hariç; onun sayısı her iki programla da çalıştırmadan
  çalıştırmaya değişir.
- Her iki programın her çalıştırmasında yeni bir sürecin bir ilk isteği, önceki sürümlerde olduğu
  gibi, yaklaşık bir saniye sürdü (0.1.30 ile 1,163 ila 1,204 ms).
- Yeniden yazılan kütüphane 0.1.30 ile 14.64 ila 14.90 s, 0.1.29 ile 14.47 ila 14.79 s sürdü.

### 0.1.30'un son kodu üzerindeki istekler

Yukarıdaki ölçüm `9a0ad0c` üzerinde, F8'in düzeltilmesinden önce çalıştı; bu düzeltme yorumlayıcının
yalnızca bir panic'ten sonra çalışan iki yerini değiştirdi ve ölçümün mutlak sayıları yukarıdaki
tablonunkiler olarak kalır. `benchmarks` aşaması son kod üzerinde (`2415a1f`, `dba962d`'nin
programı) iki kez daha, kurulduğu haliyle 0.1.29 ile sırayla, her biri üç çalıştırma olarak çalıştı
(`research/2026-12-22-0.1.30/measurement-final/`, `measurement-quiet/`):

- **Diskte yük altında,** 08:26'dan 08:48'e kadar, sistemin günlük denetimi (`aide`) diski okurken:
  disk üzerindeki baskı en az bir süreç için yüzde 30 ila 92 idi (medyan 65), 0.9'un altında bir yük
  için altı beklemenin hiçbiri ona ulaşmadı (1.00 ila 1.67) ve başka süreçler 0.08 ila 0.10 işlemci
  kullandı. Bu çalıştırmanın süreleri bu tablo için sayı değildir. On bir örnek program 0.1.29 ile
  olduğu gibi aynı sayıda adım atar; on dört satırdan on üçü 0.1.30 ile örtüşür ya da daha düşüktür
  ve 59 satırlık bir düzenlemeden sonraki istek daha yüksekti, medyanda 7.826 ila 7.927 ms'nin
  yanında 7.988 ila 8.028 ms.
- **Sakin bir makinede,** 10:22'den 10:37'ye kadar, altı beklemenin tümü eşiğine ulaştı: aynı satır
  0.003 ms farklıydı, 7.866 ila 7.930 ms'nin yanında 7.933 ila 8.051 ms; diğer her satır 0.1.30 ile
  örtüşür ya da daha düşüktür (fib(27) 32.068 ila 32.426 ms'nin yanında 31.375 ila 31.422 ms). İlk
  sakin çalıştırmada, `9a0ad0c` üzerinde, bu satır tersineydi, 7.944 ila 8.043 ms'nin yanında 7.881
  ila 8.014 ms.
- **Yalnızca o satırda sırayla üç program,** 10:38'den 10:40'a kadar: kurulduğu haliyle 0.1.29,
  `9a0ad0c` derlemesi ve `dba962d` derlemesi, her biri 300 düzenlemelik beş tur, sıra her turda
  değiştirildi, bir sayfa tek dosya olarak sunuldu, çoğu çalıştırmanın kendisi olan 1.94 ila
  2.10'luk bir yükte (`research/2026-12-22-0.1.30/three-arms/`). Turların medyanları 6.823 ila 6.945
  ms, 6.856 ila 6.894 ms ve 6.845 ila 6.968 ms'dedir ve örtüşür. 59 satırlık bir düzenlemeden
  sonraki istek 0.1.29 ile olduğu kadar hızlıdır; önceki çalıştırmaların gösterdiği, çalıştırmalar
  arasındaki yayılımdır, yaklaşık 0.1 ms.

### 0.1.30'da dayanıklılık, arayüz, playground ve bir crate'li bir proje

- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.3 ila 35.7
  ms, sakin bir makinede dört sayfada dört istemciyle 35.6 ms ve her işlemci meşgulken 97.9 ila
  102.0 ms sürer. Bir istemcinin 5,001 hazırlığından sonra analiz süreci 62.3 ila 63.6 MiB anonim
  bellek tutar.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda iki
  programla da 43.5 MiB anonim bellek tutar. Analiz süreci bu çalıştırmada 0.1.30 ile 140.5 MiB,
  0.1.29 ile 170.9 MiB tutar; 0.1.29 kendi ölçümünde 134.8 MiB tutuyordu: bu sayı aynı programın
  çalıştırmaları arasında, iki programın birbirinden farkından daha fazla değişir.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.30 ile 100,000 ve
  0.1.29 ile 20,000 hazırlık: 20,000'den sonra analiz süreçleri 339.5 MiB anonim bellek tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme),
  0.1.29 ise 308.3 MiB, ve 100,000'den sonra 361.6 MiB (0.1.29 kendi ölçümünde: 335.9 ve 379.1
  MiB). Dört süreçten ikisi yaklaşık 93 MiB'de, ikisi 74 MiB'de durur; süreçlerin 0.1.27'den beri
  fazladan tuttukları değişmedi ve açıklanmadı (envanterin M1'i).
- **`interface`, üç çalıştırma:** HTTP API üzerinden 8 satırlık bir yazma ve bir çalıştırma
  medyanda 6.436 ila 6.657 ms, 196 satırlık olanı 33.322 ila 34.619 ms sürer; 8 satırlık değişmemiş
  bir sayfa 0.422 ila 0.423 ms.
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 22.0 ila 22.3 ms sürer; bir oturumun iki süreci ilk önizlemeden sonra 130.7 ila 130.8
  MiB tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 376 ila 423 ms'de hazırlar,
  sonraki başlatmalar 107 ila 110 ms'de; sayfanın bir değişikliğinden sonraki istek medyanda 6.83
  ila 6.88 ms, `Cargo.toml` değişikliğinden sonra 115.3 ila 116.7 ms sürer.

### Native programdaki gibi bir hash tablosu, ölçüldü ve alınmadı

Standart kütüphane `--cfg miri` ile hazırlanır; bu durumda `hashbrown` 8 baytlık genel grubunu
alır. `hashbrown` kütüphanesini bu işaret olmadan hazırlayan bir kol
(`research/2026-12-22-0.1.30/hashbrown/`) native programın tablosunu verir: 1 ila 7 elemanlı bir
küme, şimdi 7 olduğu yerde native olarak olduğu gibi 14 kapasiteye sahiptir ve sabit bir hasher'lı
bir map 100 girdiden itibaren de native sırayla dolaşılır. Kolun bir `HashMap` ve bir `HashSet`
dolduran sayfası x = 1,000 ile kolla 17.9 ms, kolsuz 12.3 ila 12.6 ms sürdü, yüzde 42 ila 45 daha
fazla, çünkü SSE2 grubu yorumlanan vektör işlemleri olarak çalışır. Alınmadı: Rust iki değeri de
vaat etmez.

## 0.1.29

2026-12-21'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.28 ile aynı toolchain'le ölçüldü.
Değişen: arayüzün arkasında analiz, dosyaları toolchain'i yer tutucuyla adlandıran ikinci bir
hazırlanmış kütüphane kullanır ve yükleyici bu yer tutucuyu kütüphanenin kaynaklarına götürür;
arayüz olmadan hiçbir şey değişmedi. `measure.py` betiğinin her aşaması, crates.io'dan kurulduğu
haliyle 0.1.28'e karşı, 18:56'dan 20:41'e kadar çalıştı; `install` çalışmadı, çünkü ne kurucu ne de
toolchain değişti. Bundan önce ikinci kütüphanenin maliyetleri ve arayüzün arkasında bir kaydetmeden
sonraki istek sırayla ölçüldü (`research/2026-12-21-0.1.29/arms/`).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,679,920 baytlık ikili dosya, `388afb0` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.28, 2,674,992 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 35 beklemenin tümü ona ulaştı, en uzunu 120 s sonra; tutulan bir çalıştırma sırasında başka süreçler 0.02 ila 0.13 işlemci kullandı (0.87 gören bir çalıştırma tekrarlandı) |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Aşamalar, içinde hiçbir şeyin düzenlenmediği kendi çalışma ağacında çalıştı ve çalıştıkları sürece
geliştirici hiçbir şey derlemedi ve test etmedi. Ham çıktı ve rapor
`research/2026-12-21-0.1.29/measurement/` içindedir.

### 0.1.29'da istekler

Program başına sırayla benchmark'ın üç çalıştırması, arayüz olmadan, kütüphane her çalıştırmadan
önce sayfa önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri,
milisaniye.

| Ölçüm | Örnek sayısı | 0.1.28 medyan | 0.1.28 p95 | 0.1.29 medyan | 0.1.29 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 7.095 ila 7.104 | 8.254 ila 11.053 | 6.949 ila 7.511 | 7.780 ila 11.301 |
| yeni bir sürecin ilk isteği | 20 | 35.507 ila 36.591 | 51.382 ila 55.106 | 35.776 ila 48.184 | 46.919 ila 57.695 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.176 ila 0.208 | 0.233 ila 0.253 | 0.163 ila 0.189 | 0.219 ila 0.260 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.200 ila 6.276 | 7.738 ila 9.163 | 6.245 ila 6.309 | 7.106 ila 9.258 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.945 ila 8.016 | 9.402 ila 11.289 | 7.802 ila 7.975 | 9.181 ila 9.533 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.459 ila 10.604 | 11.294 ila 14.736 | 10.417 ila 10.532 | 12.316 ila 21.480 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.721 ila 36.549 | 48.569 ila 49.085 | 35.255 ila 35.928 | 44.695 ila 48.794 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.810 ila 25.060 | 33.400 ila 35.015 | 24.780 ila 25.057 | 30.652 ila 34.022 |
| fib(27) isteği, yorumlanmış | 30 | 30.361 ila 30.930 | 31.957 ila 37.162 | 31.493 ila 31.909 | 32.972 ila 52.726 |
| adım sınırının durdurduğu istek | 10 | 463.834 ila 471.770 | 478.719 ila 485.665 | 477.124 ila 479.737 | 485.871 ila 507.706 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.097 ila 67.123 | 78.291 ila 78.840 | 67.112 ila 67.151 | 78.257 ila 100.647 |
| zaten saklanmış bir kayıt için form | 300 | 0.398 ila 0.429 | 0.516 ila 0.733 | 0.427 ila 0.433 | 0.740 ila 0.765 |

- **Bir düzenlemeden sonraki istek 0.1.28'deki kadar hızlıdır;** arayüz olmadan program aynı
  kütüphaneyi ve aynı yolu alır.
- **Yalnızca yorumlayan iki istek bu çalıştırmada daha yavaştır:** fib(27) yaklaşık 1 ms (31.5 ila
  31.9, 30.4 ila 30.9 ms'nin yanında) ve adım sınırının durdurduğu istek yaklaşık 10 ms (477.1 ila
  479.7, 463.8 ila 471.8 ms'nin yanında). 0.1.29 yorumlayıcının hiçbir satırını değiştirmez;
  0.1.28'in ölçümünde adım sınırının durdurduğu istek, 0.1.28 için 0.1.27'nin yanında aynı şekilde
  daha yavaştı, orada da yorumlayıcıda bir değişiklik olmadan, ve fib(27) örtüştü. Bir kez daha
  incelendi ve daha fazla izlenmedi: fark programın derlemesini izler, bir isteğin kodunu değil.
- Her iki programın her çalıştırmasında yeni bir sürecin bir ilk isteği, önceki sürümlerde olduğu
  gibi, yaklaşık bir saniye sürdü.
- Boş bir önbellek klasörüyle ilk başlatma 0.1.29 ile 14.79 ila 14.95 s, 0.1.28 ile 14.78 ila 15.09
  s sürdü, her biri arayüz olmadan sırayla üç başlatma; ikisinde de önbellek klasöründe 104,914,179
  bayt. Temiz bir hedef klasöründen bir release derlemesi 14.78 s sürdü.

### 0.1.29'da iki hazırlanmış kütüphane

Kurulduğu haliyle 0.1.28 ile sırayla üç tur (`arms/starts.txt`), her başlatma 3 satırlık bir
sayfayla, adres yazdırılana kadar saniye, yük 1.8 ila 6.5:

| Durum | 0.1.28 | 0.1.29 |
| --- | ---: | ---: |
| ilk başlatma, arayüz olmadan | 14.78 ila 14.86 | 14.68 ila 15.04 |
| ilk başlatma, arayüzle | 14.57 ila 14.88 | 14.69 ila 14.97 |
| ilkinden sonra diğer yoldaki bir başlatma | 0.01 | 14.55 ila 15.00 |
| iki yoldan birindeki sonraki bir başlatma | 0.01 | 0.01 |
| iki yoldan sonra önbellek klasörü | 106,497,245 bayt | 211,147,114 bayt |
| 0.1.28'den bir güncellemeden sonra bir başlatma, arayüz olmadan | | 14.19 ila 14.84 |
| aynısı, arayüzle | | 14.29 ila 14.90 |

İki yol da kullanılmışken 0.1.28'den bir güncellemeden sonra önbellek klasörü 317,644,359 bayt
tutar: 0.1.28'in klasörü ve 0.1.29'un her iki klasörü.

### 0.1.29'da arayüzün arkasında

0.1.28 ile sırayla, arayüzle, milisaniye, medyan ve p95, tüm istekler bir arada (`arms/`):

| Ölçüm | İstek | 0.1.28 | 0.1.29 |
| --- | ---: | ---: | ---: |
| kaydetme ve istek, 8 satır | 1,800 | 6.070 / 7.080 | 6.079 / 6.808 |
| kaydetme ve istek, 190 satır | 1,800 | 10.236 / 11.197 | 10.268 / 11.173 |
| kaydetme ve istek, kütüphanenin bir satırını alıntılayan bir tip hatası | 1,200 | tur başına medyanda 12.26 ila 12.76 | tur başına medyanda 12.25 ila 12.43 |
| sırayla kaydedilen 24 sayfa, blokların medyanı | 6,000 | 14.864 / 16.710 | 14.984 / 16.694 |

Analiz süreçleri aynı belleği tutar: 24 sayfanın 1,000 hazırlığından sonra 80.5 ila 94.4 MiB, 80.9
ila 94.7 MiB'nin yanında, anonim. `interface` aşamasının üç çalıştırması, HTTP API üzerinden 8
satırlık bir yazma ve bir çalıştırma için medyanda 6.484 ila 6.591 ms verir.

### 0.1.29'da dayanıklılık, playground ve bir crate'li bir proje

- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık, sakin bir makinede bir istemciyle ve
  dört sayfada dört istemciyle medyanda 35.4 ila 35.6 ms ve her işlemci meşgulken 98.4 ila 100.8 ms
  sürer.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda 0.1.28 gibi
  43.4 MiB anonim bellek tutar; analiz süreci 134.8 MiB, 138.0 MiB'nin yanında.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 100,000 hazırlık 0.1.29
  ile ve 20,000 hazırlık 0.1.28 ile: 20,000'den sonra analiz süreçleri 335.9 MiB anonim bellek
  tutar (sunucu sayıma dahil, bkz. 0.1.44'teki 2026-12-27 tarihli düzeltme), 0.1.28 ise 319.1 MiB; 100,000'den sonra 379.1 MiB, dört süreçten üçü yaklaşık 93 MiB'de;
  0.1.27'nin bellek ayırıcısının dördüncü arenası hâlâ oradadır.
- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 21.7 ila 22.1 ms sürer; bir oturumun iki süreci ilk önizlemeden sonra 130.6 MiB tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 375 ila 410 ms'de hazırlar,
  sonraki başlatmalar 108 ila 135 ms'de; sayfanın bir değişikliğinden sonraki istek medyanda 6.85
  ila 6.95 ms, `Cargo.toml` değişikliğinden sonra 115.8 ila 117.8 ms sürer.

### Bellek ayırıcısının dördüncü arenası, 0.1.29'un yayımlanmasından sonra ölçüldü

0.1.27'den beri dört sayfada dört istemcinin analiz süreçleri 0.1.26'ya göre daha fazla bellek
tutar. 2026-12-22'de 00:05'ten 02:02'ye kadar ölçüldü (`research/2026-12-22-0.1.30/`):

- **Dördüncü arena nereden gelir.** Analiz süreci her analiz için üç iş parçacığı başlatır:
  jobserver'ın bir yardımcısı, derleyicinin iş parçacığı ve onun havuzunun ikinci bir iş parçacığı;
  derleyicinin iş parçacığı erken yanıtı gönderir, kapanış yanıtı ise analiz döndüğünde gelir. Her
  biri yaklaşık 39,000 hazırlıklık altı dakikalık iki turda 0.1.26'nın hiçbir analiz süreci
  glibc'nin dördüncü bir arenasını almadı, 0.1.29'un sekiz sürecinden beşi ise 4,676 ila 31,808
  istekten sonra aldı; beşinin üçünde o anda, bir analizin iki iş parçacığı olduğu yerde,
  derleyicinin üç iş parçacığı yaşıyordu. Son analizin havuz iş parçacığı, sonraki analiz iş
  parçacıklarını başlattığında hâlâ yaşıyordu. 0.1.26'ya kadar sunucu yanıtını ancak program
  yazıldıktan sonra alıyordu; bu da o iş parçacığına bitmek için zaman bırakıyordu.
- **Bu iş parçacıklarını bekleyen bir kol,** her analizden önce en fazla 5 ms, 0.1.29 ve 0.1.26 ile
  sırayla ölçüldü, her biri 55,000 hazırlık, iki tur: hiçbir analiz süreci dördüncü bir arena almadı
  ve dört süreç sonunda 323.0 ve 287.3 MiB anonim bellek tuttu; 0.1.29 ise 346.6 ve 307.1 MiB,
  0.1.26 da 259.3 ve 269.7 MiB tuttu. Sayaçlı bir kopya 55,000 analizden 211'inden önce bekledi,
  medyanda 146 µs ve en fazla 1.8 ms. Bir kaydetmeden sonraki istek aynı hızdaydı; bir sayfada
  duraklamasız dört istemci iki turda da medyanda 0.4 ms ve p95'te 1 ms daha fazla sürdü.
- **Alınmadı:** üç arenayla bir analiz süreci hâlâ 73 ila 82 MiB tutar, 0.1.26 ise 54 ila 71 MiB
  tutuyordu; yani dördüncü arena farkın yalnızca bir parçasıdır ve kol, dört istemcinin bir sayfayı
  paylaştığı yerde biraz maliyet getirir. Farkın geri kalanı açıklanmadı; bunun için hiçbir sürüm
  yayımlanmadı.

## 0.1.28

2026-12-21'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.27 ile aynı toolchain'le ölçüldü. Bir
isteğin yolunda değişen: bir analiz süreci her crate'in hash'ini not eder ve bir crate yeniden
derlendiğinde bir sayfayı yeniden çevirir, yükleyici ise bir dosyanın türünü tanıtıcısında ve dosya
açılmadığında meta verilerinden okur. `measure.py` betiğinin her aşaması, crates.io'dan kurulduğu
haliyle 0.1.27'ye karşı, 15:47'den 17:25'e kadar çalıştı; `install` çalışmadı, çünkü ne kurucu ne de
toolchain değişti. 100,000 hazırlık boyunca belleğin ve iki arenalı kolun ölçümleri tablolardan
sonra gelir.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,674,800 baytlık ikili dosya, programı 0.1.28 numarasıyla `d3e909d` commit'ininki olan `3f7c208` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.27, 2,652,520 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 34 beklemenin tümü ona ulaştı, en uzunu 115 s sonra; bir çalıştırma sırasında başka süreçler 0.03 ila 0.20 işlemci kullandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Aşamalar, içinde hiçbir şeyin düzenlenmediği kendi çalışma ağacında çalıştı ve çalıştıkları sürece
geliştirici hiçbir şey derlemedi ve test etmedi. Ham çıktı ve rapor
`research/2026-12-21-0.1.28/measurement/` içindedir.

### 0.1.28'de istekler

Program başına sırayla benchmark'ın üç çalıştırması, kütüphane her çalıştırmadan önce sayfa
önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri, milisaniye.

| Ölçüm | Örnek sayısı | 0.1.27 medyan | 0.1.27 p95 | 0.1.28 medyan | 0.1.28 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.967 ila 7.429 | 7.990 ila 8.927 | 6.956 ila 7.319 | 7.965 ila 9.970 |
| yeni bir sürecin ilk isteği | 20 | 35.257 ila 35.670 | 49.913 ila 51.976 | 35.445 ila 37.257 | 47.426 ila 51.407 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.172 ila 0.181 | 0.228 ila 0.239 | 0.157 ila 0.205 | 0.189 ila 0.229 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.109 ila 6.205 | 7.167 ila 9.090 | 6.110 ila 6.256 | 6.903 ila 8.486 |
| düzenlemeden sonraki istek, 59 satır | 300 | 7.866 ila 8.019 | 8.834 ila 10.654 | 7.917 ila 8.020 | 10.707 ila 10.897 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.397 ila 10.583 | 11.804 ila 15.274 | 10.440 ila 10.544 | 11.425 ila 14.598 |
| düzenlemeden sonraki istek, 196 satır | 300 | 35.719 ila 35.914 | 46.193 ila 48.754 | 35.573 ila 35.818 | 45.520 ila 48.097 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 24.509 ila 24.773 | 29.116 ila 33.654 | 24.687 ila 24.871 | 32.534 ila 33.756 |
| fib(27) isteği, yorumlanmış | 30 | 30.909 ila 31.215 | 32.128 ila 32.516 | 30.979 ila 31.710 | 32.614 ila 32.695 |
| adım sınırının durdurduğu istek | 10 | 468.167 ila 477.335 | 475.801 ila 517.916 | 477.806 ila 484.861 | 490.605 ila 493.063 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.064 ila 67.088 | 78.125 ila 78.167 | 67.050 ila 67.079 | 78.030 ila 78.300 |
| zaten saklanmış bir kayıt için form | 300 | 0.393 ila 0.431 | 0.492 ila 0.756 | 0.399 ila 0.435 | 0.730 ila 0.762 |

- **Bir düzenlemeden sonraki istek 0.1.27'deki kadar hızlıdır:** medyanların aralıkları bir düzenlemenin her
  satırında örtüşür; 101 satırlık modül için medyan 0.1 ila 0.2 ms daha yüksektir (24.687 ila 24.871, 24.509
  ila 24.773 ms'nin yanında) ve 59 satır için p95 daha yüksektir (10.707 ila 10.897, 8.834 ila
  10.654 ms'nin yanında). Adım sınırının durdurduğu istek medyanda 477.8 ila 484.9 ms sürdü, 468.2
  ila 477.3 ms'nin yanında; bu sürümün hiçbir şeyi yorumlayıcıya dokunmaz.
- Her iki programın her çalıştırmasında yeni bir sürecin bir ilk isteği, önceki sürümlerde olduğu
  gibi, yaklaşık bir saniye sürdü (en yüksek değer, 0.1.28 ile 1,023 ila 1,087 ms).
- Boş bir önbellek klasörüyle ilk başlatma 0.1.28 ile 14.06 ila 14.95 s, 0.1.27 ile 14.74 ila 14.98
  s sürdü, her biri sırayla üç başlatma, 1.0 ila 1.8'lik bir yükte; ikisinde de önbellek klasöründe
  104,914,179 bayt. Temiz bir hedef klasöründen bir release derlemesi 14.74 s sürdü, 1.0'lık bir
  yükte.

### 0.1.28'de dayanıklılık, çok sayfa ve uzun çalıştırma

- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık medyanda bir istemciyle 35.3 ila 35.6
  ms, sakin bir makinede dört sayfada dört istemciyle 35.5 ila 35.8 ms ve her işlemci meşgulken 97.9
  ila 101.0 ms sürer.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda 43.4 MiB
  anonim bellek tutar, aynı çalıştırmada 0.1.27'nin tuttuğu kadar; analiz süreci 139.3 MiB, 134.7
  MiB'nin yanında.
- **`measure.py` betiğinin uzun çalıştırması, dört sayfada dört istemci,** 0.1.28 ile 100,000 ve
  0.1.27 ile 20,000 hazırlık boyunca: 20,000'den sonra analiz süreçleri birlikte 342.9 MiB anonim
  bellek tutar, 0.1.27 ise 355.8 MiB; 100,000 boyunca toplam 296.5 ile 382.5 MiB arasında gezinir,
  sonunda dört süreçten üçü yaklaşık 93 MiB'de.
- **Aynı yük sırayla 0.1.26 ve 0.1.27 ile, her biri 100,000 hazırlık, iki tur**
  (`research/2026-12-21-0.1.28/long/hundred-thousand.txt`, dört sayfada 196 satırlık bir sayfa, dört
  analiz sürecinin anonim belleğinin toplamı, son 50,000'in medyanı):

| Tur | 0.1.26 | 0.1.27 |
| ---: | ---: | ---: |
| 1 | 301.4 MiB | 359.2 MiB |
| 2 | 287.9 MiB | 348.2 MiB |

  0.1.27 yüzde 19 ila 21 daha yüksektir ve en yüksek değerine sonda ulaşır; plato daha yüksektir,
  yalnızca daha erken ulaşılmış değildir. 0.1.27'nin dört sürecinden ikisinde ya da üçünde glibc'nin
  bellek ayırıcısı dördüncü bir iş parçacığı arenası tutar; 0.1.26'nın hiçbir süreci hiçbir anda
  buna sahip değildir. 0.1.28 bunu değiştirmez.

### 0.1.28'de aynı çağrı dört yoldan

Yalnızca 0.1.28 ile `interface` aşamasının üç çalıştırması. HTTP API üzerinden bir kaydetmeden
sonraki istek medyanda 8 satır için 6.170 ila 6.258 ms, 196 satır için 35.081 ila 35.166 ms sürer;
standart girdi üzerinden MCP ile değişmemiş bir istek 8 satır için 0.098 ila 0.102 ms. Üç
çalıştırmanın tümü ve her yolun süreleri `research/2026-12-21-0.1.28/measurement/` içindedir.

### 0.1.28'de playground ve bir crate'li bir proje

- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 22.8 ila 23.0 ms sürer, `serve` üzerinden aynı sayfa için 22.7 ila 22.9 ms'nin yanında;
  bir oturumun iki süreci ilk önizlemeden sonra 130.8 MiB tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 393 ila 422 ms'de hazırlar,
  sonraki başlatmalar 108 ila 110 ms'de; sayfanın bir değişikliğinden sonraki istek medyanda 6.82
  ila 7.00 ms, `Cargo.toml` değişikliğinden sonra 116.2 ila 117.1 ms sürer.

### 0.1.28'de yeniden derlenen bir crate

`research/2026-12-21-0.1.28/recompiled/` projesi, açıklaması ve gövdesi değişen, bir dizin
kaynağından bir crate, program başına sırayla beş başlatma, değişiklikten sonra sayfanın hazırlığı,
sunucunun günlüğe yazdığı şekliyle (`research/2026-12-21-0.1.28/reset/prepared.txt`):

| Program | İlk hazırlık | Crate yeniden derlendikten sonra | Yeniden çevrilen kütüphane işlevleri |
| --- | ---: | ---: | ---: |
| 0.1.27 | 135 ila 143 ms | 18 ila 23 ms, eski kodla | 0 |
| 0.1.28 | 133 ila 141 ms | 93 ila 120 ms | 1,006 |

Düzeltmenin bedeli, cargo bir crate'i yeniden derledikten sonra bir kez 75 ila 100 ms'dir: analiz
süreci tohumu ve sayfayı yeniden çevirir. cargo'nun crate için kendisinin harcadığı süre, iki
programda da buna eklenir.

### İki arenalı kol, ölçüldü ve alınmadı

Analiz süreci için `MALLOC_ARENA_MAX=2`, işletmecinin ayarlamadığı yerde sunucu tarafından
ayarlanır; 13:38'den 14:42'ye kadar `d3e909d` adayına karşı sırayla ölçüldü
(`research/2026-12-21-0.1.28/arena/`). Milisaniye, medyan ve p95, tüm turların tüm istekleri bir
arada:

| Ölçüm | İstek | Aday | Kol |
| --- | ---: | ---: | ---: |
| kaydetme ve istek, 8 satır, duraklamasız | 1,800 | 6.066 / 6.983 | 6.266 / 6.989 |
| kaydetme ve istek, 190 satır, duraklamasız | 1,800 | 10.235 / 10.962 | 10.371 / 11.658 |
| kaydetme ve istek, 8 satır, 0.2 s duraklama | 600 | 7.711 / 9.055 | 7.876 / 8.965 |
| kaydetme ve istek, 190 satır, 0.2 s duraklama | 600 | 11.710 / 12.549 | 11.751 / 12.800 |
| sırayla kaydedilen 24 sayfa, blokların medyanı | 6,000 | 14.896 / 16.541 | 14.964 / 16.901 |

Kolla her analiz süreci tek bir iş parçacığı arenası tutar ve dört sayfada dört istemci 50,000
hazırlık boyunca 182.1 ve 194.1 MiB tutar; aday ise 320.5 ve 295.7 MiB, 0.1.26 da 308.4 ve 264.9 MiB
tutar. Yeni bir sayfa (13.2 ila 14.6, 14.0 ila 15.3 ms'nin yanında) ve bir başlatmadan sonraki ilk
istek (33.0, 34.5 ila 35.2 ms'nin yanında) kolla daha hızlıydı, değişmemiş bir istek aynıydı.
Duraklamasız bir kaydetmeden sonraki istek altı turun her birinde medyanda 0.1 ila 0.2 ms daha
yavaştı ve bu, bir geliştiricinin tekrarladığı adımdır; kol dışarıda bırakıldı.

## 0.1.27

2026-12-21'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.26 ile aynı toolchain'le ölçüldü.
Değişen: bir analiz süreci, derleyici oturumunu sökmeden önce yanıt verir, sunucu tohumun kütüphane
işlevlerini analiz süreci başına bir kez tutar ve son analizin sökümü için bekleme bir saniyeyle
sınırlıdır. `measure.py` betiğinin her aşaması, crates.io'dan kurulduğu haliyle 0.1.26'ya karşı,
04:08'den 06:21'e kadar çalıştı; `install` çalışmadı, çünkü ne kurucu ne de toolchain değişti.
Bundan önce her değişiklik, `research/2026-12-21-0.1.27/` betikleriyle kendinden önceki sürüme karşı
sırayla ölçüldü ve bu sayılar `measure.py` tablolarından sonra gelir.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,652,456 baytlık ikili dosya, programı `3da49fa` commit'ininki olan `786a9b9` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.26, 2,610,768 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 0.9'un altında bir yük için 35 beklemeden 7'si ona ulaştı ve 28'i 60 s sonra (biri 300 s sonra) 1.1 ila 3.9'luk bir yükte ölçtü; bir çalıştırma sırasında başka süreçler 0.05 ila 0.38 işlemci kullandı. Yaklaşık 04:05'ten 05:30'a kadar AIDE'nin günlük denetimi diski okudu |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Aşamalar, içinde hiçbir şeyin düzenlenmediği kendi çalışma ağacında çalıştı ve çalıştıkları sürece
geliştirici hiçbir şey derlemedi ve test etmedi. Oturumun arka plan sınırı, geçişi `playground`
aşamasının ikinci çalıştırmasında sonlandırdı; ardından `playground` ve `crates` yeniden tam olarak
çalıştı. Ham çıktı ve rapor `research/2026-12-21-0.1.27/measurement/` içindedir.

### 0.1.27'de istekler

Program başına sırayla benchmark'ın üç çalıştırması, kütüphane her çalıştırmadan önce sayfa
önbelleğinden atıldı. Üç çalıştırmanın en düşük ve en yüksek medyanı ve p95 değeri, milisaniye.

| Ölçüm | Örnek sayısı | 0.1.26 medyan | 0.1.26 p95 | 0.1.27 medyan | 0.1.27 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| süreç başlangıcından portun açılmasına kadar | 20 | 6.925 ila 7.208 | 7.519 ila 8.069 | 6.966 ila 7.364 | 8.395 ila 10.255 |
| yeni bir sürecin ilk isteği | 20 | 36.594 ila 49.597 | 52.487 ila 54.824 | 36.341 ila 43.904 | 49.786 ila 51.099 |
| yeniden kullanılan bir sürümde istek, 7 satır | 5,000 | 0.172 ila 0.198 | 0.215 ila 0.239 | 0.145 ila 0.172 | 0.180 ila 0.231 |
| düzenlemeden sonraki istek, 7 satır | 300 | 6.515 ila 6.869 | 7.788 ila 9.141 | 6.123 ila 6.320 | 7.809 ila 9.359 |
| düzenlemeden sonraki istek, 59 satır | 300 | 8.260 ila 8.534 | 9.269 ila 11.615 | 7.840 ila 8.038 | 10.693 ila 11.474 |
| düzenlemeden sonraki istek, tip hatası | 300 | 10.481 ila 10.551 | 11.343 ila 16.096 | 10.406 ila 10.570 | 11.456 ila 12.423 |
| düzenlemeden sonraki istek, 196 satır | 300 | 36.825 ila 37.214 | 43.351 ila 48.528 | 35.560 ila 35.962 | 45.387 ila 47.603 |
| bir modülün düzenlenmesinden sonraki istek, 101 satır | 300 | 25.541 ila 25.787 | 28.147 ila 32.438 | 24.710 ila 24.836 | 32.867 ila 34.833 |
| `fib(27)` isteği, yorumlanmış | 30 | 31.136 ila 31.843 | 33.251 ila 33.888 | 31.236 ila 31.431 | 32.310 ila 47.791 |
| adım sınırının durdurduğu istek | 10 | 476.739 ila 481.643 | 485.687 ila 498.060 | 475.698 ila 479.679 | 486.841 ila 503.020 |
| bir kaydı saklayan form (`sync_all`) | 300 | 67.069 ila 67.081 | 77.843 ila 78.173 | 67.058 ila 167.697 | 78.216 ila 201.163 |
| zaten saklanmış bir kayıt için form | 300 | 0.413 ila 0.428 | 0.749 ila 0.764 | 0.393 ila 0.429 | 0.556 ila 0.754 |

- **Bir düzenlemeden sonraki istek medyanda 0.4 ila 1.3 ms daha hızlıdır,** erken yanıtın adımı: 7
  satır için 6.515 ila 6.869 ms, 6.123 ila 6.320 ms oldu ve 196 satır için 36.825 ila 37.214 ms,
  35.560 ila 35.962 ms oldu. p95 yaklaşık aynıdır; 101 satırlık modül için daha yüksektir (28.147
  ila 32.438 ms'nin yanında 32.867 ila 34.833).
- **Bir kaydı saklayan form** 0.1.27'nin bir çalıştırmasında medyanda 167.7 ms, diğerlerinde 67 ms
  sürdü; dönen diskte `sync_all` bekler ve 0.1.26, AIDE o diski okurken, kütüphanenin yeniden
  yazıldığı çalıştırmalarında (`older_written`) medyanda 111 ila 134 ms sürdü. Daha fazla
  incelenmedi: bu sürümün hiçbir şeyi bir formun deposuna dokunmaz.
- Her iki programın her çalıştırmasında yeni bir sürecin bir ilk isteği, önceki sürümlerde olduğu
  gibi, 964 ila 1,034 ms sürdü.
- Boş bir önbellek klasörüyle ilk başlatma 0.1.27 ile 14.71 ila 15.48 s, 0.1.26 ile 14.77 ila 15.26
  s sürdü, her biri sırayla üç başlatma, 1.9 ila 4.0'lık bir yükte; ikisinde de önbellek klasöründe
  104,914,179 bayt. Temiz bir hedef klasöründen bir release derlemesi 2.7'lik bir yükte 14.64 s
  sürdü.

### 0.1.27'de dayanıklılık, çok sayfa ve uzun çalıştırma

- **`endurance`, üç çalıştırma:** 196 satırlık bir hazırlık, sakin bir makinede bir istemciyle
  medyanda 35.3 ila 35.7 ms, dört sayfada dört istemciyle 35.6 ila 35.8 ms ve her işlemci meşgulken
  98.3 ila 100.7 ms sürer.
- **Her biri bir kez istenen ve iki kez düzenlenen 24 sayfa, arayüzle:** sunucu sonunda, aynı
  çalıştırmada 0.1.26'nın 82.7 MiB tuttuğu yerde 43.4 MiB anonim bellek tutar; analiz süreci 136.3
  MiB'nin yanında 132.7 MiB. İlk geçiş sırasında sunucu, 0.1.26'nın 3.0 MiB büyüdüğü yerde sayfa
  başına 1.3 MiB büyür.
- **Uzun çalıştırma, dört sayfada dört istemci,** 0.1.27 ile 100,000 ve 0.1.26 ile 20,000 hazırlık
  boyunca: 20,000'den sonra analiz süreçleri birlikte, 0.1.26'nın 279.0 MiB tuttuğu yerde 322.1 MiB
  anonim bellek, sunucu ise 45.9 MiB'nin yanında 51.5 MiB tutar. 100,000 boyunca toplam, her
  seferinde tek bir süreçte, kısmen yeniden düşen yaklaşık 19 MiB'lık adımlarla 277.4 ile 387.8 MiB
  arasında gezinir ve 385.1 MiB'de biter; 0.1.0 bu türden kendi çalıştırmasında 312.7 ile 360.0 MiB
  arasında gezinmişti. 0.1.27'nin 20,000'den sonra neden daha yüksek olduğu bulunamadı. Bir istemci
  ve bir sayfayla (`endurance`) analiz süreci 1,000'inci hazırlıktan 3,000'inci hazırlığa kadar 61.6
  ila 62.3 MiB tutar ve üç çalıştırmanın birinde bundan sonra yaklaşık 20 MiB'lık böyle bir adım
  atar.

### 0.1.27'de aynı çağrı dört yoldan

Yalnızca 0.1.27 ile `interface` aşamasının üç çalıştırması. HTTP API üzerinden bir değişiklikten
sonraki ilk istek, ilk çalıştırmada 8 satır için medyanda 6.810 ms, 196 satır için 37.131 ms sürer;
0.1.26'nın geçişi, başka bir günde ölçülen üç çalıştırmada 7.237 ila 7.622 ms ve 37.044 ila 37.541
ms bulmuştu. Üç çalıştırmanın tümü ve her yolun süreleri `research/2026-12-21-0.1.27/measurement/`
içindedir.

### 0.1.27'de playground ve bir crate'li bir proje

- **Playground, 15 oturumluk üç çalıştırma:** bir kaydetmeden önizlemenin onu göstermesine kadar
  medyanda 22.7 ila 22.9 ms sürer, `serve` üzerinden aynı sayfa için 22.7 ila 22.9 ms'nin yanında;
  bir oturumun iki süreci ilk önizlemeden sonra 130.6 ila 130.7 MiB tutar.
- **Bir crate'li bir proje, üç çalıştırma:** ilk başlatma bağımlılıkları 459 ila 530 ms'de hazırlar,
  sonraki başlatmalar medyanda 109 ila 111 ms'de; sayfanın bir değişikliğinden sonraki istek
  medyanda 6.81 ila 6.89 ms, `Cargo.toml` değişikliğinden sonra 115.7 ila 116.6 ms sürer.

### 0.1.27'de bir Mac'te

"Rusterpret Debugger" ajanı, Apple M5 Max'li bir MacBook'ta (macOS 27.3), crates.io'dan kurulduğu
haliyle 0.1.26'ya karşı sırayla, programı yayımlanandan yalnızca incelemenin iki düzeltmesiyle
ayrılan `6992aa6` adayını bu bölümün betikleriyle ölçtü (`research/2026-12-21-0.1.27/mac-6992aa6/`).
ms cinsinden medyan ve p95, 0.1.26 → 0.1.27:

| Ölçüm | İstek | Medyan | p95 |
| --- | ---: | ---: | ---: |
| 8 satır, duraklamasız | 1,800 | 2.435 → 2.322 | 3.043 → 2.496 |
| 190 satır, duraklamasız | 1,800 | 4.930 → 4.799 | 5.232 → 5.589 |
| 8 satır, 0.2 s duraklama | 600 | 13.446 → 12.835 | 15.330 → 14.610 |
| 190 satır, 0.2 s duraklama | 600 | 19.334 → 18.527 | 21.223 → 20.260 |
| 8 satır, 1 s duraklama | 240 | 14.582 → 13.912 | 15.803 → 15.232 |
| 190 satır, 1 s duraklama | 240 | 20.329 → 19.420 | 21.880 → 20.812 |
| yeni bir sayfanın ilk isteği | 240 | 8.055 → 6.676 | 9.437 → 7.903 |
| sırayla 24 sayfa | 3,000 | 8.540 → 7.069 | 9.057 → 7.698 |

Medyan her yerde daha düşüktür; p95 biri dışında her satırda daha düşüktür: duraklamasız 190 satır,
5.232 → 5.589 ms. 24 sayfanın 1,000 değişikliğinden sonra sunucunun yerleşik belleği 0.1.26 ile 86.0
ila 87.2 MiB, 0.1.27 ile 34.8 ila 34.9 MiB idi, her biri üç çalıştırma; macOS anonim bellek vermez.

### Sırayla bir kaydetmeden sonraki istek, 0.1.26 ve 0.1.27

`measure.py` betiğinin bir aşaması değildir: `research/2026-12-21-0.1.27/early/` içindeki
`turn27.py` betiği programları aynı portta birbiri ardına, her turda değişen bir sırayla başlatır,
HTTP API üzerinden bir sayfa kaydeder ve ondan sonraki isteğin süresini ölçer; her yanıt durumu ve
`fresh` için denetlenir. Sayfalar 8 ve 190 satırlıktır. Her kaydetmeden önceki bir duraklama, bir
geliştirici okurken olduğu gibi işlemcinin saat hızını düşürmesine izin verir. Bütün turlar
birleştirilerek, milisaniye, kendi commit'inden derlendiği haliyle 0.1.26, her adımın programının
yanında.

Sökümden önceki yanıt (0.1.26'nın yanında `fe70317`), 21 Aralık 01:00 ile 01:29 arası, yük 0.06 ila
2.25:

| Duraklama | Sayfa | İstek | Medyan | p95 | p99 |
| --- | --- | ---: | ---: | ---: | ---: |
| yok | 8 satır | 1,800 | 6.579 → 6.053 | 7.379 → 7.071 | 9.314 → 8.922 |
| yok | 190 satır | 1,800 | 11.024 → 10.181 | 11.856 → 10.971 | 15.321 → 14.511 |
| 0.2 s | 8 satır | 600 | 8.820 → 7.339 | 12.461 → 9.980 | 13.404 → 10.832 |
| 0.2 s | 190 satır | 600 | 12.858 → 11.277 | 19.063 → 12.692 | 19.711 → 16.066 |
| 1 s | 8 satır | 240 | 8.791 → 7.936 | 12.032 → 10.344 | 13.037 → 11.632 |
| 1 s | 190 satır | 240 | 13.068 → 11.804 | 19.211 → 13.274 | 19.677 → 16.291 |

Analiz süreci başına bir kez tutulan tohum (sökümden önceki yanıtı içeren `6480c9c` yanında
`5ec3c32`), 21 Aralık 02:13 ile 02:27 arası, yük 0.05 ila 2.3:

| Ölçüm | İstek | Medyan | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| 8 satırlık bir sayfa, duraklamasız | 1,800 | 6.140 → 6.143 | 7.295 → 6.880 | 9.367 → 8.908 |
| 190 satırlık bir sayfa, duraklamasız | 1,800 | 10.324 → 10.305 | 11.238 → 11.048 | 14.860 → 14.903 |
| 8 satırlık bir sayfa, 0.2 s duraklama | 600 | 7.929 → 7.794 | 10.714 → 9.753 | 11.703 → 11.461 |
| 190 satırlık bir sayfa, 0.2 s duraklama | 600 | 11.843 → 11.714 | 13.259 → 13.775 | 15.956 → 16.788 |
| yeni bir sayfanın ilk isteği | 240 | 18.965 → 15.102 | 22.529 → 17.416 | 28.725 → 19.949 |

Sırayla kaydedilen 24 sayfayla, program başına 1,000 hazırlıklık üç çalıştırma, 250'lik bir bloğun
medyanı 16.9 ila 17.9 ms'den 13.3 ila 15.3 ms'ye, p95 değeri 19.7 ila 20.5 ms'den 16.1 ila 17.4
ms'ye düştü: 0.1.26'ya kadar bu hazırlıkların her biri tohumu yeniden gönderiyordu, çünkü bir analiz
süreci 16 sayfanın stokunu tutar.

Görülen ve açıklanamayanlar:

- Tohumlu programın bir isteği 315 ms, bir başkası 34 ms sürdü, duraklamasız 8 satırlık sayfa için,
  1,800'ün 2'si; diğer programın oradaki en yükseği 10.7 ms idi. Altı çalıştırmanın 3,600 isteğinde
  daha hiçbiri 20 ms'den fazla sürmedi ve sunucunun günlüğü ne bir yeniden başlatma ne de yeniden
  istenen bir sayfa gösteriyor. Gözlemlendi, yinelenemedi.
- Erken yanıtın laboratuvar biçiminin bir isteği 110 ms sürdü, 1,800'ün 1'i.
- Sökümden önceki yanıtla, duraklamasız 190 satırlık sayfanın p95 değeri, bütün turlar üzerinden
  daha düşük olsa da, 300 kaydetmelik 16 turun 6'sında 0.1.26'nınkinden daha yüksekti, en fazla 12.7
  ms'nin yanında 14.9 ms'ye kadar. Analiz sürecindeki işaretler, her biri yaklaşık 4.5 ms süren ve
  çoğu zaman art arda gelen yavaş istekleri analizin kendisine yerleştirir: iş parçacığı işlemcide o
  kadar daha uzun çalışır, bir işlemciyi daha uzun beklemez, aynı sayıda sayfa hatası yaşar ve
  bellek ayırıcının aynı arenalarını kullanır. Çekirdeği analizin başından sonuna kadar 4.3 GHz
  yerine 2.2 ila 2.4 GHz'de çalışır (`schedutil` governor'ı). Erken yanıtın bunu neden daha sık
  yaptığı bulunamadı.

### 0.1.27'de bitmeyen bir sökümden sonra

Bir kapı, analiz sürecini bir sayfaya verdiği yanıttan sonra tutar, böylece sökümü hiç bitmez;
ardından başka bir sayfa istenir. `6992aa6` release derlemesiyle on çalıştırma, yük 4.0 ila 4.1:
diğer sayfa 1,039 ila 1,056 ms sonra, medyan 1,045.7 ms, doğru sonuçla 200 yanıtını verir; bu, bir
saniyelik sınır ve yeni bir analiz sürecidir, ve sunucunun çıktısı sökümü adlandırır. Önce istenen
sayfa bundan sonra 0.6 ila 1.0 ms'de yanıt verir.

### 0.1.27'de çok sayfayla bellek

`research/2026-12-21-0.1.27/memory/` içindeki `memory27.py` sayfaları HTTP API üzerinden sırayla
kaydeder ve ister, her bloktan sonra sunucunun ve analiz sürecinin `/proc/<pid>/status` dosyasını
okur.

- **Analiz süreci büyümez.** 0.1.26 ile 3,000 kez kaydedilen bir sayfa: 250'nci hazırlıktan
  3,000'inci hazırlığa kadar 121.7 MiB yerleşik ve 55.7 MiB anonim. Sırayla 24 sayfa: 134.6 ila
  135.3 MiB yerleşik, 73.7 ila 74.3 MiB anonim. Çok sayıda hazırlıktan sonra ilkinden sonrakine göre
  yaklaşık 11 MiB daha fazla ve stokunu tuttuğu sayfa başına yaklaşık 1.7 MiB tutar.
- **Sunucu 0.1.26'ya kadar sayfa başına yaklaşık 2.2 MiB tutuyordu,** her sayfa için kopyalanan
  tohum: ilk sayfadan önce 4.4 MiB anonim ve bir kez istenen 24 sayfadan sonra 57.2 MiB; 1,000 kez
  kaydedilen 24 sayfayla, altı çalıştırmada 60.4 ila 110.0 MiB anonim (86 ila 136 MiB yerleşik).
  Analiz süreci başına bir kez tutulan tohumla: altı çalıştırmada 9.8 ila 13.0 MiB anonim (35 ila 39
  MiB yerleşik).
- **24 sayfayla analiz süreci, program başına altı çalıştırma, anonim:** değişiklik olmadan 70.9 ila
  80.4 MiB ve değişiklikle 68.6 ila 94.7 MiB. Aralıklar örtüşür, yeni programın daha yüksek
  değerleri ilk üç çalıştırmada, daha düşükleri son üç çalıştırmada geldi; nedeni aranmamış,
  çalıştırmalar arasında bir dağılım.

### 0.1.27'de ölçülen ve dışarıda bırakılanlar

Bunların her biri, herhangi biri programa yerleştirilmeden önce ölçüldü ve hiçbiri 0.1.27'de
değildir; ham çıktı `research/2026-12-21-0.1.27/` içindedir.

- **Sırayla 0.1.25 ve 0.1.26** (`first/`): bir kaydetmeden sonraki istek, turların dağılımının
  içinde, yaklaşık 0.1 ms farklıdır. 0.1.26 bölümü, `Cargo.toml` değişikliğinden sonraki üç yavaş
  hazırlık için "0.1.25'in on başlatması arasında böyle bir başlatma yoktur" diyordu. Sırayla
  ölçüldüğünde iki sürümde de böyle başlatmalar var; makineye aittirler. O cümle, on başlatmadan
  herhangi bir sonuç çıkarmakla yanılıyordu.
- **Analiz başına tek bir kanonik yol ve bir crate'in yükleyicisinde hiç işaret olmaması**
  (`arms/`): sırayla bir ölçümün gösterdiği bir kazanç yok.
- **Bir laboratuvar kopyasında jemalloc** (`allocator/`): Rusterpret'ın içindeki bir crate'in
  derleyicisi `strsim` için gerçeği kadar hızlı ve `base64` için oraya giden yolun yarısında, bir
  crate'le ilk başlatma 6 ila 9 ms daha hızlı, 24 sayfadan sonra analiz süreci yüzde 47 daha az
  anonim bellekle (136.3 MiB'nin yanında 72.6), ve bir kaydetmeden sonraki istek 1.5 ila 1.8 ms,
  değişmemiş bir istek 0.05 ila 0.12 ms daha yavaş. Alınmadı: bir kaydetmeden sonraki istek, bir
  geliştiricinin yinelediği adımdır ve C koduyla bir bağımlılık olurdu.
- **`base64` ile ilk başlatma 0.1.25'in 12 ila 15 ms üstünde kalır,** bir crate'i Rusterpret'ın
  kendine ait bir sürecinde derlemenin bedeli, 0.1.26 için ölçüldü.
- **Bir hazırlığın aşamaları** (`phases/`), bir laboratuvar kopyasındaki işaretlerden, 196 hazırlık:
  8 satırlık bir sayfa için derleyicinin içinde 5.7 ms; bunun yüzde 46'sını standart kütüphanenin
  meta verilerinin yüklenmesiyle birlikte genişletme ve ad çözümleme, yüzde 24'ünü analiz, yüzde
  12'sini ayrıştırıcı, yüzde 10'unu söküm ve yüzde 6'sını Rusterpret'ın çevirisi alır; 190 satır
  için 10.2 ms, bunların birincisi, ikincisi ve dördüncüsü için yüzde 28, 37 ve 9, çeviri için yüzde
  13. Bir hazırlığın yaklaşık 3.9 ms'si sayfaya bağlı değildir.
- **glibc'nin bellek ayırıcısının ayarları** (`memory/tunables.txt`), sırayla üç tur: `arena_max=1`
  analiz sürecinde 15 MiB tasarruf sağlar ve 24 sayfayla bir kaydetmeden sonra 3.5 ila 4.5 ms'ye mal
  olur, 128 KiB'lık bir `trim_threshold` 1 ila 1.5 ms karşılığında yaklaşık 10 MiB tasarruf sağlar,
  ikisi birlikte 6 ms karşılığında 21 MiB.
- **Belirli sayıda analizden sonra yeni bir analiz süreci** kurulmadı: geri verilecek bir büyüme yok
  ve ondan sonraki istek soğuk bir istek olurdu, 6.5 ms yerine 33 ila 36 ms.

## 0.1.26

2026-12-20'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.25 ile aynı toolchain'le ölçüldü.
Değişen, programlar için arayüzü açık bir sunucuyla ilgilidir: bir crate'i Rusterpret kendisi,
kendine ait bir süreçte derler, analizin yükleyicisi mutlak bir yolu biçiminden reddeder ve bir
çalıştırmanın metni artık değiştirilmez. Arayüz olmadan bir istek eskisi gibi aynı yolu izler.
Ölçülenler: `measure.py` betiğinin arayüzün arkasındaki analize dokunan iki aşaması, crates.io'dan
kurulduğu haliyle 0.1.25 ile sırayla `pages` ve yalnızca 0.1.26 ile `interface`, ayrıca iki
programla sırayla arayüzün arkasında bağımlılıkların hazırlanması.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,610,600 baytlık ikili dosya, programı `5d5ea17` commit'ininki olan `611725d` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.25, 2,595,656 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | 2026-12-20'de 21:32 ile 21:45 arasında tek geçiş. `pages` aşaması 2.9 ila 3.5'lik bir yükte çalıştı; `interface` aşamasının her çalıştırması 0.9'un altında bir yük bekledi, üçü de buna ulaştı, ilki 95 s sonra, ve bu sırada başka süreçler 0.06 ila 0.10 işlemci kullandı; crate'li başlatmalar 2.6 ila 2.8'lik bir yükte çalıştı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her aşama `611725d` commit'i üzerinde, içinde hiçbir şeyin düzenlenmediği kendi çalışma ağacından
ölçüldü ve çalıştığı sürece geliştirici hiçbir şey derlemedi ve test etmedi. Benchmark ile
`written`, `older_written`, `reread`, `starts`, `pause`, `long`, `endurance`, `playground` ve
`install` aşamaları çalıştırılmadı. Ham çıktı `research/2026-12-20-0.1.26/measurement/` içindedir.

### 0.1.26'da aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.26 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi. Aşağıdaki 0.1.25 tablosu, üç buçuk saat önceki kendi geçişinden gelir, bu
yüzden ikisi sırayla yapılmış bir karşılaştırma değildir.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.316 ila 0.365 | 0.398 ila 0.418 | 0.891 ila 0.923 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.409 ila 0.422 | 0.445 ila 0.482 | 0.681 ila 0.756 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.438 ila 0.444 | 0.470 ila 0.512 | 0.694 ila 0.818 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.102 ila 0.114 | 0.116 ila 0.212 | 0.144 ila 1.554 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.554 ila 0.556 | 0.607 ila 0.624 | 1.090 ila 1.243 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.612 ila 0.616 | 0.682 ila 0.716 | 1.068 ila 1.409 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.638 ila 0.645 | 0.731 ila 0.737 | 1.131 ila 1.392 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.286 ila 0.296 | 0.296 ila 0.582 | 0.416 ila 0.662 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.295 ila 7.559 | 0.105 ila 0.143 | 0.231 ila 90.770 | 7.180 ila 7.397 |
| HTTP API | `/small` | 7.758 ila 9.047 | 0.500 ila 0.670 | 0.675 ila 1043.947 | 7.237 ila 7.622 |
| HTTP üzerinden MCP | `/small` | 7.879 ila 7.975 | 0.536 ila 0.563 | 0.830 ila 0.879 | 7.327 ila 7.411 |
| Standart girdi üzerinden MCP | `/small` | 7.030 ila 7.106 | 0.114 ila 0.130 | 23.166 ila 37.976 | 6.905 ila 6.973 |
| Tarayıcı | `/large` | 37.405 ila 37.878 | 0.221 ila 0.227 | 0.291 ila 0.955 | 37.172 ila 37.662 |
| HTTP API | `/large` | 37.883 ila 38.357 | 0.807 ila 0.817 | 1.145 ila 8.611 | 37.044 ila 37.541 |
| HTTP üzerinden MCP | `/large` | 38.032 ila 38.377 | 0.828 ila 0.861 | 1.122 ila 38.420 | 37.209 ila 37.500 |
| Standart girdi üzerinden MCP | `/large` | 37.151 ila 37.576 | 0.238 ila 0.240 | 0.356 ila 83.018 | 36.861 ila 37.308 |

0.1.25'in geçişinin yanında, HTTP API üzerinden bir kaydetmeden sonraki istek, 8 satırlık sayfada o
geçişin 7.078 ila 7.168 ms bulduğu yerde 7.237 ila 7.622 ms, 196 satırlık sayfada 36.717 ila 37.361
ms bulduğu yerde 37.044 ila 37.541 ms sürer; her yolun en düşük medyanı 0.16 ila 0.65 ms daha
yüksektir. Ölçümün sayfası hiçbir dosyayı içine almaz, bu yüzden bir hazırlama yeni koddan 0.1.25'in
çalıştırdığından başka bir şey çalıştırmaz; farkın programdan mı yoksa geçişler arasındaki
saatlerden mi geldiği ölçülmedi, ve HTTP API üzerinden bir kaydetme bir çalıştırmada 1,044 ms sürdü.
Sırayla yapılan bir karşılaştırma 0.1.27'ye aittir.

### 0.1.26'da arayüzün arkasında bir crate'li bir proje

Sunucunun günlüğe yazdığı haliyle, arayüzün arkasında bağımlılıkların hazırlanması: `strsim` 0.11.1
(1,311 satır) kullanan bir proje ve varsayılan özellikleri olmadan `base64` 0.22.1 (21 dosyada 6,967
satır, testleri de dahil) kullanan bir proje için, her biri bir dizin kaynağından,
`measurement/crates26.sh` ile: program ve proje başına sırayla beş başlatma, her biri hazırlanmış
standart kütüphaneyle ve projeden hiçbir şey derlenmemişken, başlatmadan sonra da `Cargo.toml`
dosyasında üç değişiklik, her birinin ardından bir istek. 0.1.25'te crate'i gerçek derleyici derler,
0.1.26'da Rusterpret kendine ait bir süreçte. Milisaniye cinsinden, beş başlatmanın ve on beş
değişikliğin en düşüğü ve en yükseği.

| Proje | Program | İlk başlatma | `Cargo.toml` değişikliğinden sonra |
| --- | --- | ---: | ---: |
| `strsim` | 0.1.25 | 237 ila 266 | 98 ila 103 |
| `strsim` | 0.1.26 | 246 ila 257 | 98 ila 432 |
| `base64` | 0.1.25 | 252 ila 273 | 100 ila 107 |
| `base64` | 0.1.26 | 264 ila 288 | 100 ila 163 |

0.1.26 ile on beş değişikliğin on ikisi her projede 98 ila 105 ms sürer; her projenin bir
başlatmasında art arda üç değişiklik 135, 432 ve 172 ms ile 130, 163 ve 133 ms sürer. Bu iki
başlatmayı neyin bozduğu bulunamadı; 0.1.25'in on başlatması arasında böyle bir başlatma yoktur. İlk
başlatma `strsim` için beşinin dağılımı içindedir, `base64` için iki uçta da 12 ila 15 ms daha
yüksektir.

### 0.1.26'da arayüzün arkasında `HOME` soran bir crate

0.1.24'ün ölçümü, `research/2026-12-20-0.1.24/cascade.sh`: `option_env!("HOME")` soran bir crate'in
üstünde 1,311 satırlık bir crate, arayüzle sekiz ve arayüz olmadan sekiz başlatma, önce kurulduğu
haliyle 0.1.25 ile, sonra 0.1.26 ile. Tek geçiş.

| Program | Mod | İlk başlatma | Ondan sonraki yedi başlatma |
| --- | --- | ---: | ---: |
| 0.1.25 | arayüzle | 273 | 195 ila 416 |
| 0.1.25 | arayüz olmadan, arayüzlü başlatmalardan sonra | 268 | 99 ila 103 |
| 0.1.26 | arayüzle | 277 | 99 ila 114 |
| 0.1.26 | arayüz olmadan, arayüzlü başlatmalardan sonra | 270 | 101 ila 102 |

0.1.26 ile arayüzün arkasında ilk başlatmadan sonra hiçbir şey yeniden derlenmez.

### 0.1.26'da 24 sayfayla bellek

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma, arayüz açıkken. 0.1.25 standart kütüphanesini bu geçişte henüz hazırlamıştı, 0.1.26'nın
kütüphanesi ise önceden hazırlanmıştı; bu yüzden 0.1.25'in analiz süreci daha yüksekten başlar.

| Okuma anı | 0.1.25, sunucu | 0.1.26, sunucu | 0.1.25, analiz süreci | 0.1.26, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 51.2 MiB | 27.2 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.4 MiB | 76.4 MiB | 115.4 MiB | 127.0 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.5 MiB | 82.5 MiB | 133.4 MiB | 133.0 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.7 MiB | 82.7 MiB | 137.4 MiB | 133.8 MiB |

## 0.1.25

2026-12-20'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.24 ile aynı toolchain'le ölçüldü.
Değişen yalnızca programlar için arayüzü açık bir sunucuyla ilgilidir: analizin yükleyicisi
reddedilen bir dosyaya bir kaynak metniyle yanıt verir, analiz süreci önbelleğin boş bir klasöründe
çalışır ve bu klasörü her hazırlamadan önce denetler, bir tanılamanın yeri de adından oluşturulur.
Arayüz olmadan bir istek eskisi gibi aynı yolu izler. Bu yüzden `measure.py` betiğinin yalnızca
arayüzün arkasındaki analize dokunan iki aşaması çalıştı: crates.io'dan kurulduğu haliyle 0.1.24 ile
sırayla `pages` ve 0.1.24'teki gibi yalnızca 0.1.25 ile `interface`.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,595,336 baytlık ikili dosya, programı `60769f1` commit'ininki olan `55f4e1f` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.24, 2,592,232 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py` ile 2026-12-20'de 18:05 ile 18:14 arasında tek geçiş. `pages` aşaması hiçbir şey beklemez ve makinede başka ajanlar derleme yaparken 5.8 ila 6.4'lük bir yükte çalıştı; `interface` aşamasının her çalıştırması 0.9'un altında bir yük bekledi, üçü de buna ulaştı, ilki 260 s sonra, ve bu sırada başka süreçler 0.11 ila 0.17 işlemci kullandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her aşama, deponun `measure.py` betiğiyle `55f4e1f` commit'i üzerinde, içinde hiçbir şeyin
düzenlenmediği kendi çalışma ağacından ölçüldü ve çalıştığı sürece geliştirici hiçbir şey derlemedi
ve test etmedi. Benchmark ile `written`, `older_written`, `reread`, `starts`, `pause`, `long`,
`endurance`, `playground` ve `install` aşamaları çalıştırılmadı: hiçbiri değişen koda, `interface`
aşamasının ölçtüğü arayüz arkasındaki analiz dışında bir yoldan ulaşmaz. Ham çıktı
`research/2026-12-20-0.1.25/measurement/` içindedir.

### 0.1.25'te aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.25 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi. Aşağıdaki 0.1.24 tablosu, üç saat önceki kendi geçişinden gelir, bu yüzden
ikisi sırayla yapılmış bir karşılaştırma değildir.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.319 ila 0.366 | 0.369 ila 0.405 | 0.694 ila 0.875 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.383 ila 0.421 | 0.414 ila 0.477 | 0.690 ila 0.738 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.437 ila 0.446 | 0.470 ila 0.530 | 0.684 ila 0.872 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.115 ila 0.119 | 0.193 ila 0.207 | 0.253 ila 0.268 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.559 ila 0.570 | 0.602 ila 0.637 | 1.093 ila 1.217 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.616 ila 0.620 | 0.706 ila 0.725 | 1.155 ila 1.366 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.641 ila 0.646 | 0.730 ila 0.752 | 1.161 ila 1.300 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.290 ila 0.301 | 0.562 ila 0.651 | 0.647 ila 0.740 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.090 ila 7.340 | 0.097 ila 0.141 | 72.076 ila 241.385 | 6.983 ila 7.194 |
| HTTP API | `/small` | 7.563 ila 7.711 | 0.477 ila 0.543 | 0.701 ila 120.320 | 7.078 ila 7.168 |
| HTTP üzerinden MCP | `/small` | 7.711 ila 7.767 | 0.532 ila 0.574 | 83.293 ila 141.677 | 7.147 ila 7.196 |
| Standart girdi üzerinden MCP | `/small` | 6.832 ila 6.929 | 0.116 ila 0.129 | 0.274 ila 20.120 | 6.697 ila 6.778 |
| Tarayıcı | `/large` | 37.003 ila 38.072 | 0.224 ila 0.227 | 0.288 ila 0.923 | 36.791 ila 37.858 |
| HTTP API | `/large` | 37.564 ila 38.215 | 0.810 ila 0.821 | 1.090 ila 1.105 | 36.717 ila 37.361 |
| HTTP üzerinden MCP | `/large` | 37.390 ila 37.953 | 0.852 ila 0.861 | 1.154 ila 288.413 | 36.555 ila 37.157 |
| Standart girdi üzerinden MCP | `/large` | 36.499 ila 36.660 | 0.236 ila 0.262 | 0.375 ila 0.895 | 36.230 ila 36.432 |

0.1.24'ün geçişinin yanında, HTTP API üzerinden 8 satırlık sayfanın kaydedilmesinden sonraki istek,
o geçişin 7.005 ila 7.103 ms bulduğu yerde 7.078 ila 7.168 ms, 196 satırlık sayfanınki 36.090 ila
36.628 ms bulduğu yerde 36.717 ila 37.361 ms sürer; standart girdi üzerinden 37.389 ila 39.914 ms
bulduğu yerde 36.230 ila 36.432 ms. Bir hazırlamanın yeni işi, bir klasör değişikliği ve boş bir
klasöre bir bakıştır. Farkların bundan mı yoksa geçişler arasındaki saatlerden mi geldiği ölçülmedi;
sırayla yapılan bir karşılaştırma 0.1.27'ye aittir.

### 0.1.25'te 24 sayfayla bellek

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma, arayüz açıkken. 0.1.24 standart kütüphanesini bu geçişte henüz hazırlamıştı, 0.1.25'in
kütüphanesi ise önceden hazırlanmıştı; bu yüzden 0.1.24'ün analiz süreci daha yüksekten başlar.

| Okuma anı | 0.1.24, sunucu | 0.1.25, sunucu | 0.1.24, analiz süreci | 0.1.25, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 51.0 MiB | 27.2 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.4 MiB | 76.4 MiB | 126.2 MiB | 125.1 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.5 MiB | 82.5 MiB | 130.6 MiB | 130.2 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.7 MiB | 82.7 MiB | 134.4 MiB | 136.3 MiB |

## 0.1.24

2026-12-20'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.23 ile aynı toolchain'le ölçüldü.
Değişen, programlar için arayüzü açık bir sunucuyla ilgilidir: orada analiz, sunulan klasörün
dışındaki bir yer için bir yer tutucu yazar, bir crate başka argümanlarla ve boşaltılmış bir ortamla
kendine ait bir cargo klasörüne derlenir ve bir tanılamanın metni yolların değiştirilmesinden geçer.
Arayüz olmadan bir istek eskisi gibi aynı yolu izler. 0.1.24, crates.io'dan kurulduğu haliyle 0.1.23
ile karşılaştırılır; `measure.py` iki programı da çalıştırdığı benchmark'ta ve `pause` ile `pages`
aşamalarında sırayla, crate'i yeniden derlenen bir projenin başlatılmasında da `cascade.sh` ile.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,592,016 baytlık ikili dosya, `d25421b` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.23, 2,528,664 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py` ile 2026-12-20'da 13:56 ile 14:49 arasında tek geçiş; eşik 0.9 yerine 2.0, çünkü başka bir kullanıcının bir süreci bütün süre boyunca bir işlemciyi tuttu. 30 beklemenin tümü eşiğe ulaştı, en uzunu 100 saniye sonra |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her aşama, deponun `measure.py` betiğiyle `d25421b` commit'i üzerinde, içinde hiçbir şeyin
düzenlenmediği kendi çalışma ağacından ölçüldü ve çalıştığı sürece geliştirici hiçbir şey derlemedi
ve test etmedi; sonraki commit'ler yalnızca belgeleri ve kayıtları değiştirir. Her tablo, bir sütun
başka türlü söylemedikçe milisaniye cinsinden, üç çalıştırmanın en düşük ve en yüksek değerini
verir; çalıştırma başına bir değer içeren tek seferlik kurulum tablosu, satır başına 15 başlatma
içeren `pause` aşamasının tablosu ve sürüm başına bir çalıştırma içeren 24 sayfalı tablo dışında.
Hazırlanan kütüphaneler benchmark'ın her çalıştırmasından önce sayfa önbelleğinden atıldı.
`written`, `older_written`, `reread`, `starts`, `long` ve `endurance` aşamaları çalıştırılmadı. İlk
geçiş, ilk çalıştırmasından önce durduruldu: yeni program hâlâ 0.1.23 numarasını taşıyordu ve
eskisinin önbellek klasörünü paylaşacaktı. Ham çıktı `research/2026-12-20-0.1.24/measurement/`
içindedir.

### 0.1.24'da istekler

`tests/acceptance.rs` benchmark'ı, sırayla 0.1.23'e karşı üç ve 0.1.24'e karşı üç çalıştırma. Başka
bir kullanıcının süreci tüm geçiş boyunca bir işlemciyi meşgul tuttu, iki program için de aynı
biçimde. Benchmark arayüz olmadan sunar. İki programın, çalıştırmalarının yayılımının ötesinde
ayrıldığı yerde 0.1.24'ün değişiklik günlüğü satırı adlandırır.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.23 medyan | 0.1.23 p95 | 0.1.24 medyan | 0.1.24 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 7.067 ila 7.558 | 9.100 ila 10.398 | 6.924 ila 7.322 | 7.508 ila 10.134 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 36.240 ila 37.085 | 47.019 ila 47.647 | 37.057 ila 37.984 | 49.461 ila 54.439 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.164 ila 0.203 | 0.219 ila 0.248 | 0.153 ila 0.203 | 0.199 ila 0.227 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.550 ila 6.671 | 7.469 ila 9.024 | 6.484 ila 6.771 | 7.266 ila 9.486 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.297 ila 8.370 | 9.342 ila 11.745 | 8.238 ila 8.431 | 9.280 ila 11.298 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.459 ila 10.558 | 11.444 ila 15.438 | 10.365 ila 10.398 | 10.948 ila 14.947 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.644 ila 38.472 | 47.430 ila 50.482 | 37.075 ila 39.309 | 47.396 ila 49.829 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.547 ila 25.725 | 27.482 ila 34.886 | 25.556 ila 25.616 | 30.211 ila 34.776 |
| `fib(27)` isteği, yorumlanmış | 30 | 31.796 ila 32.547 | 33.456 ila 44.873 | 31.268 ila 31.491 | 32.176 ila 32.566 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.559 ila 0.620 | 0.572 ila 0.653 | 0.586 ila 0.615 | 0.595 ila 0.624 |
| Adım sınırının durdurduğu istek | 10 | 490.649 ila 497.616 | 501.025 ila 504.651 | 483.336 ila 484.534 | 489.046 ila 494.029 |

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.23 medyan | 0.1.23 p95 | 0.1.24 medyan | 0.1.24 p95 | 0.1.24 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 66.987 ila 67.096 | 68.051 ila 89.322 | 66.954 ila 67.092 | 67.544 ila 77.927 | 89.441 ila 111.697 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.390 ila 0.422 | 0.484 ila 0.646 | 0.402 ila 0.417 | 0.492 ila 0.751 | 0.928 ila 1.023 |
| Depodan okunan liste | 300 | 0.366 ila 0.391 | 0.390 ila 0.668 | 0.365 ila 0.389 | 0.419 ila 0.459 | 0.680 ila 1.781 |

Bir duraklamadan sonraki ilk istek, satır başına 15 başlatma.

| İlk istekten önceki bekleme | 0.1.23 medyan | 0.1.23 en düşük ve en yüksek | 0.1.24 medyan | 0.1.24 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 36.3 | 35.0 ila 863.1 | 36.3 | 35.0 ila 53.2 |
| 0.2 saniye | 27.4 | 25.6 ila 40.4 | 27.2 | 25.8 ila 43.3 |
| 0.5 saniye | 27.2 | 25.5 ila 39.7 | 27.2 | 25.9 ila 30.1 |
| 1.0 saniye | 27.4 | 26.1 ila 42.1 | 27.8 | 26.6 ila 42.1 |

### 0.1.24'da sıradan sayfalar

Testlerin sayfaları, her biri 2,000 kez istendi.

| Program | Satır | İstek başına adım, 0.1.23 | İstek başına adım, 0.1.24 | 0.1.23 medyan | 0.1.24 medyan | 0.1.24 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.144 ila 0.178 | 0.157 ila 0.178 | 0.187 ila 0.229 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.210 ila 0.224 | 0.215 ila 0.246 | 0.324 ila 0.341 | 0.34 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9957 | 9957 | 0.322 ila 0.370 | 0.311 ila 0.352 | 0.378 ila 0.539 | 0.59 ila 0.60 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.384 ila 0.417 | 0.365 ila 0.378 | 0.630 ila 0.637 | 1.38 ila 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 ila 0.380 | 0.372 ila 0.405 | 0.476 ila 0.639 | 1.68 ila 1.73 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.446 ila 0.458 | 0.437 ila 0.452 | 0.763 ila 0.775 | 1.91 ila 1.98 |
| `system.rs` | 101 | 39664 ila 39887 | 39771 ila 39911 | 0.479 ila 0.491 | 0.472 ila 0.518 | 0.515 ila 0.838 | 1.31 ila 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 ila 0.839 | 0.788 ila 0.817 | 0.861 ila 0.947 | 4.75 ila 4.78 |
| `collections.rs` | 127 | 130905 | 130905 | 1.024 ila 1.040 | 0.987 ila 1.007 | 1.052 ila 1.141 | 5.52 ila 5.95 |
| `math.rs` | 189 | 392548 | 392548 | 3.221 ila 3.346 | 3.117 ila 3.214 | 3.253 ila 4.340 | 26.78 ila 27.07 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.646 ila 8.713 | 8.373 ila 8.431 | 9.610 ila 9.755 | 83.35 ila 91.26 |

### 0.1.24'da aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.24 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.309 ila 0.362 | 0.378 ila 0.403 | 0.660 ila 0.805 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.383 ila 0.411 | 0.415 ila 0.437 | 0.583 ila 0.737 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.404 ila 0.432 | 0.434 ila 0.462 | 0.742 ila 1.054 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.101 ila 0.116 | 0.109 ila 0.123 | 0.156 ila 0.247 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.556 ila 0.629 | 0.584 ila 0.667 | 1.083 ila 1.141 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.608 ila 0.630 | 0.649 ila 0.689 | 1.030 ila 1.682 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.560 ila 0.634 | 0.621 ila 0.708 | 1.110 ila 1.284 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.286 ila 0.295 | 0.306 ila 0.556 | 0.371 ila 0.705 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.035 ila 7.218 | 0.089 ila 0.134 | 0.213 ila 24.511 | 6.919 ila 7.082 |
| HTTP API | `/small` | 7.455 ila 7.606 | 0.443 ila 0.508 | 0.662 ila 53.714 | 7.005 ila 7.103 |
| HTTP üzerinden MCP | `/small` | 7.435 ila 7.744 | 0.480 ila 0.547 | 0.662 ila 0.902 | 6.968 ila 7.168 |
| standart girdi üzerinden MCP | `/small` | 6.774 ila 6.889 | 0.118 ila 0.134 | 18.439 ila 23.521 | 6.641 ila 6.768 |
| Tarayıcı | `/large` | 36.349 ila 37.457 | 0.165 ila 0.184 | 0.311 ila 0.549 | 36.154 ila 37.225 |
| HTTP API | `/large` | 36.696 ila 37.407 | 0.658 ila 0.807 | 0.945 ila 1.023 | 36.090 ila 36.628 |
| HTTP üzerinden MCP | `/large` | 36.735 ila 37.781 | 0.692 ila 0.842 | 1.014 ila 1.058 | 36.057 ila 36.963 |
| standart girdi üzerinden MCP | `/large` | 37.645 ila 40.130 | 0.229 ila 0.236 | 0.351 ila 0.462 | 37.389 ila 39.914 |

### 0.1.24'da playground

`playground` aşamasının 15 oturumla üç çalıştırması.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 8.217 ila 8.752 | 8.934 ila 9.221 | 9.016 ila 9.825 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 73.202 ila 73.706 | 75.519 ila 81.256 | 76.858 ila 91.931 |
| Değişmemiş bir önizleme | 2000 | 0.411 ila 0.510 | 0.484 ila 0.527 | 0.939 ila 1.077 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 23.811 ila 25.771 | 26.663 ila 32.535 | 35.236 ila 36.987 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.590 ila 11.265 | 11.335 ila 11.821 | 11.577 ila 16.007 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 71.781 ila 74.179 | 79.472 ila 87.807 | 84.153 ila 89.834 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.362 ila 0.382 | 0.448 ila 0.534 | 0.923 ila 1.088 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.471 ila 23.605 | 26.340 ila 27.828 | 34.660 ila 36.387 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.8 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 97.2 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 129.9 ila 130.0 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 144.2 ila 145.3 MiB |
| 15 oturumla playground'un kendisi | 1 | 29.5 MiB |

### 0.1.24'da crates.io'dan bir kütüphaneyle bir proje

İlk crate'in projesi, bir dizin kaynağından `strsim` 0.11.1: geçişin `crates` aşaması, yalnızca
0.1.24 ile ve arayüz olmadan. 0.1.23'ün aynı tablosu kendi geçişinde ölçüldü ve onun bölümündedir;
ikisi sırayla çalıştırılmadı.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 373.10 ila 407.51 | 373.10 ila 407.51 | 373.10 ila 407.51 |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 363.00 ila 398.00 | 363.00 ila 398.00 | 363.00 ila 398.00 |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 117.86 ila 128.58 | 125.05 ila 128.71 | 125.05 ila 128.71 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 108.00 ila 112.00 | 110.00 ila 113.00 | 110.00 ila 113.00 |
| Değişmemiş bir istek | 2000 | 0.40 ila 0.46 | 0.57 ila 0.60 | 39.10 ila 40.19 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 7.46 ila 7.65 | 8.34 ila 10.16 | 11.77 ila 38.61 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 115.34 ila 117.09 | 121.67 ila 131.93 | 124.60 ila 157.60 |

### 0.1.24'da Linux'ta sıfırdan bir kurulum

`d25421b` üzerindeki checkout'un sıfırdan kurulumu, üç çalıştırma: rustup, toolchain, `cargo
install`, ilk başlatma ve ardından iki sayfanın istekleri.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.6 s | 0.6 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 23.4 s | 18.4 s | 23.8 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 14.3 s | 14.2 s | 14.2 s |
| Kurulu komutun boyutu | 2,596,632 bayt | 2,596,536 bayt | 2,596,584 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 18.55 s | 14.84 s | 18.34 s |
| Bunun içinde standart kütüphanenin hazırlanması | 18.53 s | 14.83 s | 18.33 s |
| Sonrasında önbellek klasörünün boyutu | 105,976,707 bayt | 105,976,770 bayt | 105,976,871 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 113.22 ms | 124.06 ms | 125.68 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 31.19 ila 31.87 | 32.75 ila 40.54 | 50.11 ila 52.09 | 52.00 ila 56.88 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.289 ila 0.294 | 0.357 ila 0.360 | 0.449 ila 0.504 | 0.506 ila 0.641 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.042 ila 6.154 | 7.038 ila 7.698 | 22.502 ila 22.710 | 23.299 ila 24.002 |
| Kaydetmenin kendisi | 200 | 0.076 ila 0.078 | 5.201 ila 15.590 | 0.077 ila 0.081 | 0.157 ila 0.246 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.168 ila 6.256 | 11.935 ila 22.185 | 22.623 ila 22.827 | 23.405 ila 24.278 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 93.2 ila 93.3 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 160.6 ila 162.4 MiB |  |

### Memory with 24 pages in 0.1.24

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma.

| Okuma anı | 0.1.23, sunucu | 0.1.24, sunucu | 0.1.23, analiz süreci | 0.1.24, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 27.1 MiB | 27.0 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.4 MiB | 76.4 MiB | 123.4 MiB | 126.2 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.5 MiB | 82.5 MiB | 133.8 MiB | 132.7 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.8 MiB | 82.7 MiB | 138.2 MiB | 135.4 MiB |

### 0.1.24'te arayüzün arkasında yeniden derlenen bir crate

1,311 satırlık bir crate kullanan bir sayfa; bu crate, bir işlev fazlasıyla `strsim` 0.11.1'in
kaynağıdır ve `option_env!("HOME")` soran üç satırlık bir crate'e bağlıdır; ikisi de cargo home'un
altındaki bir dizin kaynağında, `research/2026-12-20-0.1.24/cascade.sh` ile: sunucunun arayüzle
sekiz ve ardından arayüz olmadan sekiz başlatılması, her biri hazırlanmış standart kütüphaneyle,
önce kurulduğu haliyle 0.1.23 ile, sonra 0.1.24 ile. Süre, sunucunun bağımlılıkların hazırlanışı
için yazdırdığı süredir, milisaniye cinsinden. Bir programın ilk başlatılması iki crate'i derler.
Ondan sonra 0.1.24 arayüzle her başlatmada ikisini de yeniden derler: bir crate'in derleyicisi artık
`HOME` almaz, cargo ise ona sahiptir ve crate'i eskimiş sayar, onunla birlikte üstündeki crate'i de.
Arayüz olmadan ve 0.1.23 ile iki modda da hiçbir şey yeniden derlenmez. 0.1.23'ün iki mod için tek
bir cargo klasörü vardır, bu yüzden arayüz olmadan ilk başlatması hiçbir şey derlemez; 0.1.24'ün her
mod için bir klasörü vardır ve crate'leri orada bir kez daha derler. Tek geçiş, `measure.py` geçişi
bittikten sonra; `cascade.txt` ve `cascade-0.1.23.txt` her başlatmayı tutar.

| Program | Mod | İlk başlatma | Ondan sonraki yedi başlatma |
| --- | --- | ---: | ---: |
| 0.1.23 | arayüzle | 268 | 99 ila 103 |
| 0.1.23 | arayüz olmadan, arayüzlü başlatmalardan sonra | 101 | 100 ila 103 |
| 0.1.24 | arayüzle | 267 | 197 ila 213 |
| 0.1.24 | arayüz olmadan, arayüzlü başlatmalardan sonra | 279 | 100 ila 108 |

## 0.1.23

2026-12-19'da, 0.0.3 altında anlatılan Linux makinesinde, 0.1.22 ile aynı toolchain'le ölçüldü.
Değişen, başarısız olan bir istekle ilgilidir: bir sayfanın ve yerel bir kütüphanenin her işlevi,
komutlarının her birinin yerini taşır, her çağrı nerede yapıldığını not eder ve başarısız olan bir
istek, çağrı zinciriyle birlikte `error` üyesini kurar. Yanıt veren bir istek eskisi gibi aynı yolu
izler, çağrı başına bir saklama fazlasıyla. 0.1.23, crates.io'dan kurulduğu haliyle 0.1.22 ile
karşılaştırılır; `measure.py` iki programı da çalıştırdığı benchmark'ta ve `pause` ile `pages`
aşamalarında sırayla, her istekte başarısız olan sayfalarda da `errors.py` ile sırayla.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,528,600 baytlık ikili dosya, `873a999` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.22, 2,471,544 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py` ile 2026-12-19'da 14:25 ile 15:19 arasında tek geçiş; eşik 0.9 yerine 2.0, çünkü başka bir kullanıcının bir süreci bütün süre boyunca bir işlemciyi tuttu. 30 beklemenin tümü eşiğe ulaştı, en uzunu 125 saniye sonra |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her aşama, deponun `measure.py` betiğiyle `873a999` commit'i üzerinde, içinde hiçbir şeyin
düzenlenmediği kendi çalışma ağacından ölçüldü ve çalıştığı sürece geliştirici hiçbir şey derlemedi
ve test etmedi; sonraki commit'ler yalnızca belgeleri değiştirir. Her tablo, bir sütun başka türlü
söylemedikçe milisaniye cinsinden, üç çalıştırmanın en düşük ve en yüksek değerini verir; çalıştırma
başına bir değer içeren tek seferlik kurulum tablosu, satır başına 15 başlatma içeren `pause`
aşamasının tablosu ve sürüm başına bir çalıştırma içeren 24 sayfalı tablo dışında. Hazırlanan
kütüphaneler benchmark'ın her çalıştırmasından önce sayfa önbelleğinden atıldı. `written`,
`older_written`, `reread`, `starts`, `long` ve `endurance` aşamaları çalıştırılmadı. `a07c2e6`
üzerinde başlayan ilk geçiş durduruldu ve atıldı, çünkü geliştirici o ölçerken derleme yaptı ve test
çalıştırdı. `c2b8dc0` üzerindeki iki geçiş, bir sayfanın değişikliğinden sonraki ilk isteğin
0.1.22'ye göre 2.6 ms daha uzun sürdüğünü gösterdi; neden `873a999` içinde düzeltildi
(`research/2026-12-19-0.1.23/regression/`) ve bu geçiş ondan sonra çalıştı. Ham çıktı
`research/2026-12-19-0.1.23/measurement/` içindedir.

### 0.1.23'da istekler

`tests/acceptance.rs` benchmark'ı, sırayla 0.1.22'ye karşı üç ve 0.1.23'e karşı üç çalıştırma. Başka
bir kullanıcının süreci tüm geçiş boyunca bir işlemciyi meşgul tuttu, iki program için de aynı
biçimde. İki programın, çalıştırmalarının yayılımının ötesinde ayrıldığı yerde 0.1.23'ün değişiklik
günlüğü satırı adlandırır. Bir satır, programı izlemeyen iki düzey gösterir: 7 satırlık sayfanın
değişmemiş bir isteği bu geçişte 0.1.22 ile 0.145 ila 0.147 ms, 0.1.23 ile 0.158 ila 0.193 ms sürdü;
ondan önceki geçişte ise 0.1.22 ile 0.190 ila 0.196 ms, bir isteğin yolu aynı kod olan `c2b8dc0`
derlemesiyle 0.153 ila 0.184 ms. On iki çalıştırmanın beşi 0.145 ila 0.158 ms'de, yedisi 0.168 ila
0.196 ms'de; her programdan üç ve dört. Neden belirlenmedi.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.22 medyan | 0.1.22 p95 | 0.1.23 medyan | 0.1.23 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 7.175 ila 7.690 | 10.560 ila 11.276 | 6.810 ila 7.408 | 7.296 ila 8.456 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 37.014 ila 37.836 | 50.316 ila 53.452 | 35.768 ila 37.626 | 50.954 ila 51.810 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.145 ila 0.147 | 0.169 ila 0.191 | 0.158 ila 0.193 | 0.224 ila 0.240 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.443 ila 6.688 | 7.274 ila 8.781 | 6.520 ila 6.650 | 7.609 ila 9.921 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.123 ila 8.329 | 9.396 ila 11.698 | 8.164 ila 8.415 | 9.431 ila 10.041 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.235 ila 10.362 | 11.800 ila 14.935 | 10.303 ila 10.418 | 11.618 ila 15.177 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 37.486 ila 39.033 | 47.536 ila 49.130 | 36.375 ila 36.724 | 42.316 ila 46.191 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.403 ila 25.825 | 28.685 ila 34.692 | 25.561 ila 25.768 | 29.618 ila 37.383 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.129 ila 34.294 | 34.379 ila 35.507 | 31.855 ila 32.231 | 32.933 ila 45.046 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.535 ila 0.559 | 0.544 ila 0.566 | 0.542 ila 0.552 | 0.549 ila 0.560 |
| Adım sınırının durdurduğu istek | 10 | 517.060 ila 524.407 | 524.324 ila 530.158 | 488.835 ila 491.382 | 500.124 ila 516.479 |

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.22 medyan | 0.1.22 p95 | 0.1.23 medyan | 0.1.23 p95 | 0.1.23 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 66.998 ila 67.074 | 67.500 ila 68.194 | 67.044 ila 67.140 | 68.288 ila 101.954 | 78.652 ila 200.877 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.401 ila 0.417 | 0.486 ila 0.704 | 0.389 ila 0.418 | 0.496 ila 0.695 | 0.954 ila 1.320 |
| Depodan okunan liste | 300 | 0.375 ila 0.382 | 0.411 ila 0.672 | 0.361 ila 0.386 | 0.425 ila 0.673 | 0.684 ila 0.764 |

Bir duraklamadan sonraki ilk istek, satır başına 15 başlatma.

| İlk istekten önceki bekleme | 0.1.22 medyan | 0.1.22 en düşük ve en yüksek | 0.1.23 medyan | 0.1.23 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 36.7 | 35.6 ila 898.1 | 37.1 | 35.2 ila 60.6 |
| 0.2 saniye | 31.4 | 25.8 ila 43.7 | 27.5 | 25.8 ila 42.0 |
| 0.5 saniye | 27.9 | 26.0 ila 41.3 | 27.5 | 26.0 ila 42.4 |
| 1.0 saniye | 28.3 | 26.2 ila 42.3 | 27.5 | 26.4 ila 43.4 |

### 0.1.23'da sıradan sayfalar

Testlerin sayfaları, her biri 2,000 kez istendi.

| Program | Satır | İstek başına adım, 0.1.22 | İstek başına adım, 0.1.23 | 0.1.22 medyan | 0.1.23 medyan | 0.1.23 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.176 ila 0.196 | 0.146 ila 0.197 | 0.176 ila 0.257 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.214 ila 0.253 | 0.240 ila 0.258 | 0.289 ila 0.336 | 0.33 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9957 | 9957 | 0.329 ila 0.340 | 0.335 ila 0.355 | 0.359 ila 0.564 | 0.51 ila 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 ila 0.382 | 0.369 ila 0.403 | 0.478 ila 0.633 | 1.29 ila 1.34 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.365 ila 0.415 | 0.354 ila 0.417 | 0.534 ila 0.627 | 1.63 ila 1.68 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.458 ila 0.493 | 0.437 ila 0.441 | 0.529 ila 0.763 | 1.86 ila 1.93 |
| `system.rs` | 101 | 39664 ila 39887 | 39664 ila 39834 | 0.487 ila 0.526 | 0.474 ila 0.562 | 0.595 ila 0.840 | 1.30 ila 1.37 |
| `details.rs` | 212 | 83337 | 83337 | 0.819 ila 0.859 | 0.795 ila 0.840 | 0.820 ila 0.939 | 4.56 ila 4.67 |
| `collections.rs` | 127 | 130905 | 130905 | 1.054 ila 1.101 | 1.012 ila 1.026 | 1.063 ila 1.201 | 5.34 ila 5.53 |
| `math.rs` | 189 | 392548 | 392548 | 3.374 ila 3.404 | 3.115 ila 3.198 | 3.231 ila 3.842 | 25.87 ila 26.17 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.911 ila 9.426 | 8.305 ila 8.394 | 9.399 ila 9.557 | 82.91 ila 88.84 |

### 0.1.23'da aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.23 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.363 ila 0.400 | 0.389 ila 0.504 | 0.668 ila 0.869 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.375 ila 0.414 | 0.438 ila 0.448 | 0.617 ila 0.951 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.390 ila 0.435 | 0.449 ila 0.492 | 0.598 ila 0.656 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.116 ila 0.119 | 0.124 ila 0.214 | 0.193 ila 0.279 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.554 ila 0.619 | 0.589 ila 0.899 | 1.014 ila 1.219 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.569 ila 0.609 | 0.660 ila 0.684 | 1.039 ila 1.122 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.631 ila 0.638 | 0.701 ila 0.781 | 1.212 ila 1.378 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.285 ila 0.302 | 0.541 ila 0.548 | 0.635 ila 0.654 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.124 ila 7.288 | 0.121 ila 0.136 | 0.218 ila 37.779 | 6.992 ila 7.149 |
| HTTP API | `/small` | 7.449 ila 7.639 | 0.393 ila 0.530 | 0.825 ila 63.214 | 7.043 ila 7.117 |
| HTTP üzerinden MCP | `/small` | 7.535 ila 7.765 | 0.407 ila 0.556 | 0.710 ila 64.288 | 7.089 ila 7.216 |
| standart girdi üzerinden MCP | `/small` | 6.825 ila 6.987 | 0.117 ila 0.137 | 18.174 ila 35.742 | 6.686 ila 6.841 |
| Tarayıcı | `/large` | 36.882 ila 37.354 | 0.187 ila 0.212 | 0.430 ila 0.443 | 36.685 ila 37.137 |
| HTTP API | `/large` | 37.236 ila 37.497 | 0.759 ila 0.792 | 1.021 ila 1.063 | 36.424 ila 36.673 |
| HTTP üzerinden MCP | `/large` | 37.096 ila 37.680 | 0.816 ila 0.828 | 1.013 ila 189.366 | 36.294 ila 36.918 |
| standart girdi üzerinden MCP | `/large` | 40.460 ila 40.955 | 0.237 ila 0.313 | 0.384 ila 4.601 | 40.213 ila 40.735 |

### 0.1.23'da playground

`playground` aşamasının 15 oturumla üç çalıştırması.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 8.142 ila 8.603 | 8.879 ila 9.275 | 9.168 ila 10.337 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 72.127 ila 72.607 | 75.405 ila 76.410 | 76.373 ila 89.161 |
| Değişmemiş bir önizleme | 2000 | 0.511 ila 0.590 | 0.530 ila 0.773 | 1.083 ila 1.243 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 24.302 ila 24.485 | 27.815 ila 33.815 | 35.303 ila 43.314 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.815 ila 11.189 | 11.826 ila 11.966 | 11.979 ila 12.518 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 70.851 ila 72.585 | 72.543 ila 85.809 | 72.552 ila 86.312 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.374 ila 0.389 | 0.448 ila 0.462 | 0.863 ila 1.019 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.314 ila 23.693 | 26.668 ila 30.857 | 32.359 ila 35.304 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.8 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 97.1 ila 97.2 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 129.9 ila 130.0 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 144.9 ila 145.1 MiB |
| 15 oturumla playground'un kendisi | 1 | 29.5 ila 29.6 MiB |

### 0.1.23'da crates.io'dan bir kütüphaneyle bir proje

İlk crate'in projesi, bir dizin kaynağından `strsim` 0.11.1: geçişin `crates` aşaması, yalnızca
0.1.23 ile. 0.1.22'nin aynı tablosu kendi geçişinde ölçüldü ve yukarıdadır; bu kez ikisi sırayla
çalıştırılmadı.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 391.69 ila 448.32 | 391.69 ila 448.32 | 391.69 ila 448.32 |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 383.00 ila 439.00 | 383.00 ila 439.00 | 383.00 ila 439.00 |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 114.85 ila 125.31 | 116.30 ila 127.26 | 116.30 ila 127.26 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 106.00 ila 108.00 | 107.00 ila 108.00 | 107.00 ila 108.00 |
| Değişmemiş bir istek | 2000 | 0.39 ila 0.41 | 0.49 ila 0.53 | 39.04 ila 39.46 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 7.46 ila 7.59 | 7.94 ila 8.52 | 10.57 ila 35.36 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 114.94 ila 115.69 | 117.57 ila 122.29 | 122.44 ila 139.87 |

### 0.1.23'da Linux'ta sıfırdan bir kurulum

`873a999` üzerindeki checkout'un sıfırdan kurulumu, üç çalıştırma: rustup, toolchain, `cargo
install`, ilk başlatma ve ardından iki sayfanın istekleri.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.7 s | 0.8 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 22.1 s | 20.4 s | 23.6 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 14.4 s | 14.1 s | 14.5 s |
| Kurulu komutun boyutu | 2,532,928 bayt | 2,532,880 bayt | 2,533,016 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 18.16 s | 14.84 s | 19.23 s |
| Bunun içinde standart kütüphanenin hazırlanması | 18.15 s | 14.82 s | 19.21 s |
| Sonrasında önbellek klasörünün boyutu | 105,969,160 bayt | 105,969,209 bayt | 105,969,259 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 127.20 ms | 122.24 ms | 116.16 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 31.12 ila 31.28 | 33.71 ila 40.67 | 51.00 ila 51.79 | 58.67 ila 61.65 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.290 ila 0.297 | 0.359 ila 0.393 | 0.373 ila 0.495 | 0.499 ila 0.549 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 5.990 ila 6.253 | 6.658 ila 7.301 | 22.735 ila 23.389 | 24.411 ila 31.303 |
| Kaydetmenin kendisi | 200 | 0.075 ila 0.086 | 0.135 ila 3.618 | 0.144 ila 0.153 | 0.198 ila 0.245 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.101 ila 6.343 | 6.964 ila 11.959 | 22.895 ila 23.504 | 24.500 ila 31.429 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 6 ms | 9 ila 10 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 93.2 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 161.0 ila 161.7 MiB |  |

### Memory with 24 pages in 0.1.23

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma.

| Okuma anı | 0.1.22, sunucu | 0.1.23, sunucu | 0.1.22, analiz süreci | 0.1.23, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.4 MiB | 119.6 MiB | 126.1 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.1 MiB | 82.5 MiB | 133.5 MiB | 134.9 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.8 MiB | 134.1 MiB | 135.0 MiB |

### 0.1.23'te başarısız olan bir istek

Her istekte başarısız olan sayfalar, yanıt veren bir sayfanın yanında; her biri tarayıcının yolundan
ve HTTP API üzerinden istendi, kurulduğu haliyle 0.1.22 ve 0.1.23 sırayla,
`research/2026-12-19-0.1.23/errors.py` ile üç geçiş: geçiş başına bir sayfanın 2,000 çağrısı,
sonuncusunun 200 çağrısı. `fine` yanıt verir. `short`, `run` işlevinin çağırdığı bir işlevde taşar.
`chained`, iç içe 100 çağrının altında taşar. `deep`, 1,000 çağrı sınırına kadar kendini çağırır.
Tablo üç geçişin en düşük ve en yüksek değerini verir; baytlar, HTTP API üzerinden 0.1.23'te `error`
üyesini içeren tüm yanıtın baytlarıdır.

Bu üç geçiş, başka bir ajan makinede derleme yaparken, 10.5 ila 12.9 yük ortalamasında çalıştı; bir
kez çalıştılar ve sakin bir makinenin ölçümü değildirler.

| Sayfa | Yol | Durum | Bayt, 0.1.22 | Bayt, 0.1.23 | 0.1.22 medyan | 0.1.23 medyan | 0.1.23 p95 | Saniyedeki istek, 0.1.22 | Saniyedeki istek, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Tarayıcı: GET | 200 | 1 | 1 | 0.293 ila 0.343 | 0.340 ila 0.342 | 0.358 ila 0.360 | 2282 ila 3251 | 2666 ila 2862 |
| `fine` | HTTP API: run | 200 | 314 | 314 | 0.302 ila 0.364 | 0.304 ila 0.363 | 0.371 ila 0.378 | 2686 ila 3172 | 2682 ila 3066 |
| `short` | Tarayıcı: GET | 500 | 93 | 93 | 0.354 ila 0.409 | 0.349 ila 0.420 | 0.437 ila 0.525 | 2397 ila 2717 | 2340 ila 2630 |
| `short` | HTTP API: run | 500 | 496 | 873 | 0.372 ila 0.431 | 0.444 ila 0.501 | 0.459 ila 0.563 | 2262 ila 2452 | 1617 ila 2249 |
| `chained` | Tarayıcı: GET | 500 | 94 | 94 | 0.409 ila 0.486 | 0.390 ila 0.503 | 0.468 ila 0.565 | 1912 ila 2393 | 1555 ila 2401 |
| `chained` | HTTP API: run | 500 | 501 | 2697 | 0.434 ila 0.503 | 0.435 ila 0.552 | 0.502 ila 0.612 | 1583 ila 2321 | 1432 ila 2182 |
| `deep` | Tarayıcı: GET | 500 | 70 | 70 | 0.319 ila 0.379 | 0.325 ila 0.371 | 0.344 ila 0.528 | 2588 ila 3041 | 2471 ila 2982 |
| `deep` | HTTP API: run | 500 | 388 | 2468 | 0.334 ila 0.397 | 0.358 ila 0.461 | 0.370 ila 0.501 | 2003 ila 2471 | 2154 ila 2730 |

Üç geçiş aynı gün yayından sonra yinelendi; kurulduğu haliyle 0.1.22 ve checkout'taki 0.1.23 release
derlemesiyle, bu projeden başka hiçbir şey çalışmazken ve başka bir kullanıcının bir süreci bir
çekirdeği tutarken, 1.9 ila 2.3 yük ortalamasında
(`research/2026-12-19-0.1.23/measurement/errors-quiet.tsv`). Bu bölümün ölçümü budur; yukarıdaki
tablo çalıştığı gibi kalır.

| Sayfa | Yol | Durum | Bayt, 0.1.22 | Bayt, 0.1.23 | 0.1.22 medyan | 0.1.23 medyan | 0.1.23 p95 | Saniyedeki istek, 0.1.22 | Saniyedeki istek, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Tarayıcı: GET | 200 | 1 | 1 | 0.290 ila 0.344 | 0.344 ila 0.345 | 0.361 ila 0.363 | 2836 ila 3317 | 2823 ila 2831 |
| `fine` | HTTP API: run | 200 | 314 | 314 | 0.304 ila 0.366 | 0.366 ila 0.367 | 0.377 ila 0.393 | 2671 ila 3095 | 2638 ila 2667 |
| `short` | Tarayıcı: GET | 500 | 93 | 93 | 0.410 ila 0.442 | 0.417 ila 0.422 | 0.437 ila 0.444 | 2196 ila 2392 | 2326 ila 2335 |
| `short` | HTTP API: run | 500 | 496 | 873 | 0.432 ila 0.439 | 0.446 ila 0.447 | 0.458 ila 0.468 | 2228 ila 2273 | 2185 ila 2195 |
| `chained` | Tarayıcı: GET | 500 | 94 | 94 | 0.409 ila 0.425 | 0.444 ila 0.452 | 0.468 ila 0.485 | 2315 ila 2491 | 2173 ila 2268 |
| `chained` | HTTP API: run | 500 | 501 | 2697 | 0.382 ila 0.448 | 0.422 ila 0.491 | 0.500 ila 0.509 | 2184 ila 2445 | 2046 ila 2223 |
| `deep` | Tarayıcı: GET | 500 | 70 | 70 | 0.318 ila 0.389 | 0.330 ila 0.413 | 0.362 ila 0.430 | 2546 ila 3079 | 2375 ila 2928 |
| `deep` | HTTP API: run | 500 | 388 | 2468 | 0.334 ila 0.408 | 0.364 ila 0.454 | 0.397 ila 0.580 | 2390 ila 2920 | 2164 ila 2653 |

## 0.1.22

2026-12-19'da, 0.0.3 altında anlatılan Linux makinesinde, 0.1.21 ile aynı toolchain ile ölçüldü.
Değişen şey bir projenin bağımlılıklarının hazırlanmasıyla ve ondan neyin izlendiğiyle ilgilidir:
bir workspace'in üyeleri olabilir, her üyenin manifesti baytlarıyla, bir kalıbın listelediği
klasörler de içlerindeki adlarla izlenir ve yerel bir kütüphanenin manifesti bir bağlantı izlenmeden
izlenir. Bir isteğin bir sayfaya giden yolu değişmedi. 0.1.22, crates.io'dan kurulduğu haliyle
0.1.21 ile karşılaştırılır: `measure.py` uygulamasının iki programı da çalıştırdığı benchmark'ta ve
`pause` ile `pages` aşamalarında sırayla, `crates` aşamasında `side.py` ile yine sırayla ve beş
yerel kütüphaneden oluşan bir projede, yol bağımlılıkları olarak ve bir workspace'in üyeleri olarak,
`members.py` ile sırayla.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,471,544 baytlık ikili dosya, `8886800` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.21, 2,407,208 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py` ile 2026-12-19'da 08:06 ile 09:00 arasında tek geçiş; eşik 0.9 yerine 2.0, çünkü başka bir kullanıcının bir süreci bütün süre boyunca bir işlemciyi tuttu. 30 beklemenin tümü eşiğe ulaştı, en uzunu 115 saniye sonra |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her aşama deponun `measure.py` betiğiyle `8886800` commit'i üzerinde, içinde hiçbir şeyin
düzenlenmediği ayrı bir çalışma ağacından ölçüldü; sonraki commit'ler yalnızca testleri ve belgeleri
değiştirir. Her tablo, bir sütun başka bir şey söylemedikçe milisaniye olarak, üç koşunun en düşük
ve en yüksek değerini verir; koşu başına tek değer içeren tek seferlik kurulum tablosu, satır başına
15 başlatma içeren `pause` aşaması tablosu, sürüm başına tek koşu içeren 24 sayfalık tablo ve 20
turun medyanını ve 95. yüzdeliğini veren workspace tabloları dışında. Hazırlanmış kütüphaneler
benchmark'ın her koşusundan önce sayfa önbelleğinden atıldı. `written`, `older_written`, `reread`,
`starts`, `long` ve `endurance` aşamaları çalıştırılmadı. Daha önceki iki geçiş kullanılmıyor: biri
ilk adayın son düzeltmesinden önceki bir durumda başlandı, öteki `2dc276b` üzerinde başlandı ve
incelemenin bulguları geldiğinde on dakika sonra durduruldu. Ham çıktı
`research/2026-12-17-0.1.22/measurement/` içindedir.

### 0.1.22'da istekler

`tests/acceptance.rs` içindeki benchmark, 0.1.21'e karşı üç ve 0.1.22'ye karşı üç koşu, sırayla.
Başka bir kullanıcının süreci bütün geçiş boyunca bir işlemciyi meşgul etti, iki program için de
aynı biçimde. İki tablonun her satırı öteki programın gösterdiğiyle örtüşüyor. Aşağıdaki test
sayfalarından ikisi dışarıda kalıyor: `system.rs` 0.1.22 ile 0.520 ila 0.535 ms, öteki ile 0.498 ila
0.506 ms sürdü, `doubled.rs` ise 0.146 ila 0.159 ms'ye karşı 0.161 ila 0.194 ms. Bunların nereden
geldiğine bakılmadı.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.21 medyan | 0.1.21 p95 | 0.1.22 medyan | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.853 ila 7.197 | 9.887 ila 9.999 | 6.871 ila 7.383 | 8.037 ila 11.062 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 35.894 ila 38.257 | 51.556 ila 54.234 | 36.406 ila 37.157 | 37.418 ila 52.146 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.158 ila 0.199 | 0.213 ila 0.246 | 0.161 ila 0.192 | 0.225 ila 0.254 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.571 ila 6.807 | 7.519 ila 10.350 | 6.437 ila 6.799 | 9.474 ila 10.310 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.152 ila 8.496 | 9.181 ila 10.976 | 8.359 ila 8.445 | 9.642 ila 12.253 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.354 ila 10.465 | 11.361 ila 16.127 | 10.419 ila 10.498 | 15.622 ila 17.307 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.751 ila 40.403 | 47.171 ila 49.568 | 36.289 ila 37.036 | 43.308 ila 49.161 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.446 ila 25.784 | 32.803 ila 33.330 | 25.424 ila 25.640 | 27.121 ila 36.657 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.666 ila 33.742 | 34.721 ila 42.092 | 33.457 ila 34.684 | 35.042 ila 51.382 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.591 ila 0.621 | 0.600 ila 0.628 | 0.598 ila 0.612 | 0.603 ila 0.622 |
| Adım sınırının durdurduğu istek | 10 | 518.002 ila 525.340 | 529.269 ila 546.284 | 524.937 ila 528.720 | 528.977 ila 549.008 |

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.21 medyan | 0.1.21 p95 | 0.1.22 medyan | 0.1.22 p95 | 0.1.22 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 57.044 ila 66.915 | 67.049 ila 78.260 | 56.255 ila 66.617 | 67.256 ila 67.349 | 78.352 ila 89.813 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.422 ila 0.425 | 0.502 ila 0.717 | 0.394 ila 0.431 | 0.502 ila 0.738 | 0.939 ila 1.390 |
| Depodan okunan liste | 300 | 0.383 ila 0.424 | 0.435 ila 0.679 | 0.381 ila 0.433 | 0.408 ila 0.774 | 0.428 ila 0.825 |

Bir duraklamadan sonraki ilk istek, satır başına 15 başlatma.

| İlk istekten önceki bekleme | 0.1.21 medyan | 0.1.21 en düşük ve en yüksek | 0.1.22 medyan | 0.1.22 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 37.1 | 35.3 ila 977.4 | 36.8 | 35.3 ila 52.6 |
| 0.2 saniye | 27.0 | 25.8 ila 40.2 | 27.0 | 24.8 ila 44.2 |
| 0.5 saniye | 27.5 | 26.0 ila 39.7 | 27.3 | 25.9 ila 37.3 |
| 1.0 saniye | 26.8 | 25.4 ila 43.3 | 27.7 | 26.1 ila 43.2 |

### 0.1.22'da sıradan sayfalar

Testlerin sayfaları, her biri 2,000 kez istendi.

| Program | Satır | İstek başına adım, 0.1.21 | İstek başına adım, 0.1.22 | 0.1.21 medyan | 0.1.22 medyan | 0.1.22 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.161 ila 0.194 | 0.146 ila 0.159 | 0.161 ila 0.225 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.213 ila 0.232 | 0.222 ila 0.259 | 0.319 ila 0.336 | 0.33 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9957 | 9957 | 0.318 ila 0.353 | 0.325 ila 0.361 | 0.561 ila 0.583 | 0.49 ila 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.386 ila 0.423 | 0.380 ila 0.463 | 0.646 ila 0.683 | 1.31 ila 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.370 ila 0.458 | 0.373 ila 0.380 | 0.621 ila 0.643 | 1.67 ila 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.459 ila 0.535 | 0.459 ila 0.504 | 0.558 ila 0.816 | 1.87 ila 1.90 |
| `system.rs` | 101 | 39664 ila 39976 | 39692 ila 39949 | 0.498 ila 0.506 | 0.520 ila 0.535 | 0.569 ila 0.606 | 1.31 ila 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.840 ila 0.853 | 0.828 ila 0.880 | 0.922 ila 1.014 | 4.56 ila 4.58 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 ila 1.116 | 1.060 ila 1.107 | 1.157 ila 1.222 | 5.38 ila 5.52 |
| `math.rs` | 189 | 392548 | 392548 | 3.390 ila 3.423 | 3.407 ila 3.439 | 3.540 ila 3.678 | 24.59 ila 25.73 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 ila 9.133 | 9.041 ila 9.131 | 10.201 ila 10.674 | 82.62 ila 84.52 |

### 0.1.22'da aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.22 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.309 ila 0.402 | 0.374 ila 0.472 | 0.624 ila 0.865 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.383 ila 0.438 | 0.433 ila 0.492 | 0.684 ila 0.868 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.391 ila 0.434 | 0.439 ila 0.470 | 0.665 ila 0.698 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.115 ila 0.124 | 0.123 ila 0.208 | 0.145 ila 0.259 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.567 ila 0.645 | 0.606 ila 0.717 | 1.032 ila 1.230 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.621 ila 0.623 | 0.684 ila 0.704 | 1.363 ila 1.437 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.643 ila 0.645 | 0.685 ila 0.731 | 1.105 ila 1.442 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.303 ila 0.315 | 0.562 ila 0.612 | 0.674 ila 0.726 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.058 ila 7.358 | 0.093 ila 0.137 | 0.219 ila 19.331 | 6.946 ila 7.222 |
| HTTP API | `/small` | 7.208 ila 7.703 | 0.390 ila 0.527 | 0.713 ila 27.342 | 6.761 ila 7.180 |
| HTTP üzerinden MCP | `/small` | 7.294 ila 7.827 | 0.420 ila 0.555 | 0.765 ila 24.108 | 6.836 ila 7.276 |
| standart girdi üzerinden MCP | `/small` | 6.877 ila 6.943 | 0.113 ila 0.141 | 0.216 ila 21.485 | 6.731 ila 6.808 |
| Tarayıcı | `/large` | 37.109 ila 40.163 | 0.169 ila 0.218 | 0.274 ila 13.112 | 36.902 ila 40.003 |
| HTTP API | `/large` | 37.730 ila 37.792 | 0.794 ila 0.807 | 1.017 ila 1.067 | 36.926 ila 36.991 |
| HTTP üzerinden MCP | `/large` | 37.642 ila 37.695 | 0.825 ila 0.844 | 1.107 ila 1.123 | 36.803 ila 36.854 |
| standart girdi üzerinden MCP | `/large` | 39.999 ila 40.883 | 0.233 ila 0.248 | 0.367 ila 0.393 | 39.752 ila 40.604 |

### 0.1.22'da playground

`playground` aşamasının 15 oturumla üç çalıştırması.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 7.824 ila 8.561 | 8.735 ila 9.169 | 9.367 ila 12.329 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 72.120 ila 73.890 | 74.956 ila 80.525 | 76.139 ila 87.619 |
| Değişmemiş bir önizleme | 2000 | 0.501 ila 0.562 | 0.536 ila 0.783 | 0.974 ila 1.185 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 23.928 ila 24.410 | 27.844 ila 32.735 | 35.027 ila 35.133 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.745 ila 11.183 | 11.599 ila 11.682 | 11.796 ila 12.248 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 71.916 ila 72.219 | 73.809 ila 80.713 | 73.928 ila 83.649 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.381 ila 0.439 | 0.478 ila 0.536 | 0.908 ila 1.012 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.426 ila 23.804 | 30.145 ila 33.936 | 34.796 ila 91.545 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.7 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.9 ila 97.0 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 129.6 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 144.4 ila 144.7 MiB |
| 15 oturumla playground'un kendisi | 1 | 29.5 MiB |

### 0.1.22'da crates.io'dan bir kütüphaneyle bir proje

İlk crate'in projesi, bir dizin kaynağından `strsim` 0.11.1. İki program aynı projede `side.py` ile
sırayla, `8886800` üzerinde üçer koşu. Sonraki bir başlatma 0.1.22 ile 118.69 ila 130.03 ms, 0.1.21
ile 115.96 ila 125.19 ms sürer; `Cargo.toml` değişikliğinden sonraki ilk istek 115.19 ila 116.92 ms
ve 115.45 ila 116.24 ms, değişmemiş bir istek 0.42 ila 0.52 ms ve 0.42 ila 0.50 ms, sayfanın
değişmesinden sonraki ilk istek 7.39 ila 7.54 ms ve 7.49 ila 7.63 ms. İlk başlatma
karşılaştırılmadı: `side.py` koşularında 0.1.21'in klasörleri önceden kullanılmıştı. Aşağıdaki
tablo, geçişin yalnız 0.1.22 ile yapılan `crates` aşamasıdır.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 353.85 ila 412.83 | 353.85 ila 412.83 | 353.85 ila 412.83 |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 344.00 ila 403.00 | 344.00 ila 403.00 | 344.00 ila 403.00 |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 117.32 ila 124.30 | 124.83 ila 126.77 | 124.83 ila 126.77 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 107.00 ila 109.00 | 108.00 ila 118.00 | 108.00 ila 118.00 |
| Değişmemiş bir istek | 2000 | 0.41 ila 0.42 | 0.49 ila 0.59 | 39.83 ila 57.33 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 7.37 ila 7.63 | 8.17 ila 8.65 | 11.73 ila 30.60 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 115.23 ila 115.81 | 117.92 ila 131.86 | 118.14 ila 133.34 |

### 0.1.22'da Linux'ta sıfırdan bir kurulum

`8886800` üzerindeki checkout'un yeni bir kurulumu, üç çalıştırma: rustup, toolchain,
`cargo install`, ilk başlatma ve ardından iki sayfanın istekleri.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.6 s | 0.6 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 39.5 s | 19.2 s | 21.6 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 13.8 s | 13.8 s | 13.9 s |
| Kurulu komutun boyutu | 2,476,080 bayt | 2,476,256 bayt | 2,476,160 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 15.55 s | 15.65 s | 15.15 s |
| Bunun içinde standart kütüphanenin hazırlanması | 15.54 s | 15.63 s | 15.14 s |
| Sonrasında önbellek klasörünün boyutu | 105,983,891 bayt | 105,983,721 bayt | 105,983,641 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 117.09 ms | 115.24 ms | 113.51 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 31.09 ila 31.79 | 32.67 ila 40.33 | 49.10 ila 51.26 | 51.79 ila 54.98 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.278 ila 0.292 | 0.355 ila 0.391 | 0.448 ila 0.506 | 0.562 ila 0.634 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.029 ila 6.226 | 6.769 ila 7.853 | 22.700 ila 23.007 | 23.750 ila 26.983 |
| Kaydetmenin kendisi | 200 | 0.081 ila 0.082 | 0.147 ila 27.415 | 0.138 ila 0.159 | 0.210 ila 0.258 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.133 ila 6.350 | 6.902 ila 33.974 | 22.842 ila 23.190 | 24.210 ila 27.245 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 93.0 ila 93.1 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 160.8 ila 161.1 MiB |  |

### Memory with 24 pages in 0.1.22

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma.

| Okuma anı | 0.1.21, sunucu | 0.1.22, sunucu | 0.1.21, analiz süreci | 0.1.22, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 27.2 MiB | 27.2 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 117.9 MiB | 126.5 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.1 MiB | 82.1 MiB | 132.6 MiB | 130.6 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 133.8 MiB | 133.8 MiB |

### 0.1.22'de üyeleri olan bir workspace

Bir sayfa ve her biri bir sonrakini kullanan, zincir halinde beş yerel kütüphane,
`research/2026-12-17-0.1.22/members.py` ile: dört sunucu 20 tur boyunca sırayla, her turda sıra ters
çevrilerek. Her tur sunucuyu hazırlanmış standart kütüphaneyle başlatır, bir kez sorar, 50 kez daha
sorar, zincirin yaprağını değiştirir ve yeniden sorar; her yanıt denetlenir. İlk tabloda
kütüphaneler `[workspace]` olmadan yol bağımlılıklarıdır, 0.1.21 ile ve 0.1.22 ile. Değişmemiş bir
istek 0.1.22 ile 0.02 ms daha uzun sürer: sunucu artık her yerel kütüphanenin manifestini okumadan
önce onun bir bağlantı olup olmadığını sorar. İkinci tablo yalnızca 0.1.22'dir: aynı beş kütüphane
üye olarak adlandırılmış, ardından `m/` altında her birinde bir paket bulunan 200 klasör daha, `m/*`
kalıbıyla alınmış. Son satırında bir üye gelir; ilk biçimde `members` içine, ikincisinde kalıbın
altına yeni bir klasör olarak. 205 üyeyle değişmemiş bir istek, beş üyeyle 0.72 ms sürdüğü yerde
5.02 ms sürer: sunucu her istekten önce her üyenin manifestini ve kalıbın klasöründeki adları okur,
üye başına yaklaşık 0.02 ms; böylece bir değişiklik, zamanı ve uzunluğu ne derse desin görülür. Bu,
bir dosyanın zamanına güvenmeme kararının bedelidir ve böyle bir projenin her isteği onu öder.

| Ölçüm | 0.1.21 medyan | 0.1.21 p95 | 0.1.22 medyan | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: |
| Hazırlanmış standart kütüphaneyle bir başlatma, adres yazdırılana kadar | 313.30 | 678.10 | 312.62 | 320.45 |
| Ondan sonraki ilk istek | 73.88 | 86.70 | 76.87 | 96.45 |
| Değişmemiş bir istek (tur başına 50'nin medyanı) | 0.61 | 0.65 | 0.63 | 0.67 |
| Yapraktaki bir değişiklikten sonraki ilk istek | 41.87 | 46.12 | 43.21 | 46.17 |

| Ölçüm | beş üye, medyan | beş üye, p95 | bir kalıpla 205 üye, medyan | bir kalıpla 205 üye, p95 |
| --- | ---: | ---: | ---: | ---: |
| Hazırlanmış standart kütüphaneyle bir başlatma, adres yazdırılana kadar | 262.75 | 270.60 | 627.76 | 644.21 |
| Ondan sonraki ilk istek | 75.02 | 89.94 | 80.41 | 92.30 |
| Değişmemiş bir istek (tur başına 50'nin medyanı) | 0.72 | 0.78 | 5.02 | 5.10 |
| Yapraktaki bir değişiklikten sonraki ilk istek | 45.39 | 51.06 | 51.99 | 66.47 |
| Bir üye geldikten sonraki ilk istek | 387.24 | 422.26 | 932.80 | 979.90 |


## 0.1.21

2026-12-17'de, 0.0.3 altında anlatılan Linux makinesinde, 0.1.20 ile aynı toolchain ile ölçüldü.
Değişen şey bir projenin bağımlılıklarının hazırlanmasıyla ilgilidir: cargo'nun üzerinde çalıştığı
proje kopyası derlenmeyen kütüphanelerin manifestlerini içerir ve cargo'nun planında bulunmayan
yerel bir paketi adlandıran bir lockfile cargo'ya bir kez daha verilir. Bir isteğin yolu değişmedi.
0.1.21, crates.io'dan kurulduğu haliyle 0.1.20 ile karşılaştırılır: `measure.py` uygulamasının iki
programı da çalıştırdığı benchmark'ta ve `pause` ile `pages` aşamalarında sırayla, `crates`
aşamasında `side.py` ile yine sırayla ve beş yerel kütüphaneden oluşan bir projede `five.py` ile
sırayla.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,406,480 baytlık ikili dosya, `1b94b9c` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.20, 2,395,712 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py` ile 2026-12-17'de 14:38 ile 15:34 arasında tek geçiş; eşik 0.9 yerine 2.0, çünkü başka bir kullanıcının bir süreci bütün süre boyunca bir işlemciyi tuttu. 30 beklemenin tümü eşiğe ulaştı, en uzunu 235 saniye sonra |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her aşama deponun `measure.py` betiğiyle `1b94b9c` commit'i üzerinde, içinde hiçbir şeyin
düzenlenmediği ayrı bir çalışma ağacından ölçüldü; sonraki commit'ler testleri, belgeleri ve
derlenmeyen bir kütüphane için yalnızca arayüz açıkken çalışan, ölçülen projelerin ulaşmadığı bir
denetimi değiştirir. Her tablo, bir sütun başka bir şey söylemedikçe milisaniye olarak, üç koşunun
en düşük ve en yüksek değerini verir; koşu başına tek değer içeren tek seferlik kurulum tablosu,
satır başına 15 başlatma içeren `pause` aşaması tablosu, sürüm başına tek koşu içeren 24 sayfalık
tablo ve 20 turun medyanını ve 95. yüzdeliğini veren beş kütüphane tabloları dışında. Hazırlanmış
kütüphaneler benchmark'ın her koşusundan önce sayfa önbelleğinden atıldı. `written`,
`older_written`, `reread`, `starts`, `long` ve `endurance` aşamaları çalıştırılmadı. `057cfb3`
üzerindeki daha önceki bir geçiş ve `52dc7f1` üzerinde başlanan bir geçiş kullanılmıyor: ilki
lockfile denetiminin sonradan değiştirilen bir biçimini ölçtü ve program ikisinde de kendini 0.1.20
olarak adlandırıyordu. Ham çıktı `research/2026-12-17-0.1.21/measurement/` içindedir.

### 0.1.21'da istekler

`tests/acceptance.rs` içindeki benchmark, 0.1.20'ye karşı üç ve 0.1.21'e karşı üç koşu, sırayla.
Başka bir kullanıcının süreci bütün geçiş boyunca bir işlemciyi meşgul etti, iki program için de
aynı biçimde. İki satır öteki programın gösterdiğinin dışında kalıyor: adım sınırının durdurduğu
istek, 0.1.21 ile 525.09 ila 529.08 ms, öteki ile 519.88 ila 522.57 ms, yaklaşık yüzde bir; ve yeni
bir sürecin ilk isteğinin üç koşusundan biri, 36.53 ila 37.70 ms'ye karşı 47.60 ms, öteki iki koşu
ise 36.21 ve 36.72 ms verdi. Dört programla sırayla yeniden ölçüldüğünde, 0.1.20'nin checkout'taki
bir derlemesi 0.1.21 kadar yavaştır ve yalnızca `cargo install` uygulamasının derlediği program daha
hızlıdır: aynı kaynak, başka bir program. Bunun o derlemenin hangi özelliği olduğu belirlenmedi.
Diğer bütün satırlar örtüşüyor.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.20 medyan | 0.1.20 p95 | 0.1.21 medyan | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.895 ila 7.087 | 8.344 ila 10.989 | 7.012 ila 7.298 | 7.596 ila 8.448 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 36.534 ila 37.697 | 51.165 ila 56.859 | 36.210 ila 47.597 | 52.267 ila 61.938 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.162 ila 0.189 | 0.221 ila 0.236 | 0.172 ila 0.193 | 0.195 ila 0.245 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.635 ila 6.717 | 7.405 ila 9.011 | 6.477 ila 6.667 | 7.076 ila 8.016 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.287 ila 8.437 | 9.081 ila 11.460 | 8.204 ila 8.379 | 8.698 ila 9.336 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.434 ila 10.555 | 15.129 ila 15.850 | 10.437 ila 10.521 | 11.236 ila 15.896 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.139 ila 40.515 | 42.525 ila 49.423 | 36.715 ila 37.000 | 46.216 ila 49.979 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.604 ila 25.667 | 28.984 ila 33.986 | 25.496 ila 25.677 | 31.748 ila 34.962 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.572 ila 33.750 | 34.759 ila 35.193 | 33.711 ila 34.032 | 34.769 ila 35.234 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.644 ila 0.686 | 0.652 ila 0.694 | 0.659 ila 0.673 | 0.667 ila 0.679 |
| Adım sınırının durdurduğu istek | 10 | 519.882 ila 522.571 | 525.387 ila 531.588 | 525.086 ila 529.079 | 532.792 ila 538.764 |

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.20 medyan | 0.1.20 p95 | 0.1.21 medyan | 0.1.21 p95 | 0.1.21 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 66.654 ila 67.048 | 67.400 ila 67.469 | 66.963 ila 67.052 | 67.260 ila 67.575 | 68.775 ila 85.237 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.392 ila 0.409 | 0.515 ila 0.709 | 0.390 ila 0.435 | 0.694 ila 0.717 | 0.932 ila 1.132 |
| Depodan okunan liste | 300 | 0.383 ila 0.391 | 0.669 ila 0.683 | 0.390 ila 0.437 | 0.678 ila 0.705 | 0.725 ila 0.794 |

Bir duraklamadan sonraki ilk istek, satır başına 15 başlatma.

| İlk istekten önceki bekleme | 0.1.20 medyan | 0.1.20 en düşük ve en yüksek | 0.1.21 medyan | 0.1.21 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 35.7 | 35.1 ila 1089.6 | 37.7 | 35.4 ila 56.8 |
| 0.2 saniye | 26.6 | 25.7 ila 40.4 | 27.0 | 25.9 ila 43.5 |
| 0.5 saniye | 27.1 | 25.4 ila 40.4 | 27.3 | 26.1 ila 40.4 |
| 1.0 saniye | 27.7 | 26.1 ila 41.0 | 27.0 | 26.0 ila 37.3 |

### 0.1.21'da sıradan sayfalar

Testlerin sayfaları, her biri 2,000 kez istendi.

| Program | Satır | İstek başına adım, 0.1.20 | İstek başına adım, 0.1.21 | 0.1.20 medyan | 0.1.21 medyan | 0.1.21 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.147 ila 0.176 | 0.147 ila 0.172 | 0.208 ila 0.221 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 ila 0.226 | 0.236 ila 0.254 | 0.300 ila 0.343 | 0.33 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9957 | 9957 | 0.316 ila 0.374 | 0.332 ila 0.353 | 0.411 ila 0.581 | 0.52 ila 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.377 ila 0.389 | 0.391 ila 0.432 | 0.475 ila 0.653 | 1.37 ila 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 ila 0.383 | 0.378 ila 0.425 | 0.490 ila 0.644 | 1.65 ila 1.69 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 ila 0.463 | 0.449 ila 0.480 | 0.519 ila 0.809 | 1.94 ila 1.97 |
| `system.rs` | 101 | 39824 ila 39901 | 39755 ila 39915 | 0.497 ila 0.531 | 0.499 ila 0.503 | 0.562 ila 0.875 | 1.33 ila 1.36 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 ila 0.842 | 0.845 ila 0.858 | 0.911 ila 0.980 | 4.71 ila 4.77 |
| `collections.rs` | 127 | 130905 | 130905 | 1.045 ila 1.100 | 1.075 ila 1.133 | 1.115 ila 1.212 | 5.49 ila 5.64 |
| `math.rs` | 189 | 392548 | 392548 | 3.281 ila 3.412 | 3.439 ila 3.497 | 3.554 ila 4.435 | 26.40 ila 27.10 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.937 ila 9.375 | 9.100 ila 9.211 | 10.414 ila 10.669 | 86.05 ila 87.35 |

### 0.1.21'da aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.21 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.312 ila 0.392 | 0.375 ila 0.452 | 0.603 ila 0.804 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.370 ila 0.412 | 0.408 ila 0.460 | 0.572 ila 0.939 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.394 ila 0.437 | 0.446 ila 0.487 | 0.625 ila 1.013 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.101 ila 0.115 | 0.109 ila 0.123 | 0.142 ila 0.605 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.573 ila 0.634 | 0.613 ila 0.674 | 1.023 ila 1.132 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.619 ila 0.684 | 0.706 ila 0.912 | 1.143 ila 1.449 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.645 ila 0.649 | 0.697 ila 0.723 | 1.202 ila 1.368 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.302 ila 0.316 | 0.570 ila 0.687 | 0.693 ila 0.800 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.237 ila 7.273 | 0.123 ila 0.133 | 0.235 ila 2.292 | 7.106 ila 7.143 |
| HTTP API | `/small` | 7.401 ila 7.632 | 0.382 ila 0.512 | 0.705 ila 75.808 | 6.893 ila 7.130 |
| HTTP üzerinden MCP | `/small` | 7.356 ila 7.758 | 0.405 ila 0.543 | 0.598 ila 0.795 | 6.949 ila 7.198 |
| standart girdi üzerinden MCP | `/small` | 6.720 ila 6.945 | 0.123 ila 0.158 | 5.354 ila 20.347 | 6.574 ila 6.786 |
| Tarayıcı | `/large` | 36.709 ila 37.914 | 0.185 ila 0.218 | 0.300 ila 0.517 | 36.575 ila 37.674 |
| HTTP API | `/large` | 37.050 ila 37.529 | 0.744 ila 0.817 | 1.024 ila 1.060 | 36.310 ila 36.714 |
| HTTP üzerinden MCP | `/large` | 37.022 ila 37.529 | 0.799 ila 0.850 | 1.106 ila 1.134 | 36.185 ila 36.643 |
| standart girdi üzerinden MCP | `/large` | 38.033 ila 41.075 | 0.232 ila 0.238 | 0.408 ila 0.491 | 37.813 ila 40.840 |

### 0.1.21'da playground

`playground` aşamasının 15 oturumla üç çalıştırması.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 8.385 ila 8.601 | 8.898 ila 8.989 | 8.996 ila 11.163 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 71.702 ila 72.650 | 73.097 ila 82.297 | 73.230 ila 85.603 |
| Değişmemiş bir önizleme | 2000 | 0.509 ila 0.540 | 0.538 ila 0.703 | 0.983 ila 1.167 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 24.021 ila 24.283 | 27.346 ila 33.071 | 36.305 ila 37.401 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.760 ila 11.129 | 11.313 ila 12.233 | 11.637 ila 12.383 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 72.202 ila 73.132 | 83.564 ila 89.548 | 86.590 ila 90.358 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.364 ila 0.438 | 0.461 ila 0.513 | 0.894 ila 0.946 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.257 ila 23.578 | 26.620 ila 29.721 | 34.987 ila 36.276 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.6 ila 32.7 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.9 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 129.5 ila 129.6 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 144.5 ila 144.7 MiB |
| 15 oturumla playground'un kendisi | 1 | 29.5 MiB |

### 0.1.21'da crates.io'dan bir kütüphaneyle bir proje

İlk crate'in projesi, bir dizin kaynağından `strsim` 0.11.1. İki program aynı projede `side.py` ile
sırayla, `1b94b9c` üzerinde üçer koşu. Sonraki bir başlatma 0.1.21 ile 117.75 ila 127.34 ms, 0.1.20
ile 115.45 ila 124.78 ms sürer; ilk başlatma 372.03 ms ve 384.66 ms (`first.py` ile sırayla yapılan
10 başlatmanın medyanları; her biri projeden hiçbir şey içermeyen bir önbellek klasörü ve cargo home
ile; `side.py` koşularında 0.1.20'nin klasörleri önceden kullanılmıştı ve ilk başlatması orada
karşılaştırılamaz), `Cargo.toml` değişikliğinden sonraki ilk istek 115.17 ila 115.94 ms ve 114.77
ila 115.42 ms, değişmemiş bir istek 0.42 ila 0.44 ms ve 0.43 ila 0.58 ms, sayfanın değişmesinden
sonraki ilk istek 7.33 ila 7.53 ms ve 7.41 ila 7.67 ms. Aşağıdaki tablo, geçişin yalnız 0.1.21 ile
yapılan `crates` aşamasıdır.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 391.26 ila 411.86 | 391.26 ila 411.86 | 391.26 ila 411.86 |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 382.00 ila 403.00 | 382.00 ila 403.00 | 382.00 ila 403.00 |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 115.42 ila 125.31 | 123.43 ila 130.52 | 123.43 ila 130.52 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 106.00 ila 109.00 | 107.00 ila 111.00 | 107.00 ila 111.00 |
| Değişmemiş bir istek | 2000 | 0.40 ila 0.42 | 0.49 ila 0.54 | 38.36 ila 40.10 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 7.32 ila 7.54 | 8.19 ila 8.76 | 11.58 ila 27.19 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 115.02 ila 115.33 | 117.08 ila 119.64 | 117.58 ila 135.89 |

### 0.1.21'da Linux'ta sıfırdan bir kurulum

`1b94b9c` üzerindeki checkout'un yeni bir kurulumu, üç çalıştırma: rustup, toolchain,
`cargo install`, ilk başlatma ve ardından iki sayfanın istekleri.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.9 s | 0.6 s | 0.6 s |
| Toolchain, indirildi ve kuruldu | 43.0 s | 19.6 s | 19.3 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 13.3 s | 13.3 s | 13.5 s |
| Kurulu komutun boyutu | 2,410,840 bayt | 2,410,824 bayt | 2,410,904 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.79 s | 14.55 s | 15.97 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.77 s | 14.53 s | 15.95 s |
| Sonrasında önbellek klasörünün boyutu | 105,980,121 bayt | 105,979,839 bayt | 105,979,937 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 115.24 ms | 114.18 ms | 121.45 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.69 ila 31.08 | 31.79 ila 33.77 | 48.70 ila 49.99 | 54.58 ila 57.53 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.286 ila 0.290 | 0.354 ila 0.393 | 0.389 ila 0.506 | 0.509 ila 0.576 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.124 ila 6.350 | 6.920 ila 8.835 | 22.472 ila 22.824 | 24.160 ila 31.382 |
| Kaydetmenin kendisi | 200 | 0.086 ila 0.164 | 0.145 ila 488.640 | 0.081 ila 0.149 | 0.229 ila 0.251 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.269 ila 6.557 | 7.126 ila 498.553 | 22.658 ila 22.947 | 24.418 ila 31.544 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 93.1 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 152.1 ila 162.2 MiB |  |

### Memory with 24 pages in 0.1.21

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma.

| Okuma anı | 0.1.20, sunucu | 0.1.21, sunucu | 0.1.20, analiz süreci | 0.1.21, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 27.2 MiB | 26.9 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 121.2 MiB | 125.8 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.1 MiB | 82.1 MiB | 124.3 MiB | 131.4 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 124.8 MiB | 133.8 MiB |

### 0.1.21'de beş yerel kütüphaneden oluşan bir proje

Bir sayfa ve her biri bir sonrakini kullanan, zincir halinde beş yerel kütüphane,
`research/2026-12-17-0.1.21/measurement/five.py` ile: iki program 20 tur boyunca sırayla, her turda
sıra ters çevrilerek. Her tur sunucuyu hazırlanmış standart kütüphaneyle başlatır, bir kez sorar, 50
kez daha sorar, zincirin yaprağını değiştirir ve yeniden sorar; her yanıt denetlenir. İkinci tabloda
sayfa ayrıca `cfg(windows)` altında bir dizin kaynağından bir crate adlandırır; böylece lockfile bu
hedefin gerek duymadığı bir paketi adlandırır. 0.1.21'in daha önceki bir biçimi böyle bir lockfile
için cargo'ya bir kez daha soruyor ve orada 0.1.20'nin 317.11 ms'sine karşı 344.11 ms'de başlıyordu
(o biçimin bir derlemesiyle, ikisinin yanında 20 turun medyanları); yayımlanan biçim yalnızca yerel
bir paket için sorar. İlk tablonun üç geçişi, yapraktaki bir değişiklikten sonraki ilk istek için
0.1.21 ile 41.88 ila 45.29 ms, 0.1.20 ile 42.03 ila 45.05 ms medyan verdi; tablo ilk geçiştir.

| Ölçüm | 0.1.20 medyan | 0.1.20 p95 | 0.1.21 medyan | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Hazırlanmış standart kütüphaneyle bir başlatma, adres yazdırılana kadar | 310.08 | 318.08 | 310.19 | 316.73 |
| Ondan sonraki ilk istek | 73.09 | 83.85 | 73.75 | 90.87 |
| Değişmemiş bir istek (tur başına 50'nin medyanı) | 0.61 | 0.62 | 0.61 | 0.62 |
| Yapraktaki bir değişiklikten sonraki ilk istek | 42.14 | 45.60 | 45.29 | 49.35 |

| Ölçüm | 0.1.20 medyan | 0.1.20 p95 | 0.1.21 medyan | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Hazırlanmış standart kütüphaneyle bir başlatma, adres yazdırılana kadar | 317.98 | 322.16 | 316.98 | 347.46 |
| Ondan sonraki ilk istek | 72.96 | 88.95 | 73.10 | 88.05 |
| Değişmemiş bir istek (tur başına 50'nin medyanı) | 0.62 | 0.63 | 0.62 | 0.69 |
| Yapraktaki bir değişiklikten sonraki ilk istek | 42.55 | 46.49 | 42.32 | 45.89 |


### 0.1.21'de bir Mac'te beş yerel kütüphane

“Rusterpret Debugger” ajanı tarafından Apple M5 Max ve macOS 27.3 bulunan bir MacBook'ta, pille
çalışırken, `five.py` betiğinin macOS için uyarlanmış bir kopyasıyla ölçüldü: `0b3970f` commit'inin
derlemesi bir 0.1.20 derlemesinin yanında, sırayla 20 çift, milisaniye olarak medyan ve 95.
yüzdelik. Başlatma, programın başlatılmasından önceki andan tam ilk yanıta kadar geçen süredir. Daha
önce hazırlanmamış bir projeyle yapılan ikinci bir dizi, başlatma için 1078.42 ve 1103.29 ms'ye
karşı 1076.69 ve 1086.47 ms verdi. Arşivin özeti `research/2026-12-17-0.1.21/mac-0b3970f/`
içindedir.

| Ölçüm | 0.1.20 medyan | 0.1.20 p95 | 0.1.21 medyan | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Bir başlatma, tam ilk yanıta kadar | 1068.33 | 1123.30 | 1068.28 | 1072.62 |
| Değişmemiş bir istek | 0.38 | 0.40 | 0.38 | 0.38 |
| Yapraktaki bir değişiklikten sonraki ilk istek | 20.71 | 21.80 | 20.21 | 21.40 |

## 0.1.20

2026-12-17 tarihinde, 0.0.3 altında anlatılan Linux makinesinde, 0.1.19 ile aynı toolchain ile
ölçüldü. Değişen: cargo'nun derleyici çağrıları `RUSTC_WRAPPER` olarak Rusterpret'ten geçer; böyle
her çağrı önce Rusterpret'i başlatır ve bir sayfanın ve bir yerel kütüphanenin ayarları kaydedilen
çağrılardan gelir. Bu, bir projenin bağımlılıklarının hazırlanmasını ilgilendirir: bir başlatmada ve
`Cargo.toml` ya da bir yapılandırma değiştikten sonra; bir isteğin yolu değişmedi. Standart
kütüphaneyi hazırlayan boş önbellekli ilk başlatma 0.1.20 ile 15.11 sn, 0.1.19 ile 14.83 sn sürdü
(ilk aday `30814c8` ile), her biri için bir başlatma. 0.1.20, crates.io'dan kurulduğu haliyle 0.1.19
ile karşılaştırılır: `measure.py` betiğinin iki programı da çalıştırdığı benchmark'ta ve `pause` ile
`pages` aşamalarında sırayla, `crates` aşamasında da `side.py` ile yine sırayla.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,395,616 baytlık ikili dosya, `c094e85` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.19, 2,291,880 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py` betiğinin 2026-12-17 tarihinde üç geçişi, 0.9 yerine 2.0 eşiğiyle, çünkü başka bir kullanıcının süreci bütün süre boyunca bir işlemciyi tuttu: benchmark ile `pause` ve `pages` aşamaları 07:25 ile 08:08 arasında, `interface`, `playground` ve `install` aşamaları 08:31 ile 08:40 arasında, `crates` aşaması 07:13'te; günlüklerinin satırlarında 1.7 ile 3.7 arasında yükte. 30 beklemenin hepsi eşiğe ulaştı, en uzunu 90 saniye sonra; benchmark'ın her çalıştırması o süreç yüzünden iki kez yinelendi |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her aşama, deponun `measure.py` betiğiyle `c094e85` commit'i üzerinde, içinde hiçbir şeyin
düzenlenmediği kendi worktree'sinden ölçüldü; ondan sonraki commit'ler yalnızca testleri ve
belgeleri değiştirir. Daha önceki commit'ler üzerindeki ilk geçiş ve `interface`, `playground` ile
`install` aşamalarının bu commit üzerindeki ilk çalıştırması başkalarının yüküyle karşılaştı ve
kullanılmıyor. Her tablo üç çalıştırmanın en düşük ve en yüksek değerini verir, bir sütun başka bir
şey söylemedikçe milisaniye olarak; çalıştırma başına bir değer içeren tek seferlik kurulum tablosu,
satır başına 15 başlatma içeren `pause` aşaması tablosu ve sürüm başına bir çalıştırma içeren 24
sayfalı tablo bunun dışındadır. Hazırlanan kütüphaneler benchmark'ın her çalıştırmasından önce sayfa
önbelleğinden çıkarıldı. `written`, `older_written`, `reread`, `starts`, `long` ve `endurance`
aşamaları çalıştırılmadı. Ham çıktı `research/2026-12-17-0.1.20/measurement/` klasöründedir.

### 0.1.20'da istekler

`tests/acceptance.rs` içindeki benchmark; 0.1.19'a karşı üç, 0.1.20'ye karşı üç çalıştırma, sırayla.
Başka bir kullanıcının süreci tüm geçiş boyunca bir işlemciyi meşgul tuttu; bu yüzden tutulan her
çalıştırma, iki program için de aynı biçimde, başka süreçlerin 1.04 ile 1.05 arasındaki işlemcisiyle
karşılaştı. Rusterpret'in hiçbir satırı, bir programın çalıştırmalarının kendi aralarındaki farktan
fazla ayrışmıyor.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.19 medyan | 0.1.19 p95 | 0.1.20 medyan | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.930 ila 7.422 | 7.985 ila 11.009 | 6.980 ila 7.720 | 8.245 ila 10.755 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 36.390 ila 47.601 | 50.385 ila 52.014 | 35.791 ila 36.774 | 47.182 ila 50.703 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.168 ila 0.204 | 0.224 ila 0.245 | 0.155 ila 0.207 | 0.191 ila 0.251 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.545 ila 6.655 | 7.309 ila 8.349 | 6.501 ila 6.733 | 7.884 ila 8.613 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.193 ila 8.686 | 9.242 ila 11.676 | 8.095 ila 8.359 | 8.988 ila 11.241 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.354 ila 10.584 | 11.058 ila 14.306 | 10.244 ila 10.501 | 11.103 ila 14.767 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.400 ila 37.454 | 46.918 ila 48.926 | 36.580 ila 39.982 | 43.848 ila 49.651 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.410 ila 25.759 | 28.537 ila 33.909 | 25.044 ila 25.692 | 26.933 ila 34.186 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.634 ila 33.802 | 34.749 ila 34.949 | 33.984 ila 35.082 | 35.895 ila 52.312 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.527 ila 0.543 | 0.533 ila 0.552 | 0.523 ila 0.551 | 0.530 ila 0.559 |
| Adım sınırının durdurduğu istek | 10 | 522.339 ila 526.102 | 529.974 ila 547.475 | 520.735 ila 529.485 | 534.211 ila 543.047 |

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.19 medyan | 0.1.19 p95 | 0.1.20 medyan | 0.1.20 p95 | 0.1.20 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 55.991 ila 56.029 | 67.176 ila 67.713 | 55.968 ila 56.034 | 67.119 ila 78.172 | 100.340 ila 155.921 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.393 ila 0.410 | 0.528 ila 0.715 | 0.395 ila 0.426 | 0.553 ila 0.702 | 0.845 ila 1.140 |
| Depodan okunan liste | 300 | 0.375 ila 0.392 | 0.422 ila 0.693 | 0.369 ila 0.418 | 0.410 ila 0.681 | 0.698 ila 0.824 |

Bir duraklamadan sonraki ilk istek, satır başına 15 başlatma.

| İlk istekten önceki bekleme | 0.1.19 medyan | 0.1.19 en düşük ve en yüksek | 0.1.20 medyan | 0.1.20 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 35.4 | 34.9 ila 882.6 | 37.1 | 34.7 ila 49.3 |
| 0.2 saniye | 26.6 | 25.7 ila 41.7 | 26.9 | 25.6 ila 39.1 |
| 0.5 saniye | 26.8 | 26.1 ila 41.6 | 26.5 | 25.8 ila 41.1 |
| 1.0 saniye | 27.7 | 26.8 ila 42.5 | 27.4 | 25.3 ila 39.9 |

### 0.1.20'da sıradan sayfalar

Testlerin sayfaları, her biri 2,000 kez istendi.

| Program | Satır | İstek başına adım, 0.1.19 | İstek başına adım, 0.1.20 | 0.1.19 medyan | 0.1.20 medyan | 0.1.20 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.164 ila 0.189 | 0.144 ila 0.148 | 0.162 ila 0.169 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.216 ila 0.231 | 0.218 ila 0.260 | 0.263 ila 0.359 | 0.34 ila 0.36 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9957 | 9957 | 0.339 ila 0.347 | 0.331 ila 0.369 | 0.555 ila 0.587 | 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.391 ila 0.423 | 0.378 ila 0.394 | 0.637 ila 0.668 | 1.32 ila 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.379 ila 0.387 | 0.378 ila 0.417 | 0.638 ila 0.652 | 1.64 ila 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 ila 0.490 | 0.459 ila 0.495 | 0.574 ila 0.753 | 1.93 ila 2.00 |
| `system.rs` | 101 | 39664 ila 39818 | 39692 ila 39923 | 0.491 ila 0.525 | 0.498 ila 0.527 | 0.617 ila 0.861 | 1.32 ila 1.33 |
| `details.rs` | 212 | 83337 | 83337 | 0.839 ila 0.861 | 0.826 ila 0.859 | 0.957 ila 0.975 | 4.74 ila 4.81 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 ila 1.093 | 1.070 ila 1.074 | 1.145 ila 1.229 | 5.58 ila 5.66 |
| `math.rs` | 189 | 392548 | 392548 | 3.371 ila 3.466 | 3.360 ila 3.489 | 3.534 ila 4.677 | 24.96 ila 26.57 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.130 ila 9.568 | 9.058 ila 9.163 | 10.139 ila 10.328 | 82.38 ila 89.10 |

### 0.1.20'da aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.20 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.298 ila 0.451 | 0.366 ila 0.502 | 0.727 ila 0.774 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.385 ila 0.414 | 0.414 ila 0.491 | 0.719 ila 0.942 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.425 ila 0.437 | 0.458 ila 0.495 | 0.610 ila 0.799 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.103 ila 0.122 | 0.110 ila 0.135 | 0.186 ila 0.255 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.569 ila 0.582 | 0.601 ila 0.687 | 1.127 ila 1.347 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.613 ila 0.623 | 0.655 ila 0.696 | 1.095 ila 1.212 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.647 ila 0.686 | 0.722 ila 0.955 | 1.158 ila 1.686 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.312 ila 0.314 | 0.485 ila 0.612 | 0.626 ila 0.751 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.102 ila 7.340 | 0.084 ila 0.132 | 0.221 ila 451.392 | 7.004 ila 7.207 |
| HTTP API | `/small` | 7.629 ila 7.788 | 0.484 ila 0.524 | 35.377 ila 61.011 | 7.130 ila 7.258 |
| HTTP üzerinden MCP | `/small` | 7.741 ila 7.784 | 0.528 ila 0.539 | 0.719 ila 76.673 | 7.206 ila 7.262 |
| standart girdi üzerinden MCP | `/small` | 6.908 ila 6.969 | 0.125 ila 0.130 | 30.747 ila 141.930 | 6.782 ila 6.825 |
| Tarayıcı | `/large` | 37.307 ila 39.044 | 0.208 ila 0.219 | 0.311 ila 23.811 | 37.149 ila 38.481 |
| HTTP API | `/large` | 37.412 ila 37.650 | 0.771 ila 0.813 | 1.045 ila 28.071 | 36.618 ila 36.899 |
| HTTP üzerinden MCP | `/large` | 37.200 ila 37.856 | 0.840 ila 0.855 | 1.095 ila 2.084 | 36.327 ila 36.963 |
| standart girdi üzerinden MCP | `/large` | 40.295 ila 40.709 | 0.234 ila 0.245 | 0.371 ila 291.039 | 40.051 ila 40.443 |

### 0.1.20'da playground

`playground` aşamasının 15 oturumla üç çalıştırması.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 8.260 ila 8.646 | 9.009 ila 12.295 | 9.028 ila 12.365 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 71.882 ila 74.174 | 75.795 ila 85.431 | 80.739 ila 88.089 |
| Değişmemiş bir önizleme | 2000 | 0.518 ila 0.602 | 0.552 ila 0.669 | 1.137 ila 1.253 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 24.240 ila 24.338 | 27.221 ila 34.111 | 35.615 ila 69.782 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 11.144 ila 11.819 | 11.890 ila 12.260 | 12.079 ila 14.380 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 71.913 ila 75.623 | 78.341 ila 86.653 | 82.187 ila 88.411 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.369 ila 0.451 | 0.456 ila 0.550 | 0.952 ila 1.081 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.312 ila 23.500 | 26.137 ila 30.507 | 36.527 ila 37.965 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.6 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.6 ila 96.8 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 129.2 ila 129.4 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 143.8 ila 144.7 MiB |
| 15 oturumla playground'un kendisi | 1 | 29.5 MiB |

### 0.1.20'da crates.io'dan bir kütüphaneyle bir proje

İlk crate'in projesi, bir dizin kaynağından `strsim` 0.11.1. İki program aynı projede `side.py` ile
sırayla, her biri `c094e85` üzerinde üç çalıştırma, 07:11'den itibaren, başka süreçlerin 1.03 ile
1.09 arasındaki işlemcisinin yanında. 0.1.20 ile bağımlılıkların hazırlanması sürenin yaklaşık üçte
birini alır: sonraki bir başlatma 0.1.19 ile 310.23 ile 314.66 ms'nin yanında 114.61 ile 118.42 ms,
ilk başlatma 473.41 ile 513.20 ms'nin yanında 357.90 ile 375.04 ms, `Cargo.toml` değişikliğinden
sonraki ilk istek 298.09 ile 299.41 ms'nin yanında 112.55 ile 114.14 ms. Değişmemiş bir istek, 0.42
ile 0.44 ms'nin yanında 0.41 ile 0.50 ms, ve sayfa değişikliğinden sonraki ilk istek, 7.26 ile 7.34
ms'nin yanında 6.83 ile 7.22 ms, değişmedi. Nedeni: 0.1.15'ten beri Rusterpret her cargo çağrısında
`RUSTC_WORKSPACE_WRAPPER` değişkenini boş bir değere ayarlıyordu; bu, cargo'nun derleyicinin
söylediklerini tuttuğu önbelleği kapatır ve cargo bir hazırlık için derleyiciyi yaklaşık 27 kez
başlatıyordu. 0.1.20 değişkeni yalnızca bir yapılandırmanın ya da ortamın böyle bir wrapper
adlandırdığı yerde boşaltır. Bu düzeltmeden önce 0.1.20'nin wrapper'ı aynı hazırlığı 0.1.19'dan
yaklaşık 190 ms yavaşlatıyordu, `4ba1b91` üzerinde sonraki bir başlatmada 490.43 ile 523.66 ms,
çünkü bu çağrıların her biri önce derleyicinin kütüphanesini yükleyen Rusterpret'i başlatıyordu:
`rustc -vV` doğrudan 9.3 ms, wrapper üzerinden 16.3 ms sürdü, 30 çalıştırmanın medyanları, ve o
kütüphaneye bağlanan boş bir program 0.7 ms'nin yanında 7.3 ms. Tablo, hemen ardından ölçülen,
`measure.py` betiğinin `crates` aşamasının yalnızca 0.1.20 ile üç çalıştırmasını içerir.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 369.94 ila 438.22 | 369.94 ila 438.22 | 369.94 ila 438.22 |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 361.00 ila 429.00 | 361.00 ila 429.00 | 361.00 ila 429.00 |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 115.48 ila 128.99 | 118.71 ila 144.19 | 118.71 ila 144.19 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 104.00 ila 120.00 | 107.00 ila 125.00 | 107.00 ila 125.00 |
| Değişmemiş bir istek | 2000 | 0.40 ila 0.49 | 0.50 ila 0.59 | 37.35 ila 46.53 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 6.89 ila 7.15 | 7.61 ila 8.11 | 10.18 ila 26.56 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 114.29 ila 115.06 | 117.45 ila 138.30 | 121.91 ila 138.87 |

### 0.1.20'da Linux'ta sıfırdan bir kurulum

`4ba1b91` üzerindeki checkout'un yeni bir kurulumu, üç çalıştırma: rustup, toolchain,
`cargo install`, ilk başlatma ve ardından iki sayfanın istekleri.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.8 s | 0.8 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 19.5 s | 18.7 s | 18.7 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 13.2 s | 13.1 s | 13.2 s |
| Kurulu komutun boyutu | 2,400,296 bayt | 2,400,088 bayt | 2,400,416 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.63 s | 15.01 s | 14.94 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.61 s | 14.99 s | 14.92 s |
| Sonrasında önbellek klasörünün boyutu | 105,983,520 bayt | 105,983,679 bayt | 105,983,514 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 116.77 ms | 116.51 ms | 126.35 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 31.14 ila 32.25 | 40.19 ila 43.90 | 50.57 ila 51.58 | 57.80 ila 67.18 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.287 ila 0.290 | 0.354 ila 0.379 | 0.381 ila 0.490 | 0.444 ila 0.573 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.151 ila 6.597 | 7.365 ila 9.213 | 22.550 ila 23.074 | 24.277 ila 31.350 |
| Kaydetmenin kendisi | 200 | 0.087 ila 0.189 | 104.222 ila 265.237 | 0.087 ila 0.161 | 0.198 ila 0.260 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.287 ila 6.894 | 112.140 ila 274.115 | 22.670 ila 23.264 | 24.466 ila 35.036 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 93.0 ila 93.1 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 161.0 ila 162.1 MiB |  |

### Memory with 24 pages in 0.1.20

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma.

| Okuma anı | 0.1.19, sunucu | 0.1.20, sunucu | 0.1.19, analiz süreci | 0.1.20, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.8 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 120.4 MiB | 125.9 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.1 MiB | 82.1 MiB | 131.9 MiB | 134.9 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 131.9 MiB | 134.9 MiB |

### 0.1.20'de proje bir Mac'te

"Rusterpret Debugger" ajanı aynı projeyi bir Mac'te ölçtü: Apple M5 Max işlemcili bir MacBook Pro,
arm64 üzerinde macOS 27.3, release derlemeleri, yüzde 16 ile 20 pil düzeyinde pille çalışırken,
satır başına iki programla sırayla 20 çalıştırma, yanıta kadar geçen süre milisaniye olarak.
cargo'nun önbelleği yeniden açılmadan önce `ac2c7d2` adayı orada sonraki bir başlatmada 0.1.19'dan
360 ile 370 ms yavaştı; proje önbellekte değilken 495 ms'nin yanında 869 ms, önbellekteyken 455
ms'nin yanında 814 ms. Tablo `a379021` durumudur; ham çıktının bir özeti
`research/2026-12-17-0.1.20/mac-a379021/` klasöründedir.

| Ölçüm | 0.1.19 medyan | 0.1.19 p95 | 0.1.20 medyan | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: |
| Sonraki bir başlatma, proje henüz önbellekte değil | 493.85 | 507.17 | 330.24 | 354.58 |
| Sonraki bir başlatma, proje önbellekte | 452.88 | 470.04 | 152.63 | 154.05 |
| `Cargo.toml` değişikliğinden sonraki ilk istek | 294.58 | 297.82 | 113.68 | 119.10 |
| Boş önbellekle ilk başlatma, standart kütüphane dahil | 8193.15 | 8257.50 | 8033.04 | 8112.96 |

## 0.1.19

2026-12-16 tarihinde, 0.0.3 altında anlatılan Linux makinesinde, 0.1.18 ile aynı toolchain ile
ölçüldü. Bir isteğin yolunda değişenler: sunucu, cargo'nun izlenen her dosyası için yerinde ne
durduğunu bir kez sorar, bir klasör mü, bir bağlantı mı yoksa bir dosya mı, ve bir dosyayı yalnızca
16 MiB'ye kadar okur. Onun yanında değişenler: standart kütüphaneyi, yapılandırması ve planı
okunduktan sonra, bekçinin arkasındaki ve ortamı boşaltılmış bir cargo hazırlar, ve `Cargo.lock`,
`cargo run`'ın yazdığı yerde yazılır. Standart kütüphaneyi hazırlayan boş önbellekle ilk başlatma
0.1.19 ile 15.34 sn ve 15.18 sn, 0.1.18 ile 15.09 sn ve 14.94 sn sürdü; iki geçişin başında her biri
için birer başlatma. 0.1.19, crates.io'dan kurulduğu haliyle 0.1.18 ile karşılaştırılır;
benchmark'ta ve `measure.py` betiğinin iki programı da çalıştırdığı `pause` ve `pages` aşamalarında
sırayla.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, `266200d` commit'i için 2,271,728 baytlık, `64273bf` için 2,287,280 baytlık ve `e40c674` için 2,291,920 baytlık ikili dosya |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.18, 2,211,616 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py` betiğinin 2026-12-16 tarihinde iki geçişi, 0.9 yerine 2.0 eşiğiyle, çünkü başka bir kullanıcının süreci bütün süre boyunca bir işlemciyi tuttu: `266200d` üzerinde 21:31 ile 22:18 arasında, günlüğünün satırlarında 1.7 ile 5.2 arasında yükte, ve `crates` ile `install` aşamaları için `64273bf` üzerinde 22:43 ile 22:51 arasında, 1.3 ile 6.6 arasında; üçüncü bir geçiş de 2026-12-17 tarihinde `crates` aşaması için `e40c674` üzerinde 00:24 ile 00:26 arasında, 2.0 ile 3.1 arasında. 36 beklemenin hepsi eşiğe ulaştı, en uzunu 105 saniye sonra |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Benchmark ile `pause`, `pages`, `interface` ve `playground` aşamaları, deponun `measure.py`
betiğiyle `266200d` commit'i üzerinde, içinde hiçbir şeyin düzenlenmediği kendi worktree'sinden
ölçüldü. Ondan sonraki commit'ler yalnızca cargo'nun yolunu değiştirir; bu yüzden `install` aşaması
`64273bf` üzerinde, `crates` aşaması ise bir kez daha, kodu son kod olan `e40c674` üzerinde ölçüldü;
hazırlanan standart kütüphane ikisinde de aynıdır, hash'iyle denetlendi. Her tablo üç çalıştırmanın
en düşük ve en yüksek değerini verir, bir sütun başka bir şey söylemedikçe milisaniye olarak; tek
seferlik kurulum tablosu çalıştırma başına bir değer, `pause` aşamasının tablosu satır başına 15
başlatma ve 24 sayfalı tablo sürüm başına bir çalıştırma içerir. Hazırlanmış kütüphaneler
benchmark'ın her çalıştırmasından önce sayfa önbelleğinden çıkarıldı. `written`, `older_written`,
`reread`, `starts`, `long` ve `endurance` aşamaları çalıştırılmadı. Ham çıktı
`research/2026-12-16-0.1.19/measurement/` klasöründedir. 400 MiB'lik bir cargo yapılandırması ayrıca
ölçüldü, değişiklik günlüğüne bakın.

### 0.1.19'da istekler

`tests/acceptance.rs` dosyasındaki benchmark; 0.1.18'e karşı üç ve 0.1.19'a karşı üç çalıştırma,
sırayla. Başka bir kullanıcının süreci tüm geçiş boyunca bir işlemciyi meşgul tuttu; bu yüzden
tutulan her çalıştırma, iki program için de aynı şekilde, başka süreçlerin 1.03 ile 1.05 arasındaki
işlemcisiyle karşılaştı. Rusterpret'in hiçbir satırı, bir programın çalıştırmalarının kendi
aralarındaki farkından fazla ayrılmıyor; yalnızca zaten kayıtlı bir vakanın formu 0.1.19'da 0.02 ms
daha düşük. Yerel Rust satırı 0.02 ms daha yüksek; o satır Rusterpret'in hiçbir kodunu çalıştırmaz.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.18 medyan | 0.1.18 p95 | 0.1.19 medyan | 0.1.19 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.868 ila 7.553 | 7.698 ila 10.727 | 6.836 ila 7.154 | 9.835 ila 11.049 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 35.929 ila 37.304 | 50.232 ila 51.398 | 36.201 ila 44.118 | 47.360 ila 51.601 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.162 ila 0.174 | 0.187 ila 0.241 | 0.145 ila 0.172 | 0.173 ila 0.236 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.623 ila 6.699 | 7.449 ila 8.515 | 6.571 ila 6.719 | 7.415 ila 8.530 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.053 ila 8.445 | 8.973 ila 10.890 | 8.200 ila 8.316 | 8.881 ila 9.620 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.262 ila 10.313 | 11.068 ila 14.730 | 10.246 ila 10.512 | 11.418 ila 14.889 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.729 ila 39.308 | 46.619 ila 50.404 | 36.356 ila 38.986 | 45.457 ila 48.193 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.626 ila 25.791 | 35.181 ila 35.337 | 25.379 ila 25.781 | 27.090 ila 35.673 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.873 ila 35.039 | 36.236 ila 58.966 | 33.807 ila 34.144 | 35.342 ila 38.500 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.607 ila 0.627 | 0.615 ila 0.636 | 0.630 ila 0.641 | 0.638 ila 0.650 |
| Adım sınırının durdurduğu istek | 10 | 526.208 ila 547.323 | 529.410 ila 551.441 | 521.360 ila 529.651 | 538.103 ila 542.007 |

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.18 medyan | 0.1.18 p95 | 0.1.19 medyan | 0.1.19 p95 | 0.1.19 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 55.917 ila 56.012 | 57.214 ila 89.390 | 55.902 ila 55.982 | 66.971 ila 78.118 | 89.446 ila 111.512 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.407 ila 0.430 | 0.497 ila 0.550 | 0.392 ila 0.402 | 0.518 ila 0.715 | 0.917 ila 0.989 |
| Depodan okunan liste | 300 | 0.372 ila 0.388 | 0.402 ila 0.437 | 0.371 ila 0.384 | 0.413 ila 0.472 | 0.684 ila 0.702 |

Bir duraklamadan sonraki ilk istek, satır başına 15 başlatma.

| İlk istekten önceki bekleme | 0.1.18 medyan | 0.1.18 en düşük ve en yüksek | 0.1.19 medyan | 0.1.19 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 36.4 | 35.0 ila 828.7 | 36.3 | 35.2 ila 47.0 |
| 0.2 saniye | 27.8 | 26.6 ila 41.6 | 27.5 | 25.5 ila 41.4 |
| 0.5 saniye | 27.1 | 25.5 ila 40.9 | 27.3 | 26.5 ila 43.1 |
| 1.0 saniye | 27.2 | 26.3 ila 41.4 | 27.8 | 26.6 ila 41.3 |

### 0.1.19'da sıradan sayfalar

Testlerin sayfaları, her biri 2,000 kez istendi.

| Program | Satır | İstek başına adım, 0.1.18 | İstek başına adım, 0.1.19 | 0.1.18 medyan | 0.1.19 medyan | 0.1.19 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.146 ila 0.183 | 0.161 ila 0.197 | 0.187 ila 0.242 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 ila 0.262 | 0.215 ila 0.227 | 0.263 ila 0.329 | 0.34 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9957 | 9957 | 0.320 ila 0.353 | 0.314 ila 0.336 | 0.410 ila 0.566 | 0.52 ila 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.378 ila 0.385 | 0.384 ila 0.387 | 0.456 ila 0.668 | 1.37 ila 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 ila 0.423 | 0.373 ila 0.377 | 0.629 ila 0.642 | 1.66 ila 1.74 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 ila 0.513 | 0.468 ila 0.482 | 0.545 ila 0.811 | 1.95 ila 1.99 |
| `system.rs` | 101 | 39775 ila 39887 | 39692 ila 39925 | 0.491 ila 0.496 | 0.495 ila 0.525 | 0.543 ila 0.884 | 1.30 ila 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.849 ila 0.906 | 0.856 ila 0.906 | 0.950 ila 1.006 | 4.73 ila 4.83 |
| `collections.rs` | 127 | 130905 | 130905 | 1.069 ila 1.114 | 1.072 ila 1.116 | 1.194 ila 1.258 | 5.48 ila 5.56 |
| `math.rs` | 189 | 392548 | 392548 | 3.456 ila 3.540 | 3.434 ila 3.482 | 3.563 ila 4.521 | 26.71 ila 28.26 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.061 ila 9.215 | 9.181 ila 9.220 | 10.215 ila 10.682 | 83.03 ila 88.62 |

### 0.1.19'da aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.19 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.306 ila 0.364 | 0.391 ila 0.422 | 0.757 ila 0.814 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.382 ila 0.411 | 0.437 ila 0.483 | 0.597 ila 0.709 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.390 ila 0.433 | 0.423 ila 0.468 | 0.590 ila 0.925 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.102 ila 0.117 | 0.109 ila 0.196 | 0.169 ila 0.275 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.566 ila 0.568 | 0.596 ila 0.606 | 1.208 ila 1.316 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.620 ila 0.625 | 0.695 ila 0.700 | 1.200 ila 1.265 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.644 ila 0.649 | 0.703 ila 0.740 | 1.119 ila 1.355 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.311 ila 0.313 | 0.537 ila 0.609 | 0.644 ila 0.721 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.045 ila 7.291 | 0.096 ila 0.135 | 0.248 ila 38.358 | 6.938 ila 7.144 |
| HTTP API | `/small` | 7.048 ila 7.649 | 0.382 ila 0.518 | 0.635 ila 27.899 | 6.629 ila 7.155 |
| HTTP üzerinden MCP | `/small` | 7.277 ila 7.704 | 0.426 ila 0.541 | 0.828 ila 21.422 | 6.822 ila 7.157 |
| standart girdi üzerinden MCP | `/small` | 6.740 ila 6.954 | 0.119 ila 0.126 | 0.241 ila 1.838 | 6.608 ila 6.822 |
| Tarayıcı | `/large` | 37.144 ila 37.455 | 0.163 ila 0.212 | 0.292 ila 16.293 | 36.941 ila 37.177 |
| HTTP API | `/large` | 37.133 ila 37.244 | 0.777 ila 0.794 | 1.033 ila 1.067 | 36.338 ila 36.471 |
| HTTP üzerinden MCP | `/large` | 37.178 ila 37.321 | 0.822 ila 0.838 | 1.012 ila 1.074 | 36.320 ila 36.483 |
| standart girdi üzerinden MCP | `/large` | 37.459 ila 40.386 | 0.225 ila 0.237 | 0.357 ila 3.641 | 37.085 ila 40.156 |

### 0.1.19'da playground

`playground` aşamasının 15 oturumla üç çalıştırması.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 8.020 ila 8.367 | 8.796 ila 10.389 | 8.916 ila 10.750 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 71.052 ila 71.851 | 73.829 ila 85.278 | 75.114 ila 86.258 |
| Değişmemiş bir önizleme | 2000 | 0.457 ila 0.557 | 0.623 ila 0.782 | 1.026 ila 1.236 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 23.868 ila 24.162 | 26.551 ila 32.457 | 34.931 ila 37.042 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.681 ila 11.402 | 11.477 ila 13.871 | 12.237 ila 16.918 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 71.285 ila 73.785 | 85.226 ila 87.815 | 87.681 ila 89.737 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.370 ila 0.435 | 0.463 ila 0.553 | 0.889 ila 1.015 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.261 ila 24.236 | 26.120 ila 34.193 | 33.854 ila 36.207 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.6 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.9 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 129.5 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 144.2 ila 144.7 MiB |
| 15 oturumla playground'un kendisi | 1 | 29.5 MiB |

### 0.1.19'da crates.io'dan bir kütüphaneyle bir proje

İlk crate'in projesi, bir dizin kaynağından `strsim` 0.11.1: `crates` aşamasının `e40c674` üzerinde,
yalnızca 0.1.19 ile üç çalıştırması; her çalıştırma başka süreçlerin 1.02 ile 1.04 arasındaki
işlemcisinin yanında. Medyanlar 0.1.18 bölümündeki yerlerinde: sonraki bir başlatma 301.00 ile
308.59 ms'nin yanında 295.76 ile 308.68 ms, `Cargo.toml` değişikliğinden sonraki ilk istek 293.55
ile 298.41 ms'nin yanında 296.80 ile 298.35 ms, değişmemiş bir istek 0.39 ile 0.51 ms'nin yanında
0.39 ile 0.49 ms. İki program bu projede sırayla çalıştırılmadı.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 479.56 ila 509.10 | 479.56 ila 509.10 | 479.56 ila 509.10 |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 470.00 ila 501.00 | 470.00 ila 501.00 | 470.00 ila 501.00 |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 295.76 ila 308.68 | 297.48 ila 309.51 | 297.48 ila 309.51 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 288.00 ila 294.00 | 290.00 ila 299.00 | 290.00 ila 299.00 |
| Değişmemiş bir istek | 2000 | 0.39 ila 0.49 | 0.51 ila 0.58 | 36.54 ila 37.66 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 7.30 ila 7.55 | 7.81 ila 8.63 | 11.49 ila 86.53 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 296.80 ila 298.35 | 304.48 ila 305.36 | 305.76 ila 311.33 |

### 0.1.19'da Linux'ta sıfırdan bir kurulum

`64273bf` üzerindeki checkout'un yeni bir kurulumu, üç çalıştırma: rustup, toolchain,
`cargo install`, ilk başlatma ve ardından iki sayfanın istekleri.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.8 s | 0.7 s | 0.6 s |
| Toolchain, indirildi ve kuruldu | 18.3 s | 19.1 s | 18.1 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 12.7 s | 12.5 s | 12.8 s |
| Kurulu komutun boyutu | 2,291,792 bayt | 2,291,712 bayt | 2,291,616 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.74 s | 15.07 s | 15.05 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.72 s | 15.05 s | 15.04 s |
| Sonrasında önbellek klasörünün boyutu | 105,983,658 bayt | 105,983,699 bayt | 105,983,698 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 114.99 ms | 112.50 ms | 118.53 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.60 ila 31.72 | 31.88 ila 40.21 | 48.78 ila 49.67 | 51.28 ila 56.60 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.290 | 0.353 ila 0.366 | 0.376 ila 0.508 | 0.533 ila 0.572 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.248 ila 6.309 | 8.571 ila 9.345 | 22.722 ila 22.868 | 24.054 ila 29.580 |
| Kaydetmenin kendisi | 200 | 0.139 ila 0.157 | 42.975 ila 150.714 | 0.152 ila 0.192 | 0.172 ila 0.263 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.435 ila 6.490 | 49.783 ila 160.434 | 22.881 ila 23.083 | 24.216 ila 32.448 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.9 ila 93.1 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 152.8 ila 163.3 MiB |  |

### Memory with 24 pages in 0.1.19

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma.

| Okuma anı | 0.1.18, sunucu | 0.1.19, sunucu | 0.1.18, analiz süreci | 0.1.19, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 27.0 MiB | 27.1 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 119.3 MiB | 121.5 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.1 MiB | 82.1 MiB | 133.7 MiB | 132.9 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 135.7 MiB | 134.8 MiB |

## 0.1.18

2026-12-16 tarihinde, 0.0.3 altında anlatılan Linux makinesinde, 0.1.17 ile aynı toolchain ile
ölçüldü. Bir isteğin yolunda değişenler: cargo'nun her çağrısından önce sunucu, sunulan klasörden
köke kadar cargo'nun okuduğu dosyalara bakar ve sunulan klasörün üstündeki bir `Cargo.toml` ile
`Cargo.lock` bir projenin işaretinde yer alır; bu, bir projeye yapılan her istekte birkaç `stat`
çağrısına mal olur; cargo'nun her çağrısını bir bekçi, yani bir kabuk başlatır; bir yapılandırmanın
ayarları da 0.1.17'nin bir ya da iki çağrı yaptığı yerde tek bir `cargo config get` çağrısından
gelir. 0.1.18, crates.io'dan kurulduğu haliyle 0.1.17 ile karşılaştırılır: `measure.py` betiğinin
iki programı da çalıştırdığı benchmark'ta ve `pause` ile `pages` aşamalarında sırayla, `crates`
aşamasında da `side.py` ile yine sırayla.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, 2026-12-10 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,211,920 baytlık ikili dosya, ölçülen `4f539ea` commit'inin derlemesi |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.17, 2,146,520 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py` betiğinin 2026-12-16 tarihinde 17:58 ile 18:47 arasındaki tek geçişi; günlüğünün satırlarında 1.9 ila 3.0 yük altında, 0.9 yerine 2.0 eşiğiyle: başka bir kullanıcının süreci tüm geçiş boyunca bir işlemciyi tuttu. 30 beklemenin hepsi eşiğe ulaştı, en uzunu 30 s sonra; benchmark'ın her çalıştırması o süreç yüzünden iki kez yinelendi ve tutulan çalıştırmalar başka süreçlerin 1.03 ila 1.04 işlemcisiyle karşılaştı. `crates` aşamasında iki programın sırayla çalıştırmaları 19:05'ten itibaren izledi |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle `4f539ea` commit'i üzerinde, içinde hiçbir
şeyin düzenlenmediği kendi worktree'sinden ölçüldü; ondan sonraki commit'lerden biri kodu
değiştirir, `058c277`, onu bir projeyle ilgili kısım anlatır. Her tablo, bir sütun başka bir şey
söylemedikçe milisaniye cinsinden, üç çalıştırmanın en düşük ve en yüksek değerini verir; çalıştırma
başına bir değer içeren tek seferlik kurulum tablosu, satır başına 15 başlatma içeren `pause`
aşamasının tablosu ve sürüm başına bir çalıştırma içeren 24 sayfalık tablo dışında. Hazırlanmış
kütüphaneler benchmark'ın her çalıştırmasından önce sayfa önbelleğinden çıkarıldı. `written`,
`older_written`, `reread`, `starts`, `long` ve `endurance` aşamaları çalıştırılmadı ve 0.1.17'nin
yerel kütüphanesi yeniden ölçülmedi. Ham çıktı `research/2026-12-16-0.1.18/measurement/`
klasöründedir. Önceki gece yapılan ilk geçiş, kısmen aynı checkout içinde yeniden yazılmakta olan
kod üzerinde çalıştı ve kullanılmıyor; değişiklik günlüğü ne öğrettiğini söyler.

### 0.1.18'da istekler

`tests/acceptance.rs` dosyasındaki benchmark; 0.1.17'ye karşı üç ve 0.1.18'e karşı üç çalıştırma,
sırayla. Başka bir kullanıcının süreci tüm geçiş boyunca bir işlemciyi meşgul tuttu; bu yüzden her
çalıştırma, iki program için de aynı şekilde, başka süreçlerin 1.03 ila 1.04 işlemcisiyle
karşılaştı. Hiçbir satır, bir programın çalıştırmalarının kendi aralarındaki farkından daha fazla
ayrışmıyor; zaten kaydedilmiş bir vaka için form dışında, o üç çalıştırmada da 0.03 ms daha yüksek;
nedeni aranmadı.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.17 medyan | 0.1.17 p95 | 0.1.18 medyan | 0.1.18 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.859 ila 7.319 | 7.756 ila 10.048 | 6.977 ila 7.391 | 9.929 ila 10.335 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 36.309 ila 36.555 | 50.040 ila 55.198 | 35.360 ila 36.956 | 50.124 ila 51.753 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.158 ila 0.189 | 0.223 ila 0.243 | 0.159 ila 0.187 | 0.186 ila 0.232 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.492 ila 6.697 | 8.897 ila 9.081 | 6.393 ila 6.574 | 7.461 ila 7.741 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.121 ila 8.346 | 8.925 ila 9.358 | 8.179 ila 8.222 | 9.210 ila 9.642 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.279 ila 10.340 | 11.061 ila 15.410 | 10.233 ila 10.402 | 13.178 ila 15.788 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.049 ila 37.330 | 44.071 ila 50.190 | 36.579 ila 37.181 | 45.463 ila 48.805 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.077 ila 25.823 | 27.177 ila 34.847 | 25.171 ila 25.700 | 27.168 ila 34.926 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.427 ila 33.624 | 34.812 ila 40.551 | 34.271 ila 34.769 | 35.487 ila 47.169 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.584 ila 0.632 | 0.593 ila 0.638 | 0.580 ila 0.596 | 0.584 ila 0.602 |
| Adım sınırının durdurduğu istek | 10 | 519.788 ila 526.373 | 522.226 ila 552.320 | 524.723 ila 529.324 | 535.003 ila 550.894 |

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.17 medyan | 0.1.17 p95 | 0.1.18 medyan | 0.1.18 p95 | 0.1.18 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 55.925 ila 55.942 | 66.986 ila 67.151 | 55.928 ila 55.942 | 66.985 ila 67.036 | 89.211 ila 100.402 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.390 ila 0.411 | 0.477 ila 0.700 | 0.425 ila 0.432 | 0.556 ila 0.755 | 0.942 ila 1.050 |
| Depodan okunan liste | 300 | 0.375 ila 0.409 | 0.432 ila 0.674 | 0.368 ila 0.376 | 0.393 ila 0.420 | 0.458 ila 0.700 |

Bir duraklamadan sonraki ilk istek, satır başına 15 başlatma.

| İlk istekten önceki bekleme | 0.1.17 medyan | 0.1.17 en düşük ve en yüksek | 0.1.18 medyan | 0.1.18 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 36.5 | 34.8 ila 945.7 | 37.3 | 35.1 ila 50.9 |
| 0.2 saniye | 28.6 | 26.1 ila 43.1 | 26.8 | 25.4 ila 41.0 |
| 0.5 saniye | 27.2 | 25.2 ila 42.6 | 26.7 | 25.8 ila 39.7 |
| 1.0 saniye | 27.9 | 25.9 ila 44.5 | 27.1 | 25.1 ila 41.5 |

### 0.1.18'da sıradan sayfalar

Testlerin sayfaları, her biri 2,000 kez istendi.

| Program | Satır | İstek başına adım, 0.1.17 | İstek başına adım, 0.1.18 | 0.1.17 medyan | 0.1.18 medyan | 0.1.18 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.168 ila 0.194 | 0.165 ila 0.170 | 0.187 ila 0.227 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.225 ila 0.264 | 0.224 ila 0.226 | 0.245 ila 0.331 | 0.33 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9957 | 9957 | 0.313 ila 0.375 | 0.332 ila 0.338 | 0.569 ila 0.588 | 0.50 ila 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 ila 0.427 | 0.414 ila 0.423 | 0.434 ila 0.643 | 1.34 ila 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 ila 0.412 | 0.383 ila 0.418 | 0.636 ila 0.656 | 1.70 ila 1.80 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.465 ila 0.489 | 0.468 ila 0.469 | 0.600 ila 0.817 | 1.85 ila 1.88 |
| `system.rs` | 101 | 39664 ila 39901 | 39745 ila 39930 | 0.502 ila 0.539 | 0.493 ila 0.525 | 0.546 ila 0.869 | 1.31 ila 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 ila 0.870 | 0.849 ila 0.859 | 0.925 ila 0.978 | 4.63 ila 4.74 |
| `collections.rs` | 127 | 130905 | 130905 | 1.055 ila 1.095 | 1.062 ila 1.067 | 1.169 ila 1.216 | 5.44 ila 5.50 |
| `math.rs` | 189 | 392548 | 392548 | 3.364 ila 3.449 | 3.415 ila 3.443 | 4.304 ila 4.553 | 24.09 ila 25.23 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 ila 9.071 | 9.026 ila 9.070 | 10.148 ila 10.301 | 81.60 ila 85.81 |

### 0.1.18'da aynı çağrı dört yoldan

`interface` aşamasının yalnızca 0.1.18 ile üç çalıştırması: aynı sayfa her yoldan 2,000 kez istendi
ve 200 kez değiştirildi.

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.303 ila 0.316 | 0.379 ila 0.400 | 0.657 ila 0.794 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.375 ila 0.419 | 0.409 ila 0.457 | 0.580 ila 0.845 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.399 ila 0.439 | 0.456 ila 0.499 | 0.596 ila 0.681 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.100 ila 0.115 | 0.110 ila 0.212 | 0.171 ila 0.294 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.571 ila 0.621 | 0.603 ila 0.972 | 1.100 ila 1.307 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.623 ila 0.717 | 0.687 ila 0.848 | 1.276 ila 2.103 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.649 ila 0.740 | 0.721 ila 0.811 | 1.147 ila 1.371 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.306 ila 0.315 | 0.566 ila 0.689 | 0.697 ila 0.783 |

Bir değişiklikten sonraki ilk istek; kaydetme ve istek ayrı ayrı.

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.023 ila 7.158 | 0.125 ila 0.135 | 0.226 ila 5.683 | 6.889 ila 7.027 |
| HTTP API | `/small` | 7.393 ila 7.621 | 0.385 ila 0.515 | 0.721 ila 22.671 | 7.002 ila 7.090 |
| HTTP üzerinden MCP | `/small` | 7.462 ila 7.726 | 0.406 ila 0.543 | 0.685 ila 0.776 | 7.050 ila 7.178 |
| standart girdi üzerinden MCP | `/small` | 6.749 ila 6.842 | 0.113 ila 0.128 | 0.281 ila 25.414 | 6.613 ila 6.699 |
| Tarayıcı | `/large` | 36.852 ila 37.663 | 0.166 ila 0.203 | 0.272 ila 0.326 | 36.629 ila 37.409 |
| HTTP API | `/large` | 36.205 ila 37.287 | 0.656 ila 0.813 | 0.934 ila 1.076 | 35.556 ila 36.494 |
| HTTP üzerinden MCP | `/large` | 36.357 ila 36.925 | 0.732 ila 0.830 | 0.996 ila 1.201 | 35.612 ila 36.088 |
| standart girdi üzerinden MCP | `/large` | 38.173 ila 39.302 | 0.242 ila 0.250 | 0.379 ila 0.397 | 37.951 ila 39.052 |

### 0.1.18'da playground

`playground` aşamasının 15 oturumla üç çalıştırması.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 8.195 ila 8.590 | 8.771 ila 9.144 | 9.364 ila 11.359 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 71.324 ila 72.946 | 76.786 ila 86.262 | 81.731 ila 86.664 |
| Değişmemiş bir önizleme | 2000 | 0.435 ila 0.573 | 0.530 ila 0.770 | 0.928 ila 1.263 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 23.837 ila 23.898 | 26.762 ila 27.780 | 35.158 ila 37.870 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.431 ila 11.495 | 11.672 ila 12.274 | 11.881 ila 12.275 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 70.395 ila 70.966 | 72.977 ila 86.074 | 76.161 ila 87.042 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.369 ila 0.370 | 0.455 ila 0.465 | 0.871 ila 0.980 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 22.833 ila 23.171 | 25.507 ila 26.494 | 33.282 ila 34.220 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.5 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.7 ila 96.8 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 129.3 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 144.1 ila 144.6 MiB |
| 15 oturumla playground'un kendisi | 1 | 29.4 MiB |

### 0.1.18'da crates.io'dan bir kütüphaneyle bir proje

İlk crate'in projesi, bir dizin kaynağından `strsim` 0.11.1. Önce `crates` aşamasının `4f539ea`
üzerindeki üç çalıştırması. Ardından saat 19:00'da, geliştiricinin başka hiçbir thread'i derleme
yapmazken ve çalıştırmalar başka süreçlerin 1.05 ila 1.23 işlemcisiyle karşılaşırken, aynı projede
iki program sırayla, her biri üç çalıştırma. Sonraki bir başlatma ve `Cargo.toml` değişikliği
0.1.17'dekinden 10 ila 20 ms uzun sürer: herhangi bir şey çözümlenmeden önce yol bağımlılıklarını
adlandıran bir cargo çağrısı fazla ve her çağrının çevresinde bir kabuk. Projeye yapılan değişmemiş
bir istek, 0.38 ms yanında 0.45 ila 0.51 ms sürdü: eksik olan her izlenen dosya için sunucu sisteme
iki kez soruyordu.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 468.00 ila 497.83 | 468.00 ila 497.83 | 468.00 ila 497.83 |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 459.00 ila 488.00 | 459.00 ila 488.00 | 459.00 ila 488.00 |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 301.00 ila 308.59 | 307.02 ila 316.80 | 307.02 ila 316.80 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 288.00 ila 296.00 | 292.00 ila 308.00 | 292.00 ila 308.00 |
| Değişmemiş bir istek | 2000 | 0.39 ila 0.51 | 0.50 ila 0.59 | 37.76 ila 38.96 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 7.38 ila 7.79 | 8.06 ila 8.54 | 11.28 ila 29.69 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 293.55 ila 298.41 | 301.37 ila 309.17 | 301.89 ila 311.02 |

| Ölçüm, medyan | 0.1.17 | `4f539ea` |
| --- | ---: | ---: |
| Proje üzerindeki ilk başlatma | 396.05 ila 799.81 | 459.86 ila 531.92 |
| Aynı proje üzerinde sonraki başlatmalar | 282.92 ila 297.65 | 299.97 ila 310.38 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 276.00 ila 279.00 | 288.00 ila 291.00 |
| Değişmemiş bir istek | 0.38 | 0.45 ila 0.51 |
| Sayfanın bir değişikliğinden sonra kaydetme ve `GET` | 7.58 ila 7.86 | 7.39 ila 7.69 |
| `Cargo.toml` dosyasının bir değişikliğinden sonra kaydetme ve `GET` | 282.17 ila 286.47 | 298.83 ila 301.51 |

Bu yüzden `058c277` commit'i izlenen dosya başına bir kez sorar ve başka hiçbir şeyi değiştirmez.
Yalnızca başkalarının yükü altında ölçüldü: 19:05 ile 19:26 arasında sırayla çalışan üç program
başka bir ajanın derlemesiyle karşılaştı, bir çalıştırmada başka süreçlerin 1.05 ila 4.64
işlemcisiyle, ve bir programın satırları programların birbirinden ayrıştığından daha fazla
dağılıyor. Tablo bir karşılaştırma değil, bir gözlemdir ve sakin bir makinede yinelenmedi.

| Ölçüm, medyan | 0.1.17 | `4f539ea` | `058c277` |
| --- | ---: | ---: | ---: |
| Proje üzerindeki ilk başlatma | 452.45 ila 558.24 | 465.36 ila 511.70 | 463.11 ila 549.16 |
| Aynı proje üzerinde sonraki başlatmalar | 273.27 ila 298.05 | 289.42 ila 312.34 | 306.61 ila 326.68 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 259.00 ila 281.00 | 281.00 ila 295.00 | 289.00 ila 304.00 |
| Değişmemiş bir istek | 0.39 ila 0.49 | 0.43 ila 0.55 | 0.39 ila 0.42 |
| Sayfanın bir değişikliğinden sonra kaydetme ve `GET` | 7.00 ila 28.91 | 7.02 ila 7.81 | 6.80 ila 7.11 |
| `Cargo.toml` dosyasının bir değişikliğinden sonra kaydetme ve `GET` | 281.37 ila 285.09 | 300.36 ila 314.35 | 294.35 ila 301.28 |

### 0.1.18'da Linux'ta sıfırdan bir kurulum

`4f539ea` üzerindeki checkout'un yeni bir kurulumu, üç çalıştırma: rustup, toolchain,
`cargo install`, ilk başlatma ve ardından iki sayfanın istekleri.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.8 s | 0.8 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 47.1 s | 20.9 s | 19.5 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 12.3 s | 12.4 s | 12.3 s |
| Kurulu komutun boyutu | 2,216,576 bayt | 2,216,432 bayt | 2,216,568 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.97 s | 14.51 s | 14.77 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.96 s | 14.50 s | 14.77 s |
| Sonrasında önbellek klasörünün boyutu | 105,760,261 bayt | 105,760,423 bayt | 105,759,893 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 124.52 ms | 122.24 ms | 115.63 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.76 ila 31.18 | 33.79 ila 37.78 | 49.52 ila 50.13 | 51.57 ila 58.81 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.290 ila 0.295 | 0.354 ila 0.375 | 0.445 ila 0.505 | 0.471 ila 0.532 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.221 ila 6.398 | 6.979 ila 8.564 | 22.573 ila 22.820 | 23.380 ila 31.524 |
| Kaydetmenin kendisi | 200 | 0.085 ila 0.153 | 0.146 ila 183.817 | 0.079 ila 0.162 | 0.169 ila 45.421 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.313 ila 6.564 | 7.165 ila 191.452 | 22.761 ila 23.003 | 23.499 ila 68.160 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.9 ila 93.0 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 160.1 ila 162.2 MiB |  |

### Memory with 24 pages in 0.1.18

24 sayfalık bir klasör; her sayfa bir kez istendi ve iki kez düzenlendi, sürüm başına bir
çalıştırma.

| Okuma anı | 0.1.17, sunucu | 0.1.18, sunucu | 0.1.17, analiz süreci | 0.1.18, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 127.7 MiB | 117.9 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.0 MiB | 82.1 MiB | 133.9 MiB | 123.7 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 136.4 MiB | 135.0 MiB |

## 0.1.17

2026-12-05 ve 2026-12-06'da, 0.0.3 altında anlatılan Linux makinesinde, aynı toolchain ile ve
makinenin 0.1.16 ile aynı başlatılışından, yani 2026-12-05 05:31'deki yeniden başlatmadan sonra
ölçüldü. Bir isteğin yolunda değişen: bir proje kendi kütüphanelerini bir `path` ile adlandırabilir
ve analiz süreci onları kendisi derler; her hazırlık sayfayı ve araç zincirinin dışındaki,
denetimini analiz sürecinin henüz tutmadığı her crate'i, yorumlayıcının native programın yaptığı
gibi çalıştırmayacağı şeyler için denetler: yükleyicinin çalıştırdığı bir fonksiyon, assembly, sabit
bir sembol adı, native bir kütüphane ve herhangi bir crate'teki global ayırıcı; arayüzü olmayan bir
sunucu da bağımlılıkların her hazırlığında cargo'ya yapılandırmasının `env` tablosunu sorar. 0.1.17,
crates.io'dan kurulduğu haliyle 0.1.16 ile karşılaştırılır: `measure.py`'nin iki programı da
çalıştırdığı benchmark'ta ve `starts`, `pause` ile `pages` fazlarında sırayla, `interface` ve
`crates` fazlarında ham çıktının yanındaki `side.py` ile yeniden sırayla, `playground` ve `install`
için de 0.1.16'nın bölümüyle. 0.1.16 yerel kütüphaneli hiçbir projeyi sunmaz; bu yüzden o kısım,
yukarıda adı geçen denetimlerden önceki aynı kod olan `e8ab26d` ile karşılaştırılır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-12-05 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 2,141,872 baytlık çalıştırılabilir dosya, ölçülen `14eee82` commit'inin derlemesi; son kod 2,146,264 bayt verir |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.16, 1,945,224 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | `measure.py`'nin tek geçişi, 2026-12-05'te 21:27'den 22:11'e, günlüğünün satırlarında 0.12 ila 1.96 yükte; 0.9'un altında bir yük için 25 beklemenin hepsi ona ulaştı, en uzunu 55 s sonra, ve tutulan çalıştırmalar başka süreçlerden 0.02 ila 0.04 işlemcilik yükle karşılaştı. `interface` ve `crates` fazları iki programla sırayla 22:46'dan 23:11'e, 0.00 ila 1.31 yükte. 2026-12-06'da `crates` fazı, bir çağrısı olmayan bir derlemenin yanında 03:42'den 03:43'e ve üç programla sırayla 04:21'den 04:22'ye, 0.26 ila 0.90 yükte, `install` fazı da yeniden 03:43'ten 03:54'e ve 04:12'den 04:16'ya; 03:43 geçişi sırasında makinenin başka bir projesi derleme yapıyordu, 7.46'ya varan yükle |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, bir kısım başka bir program adlandırmadıkça, depodaki `measure.py` ile
`14eee82` commit'i üzerinde ölçüldü. Ondan sonra `1ab95cf` commit'i komut satırının nasıl okunduğunu
değiştirdi, programın başlangıcında bir kez; bunun için hiçbir faz tekrarlanmadı ve `install`
fazının son geçişi son kodu derler. Her tablo, bir sütun aksini söylemedikçe milisaniye cinsinden,
üç çalıştırmanın en düşük ve en yüksek değerini verir; bunun dışında kalanlar, çalıştırma başına bir
değerle tek seferlik kurulum tablosu, satır başına 15 başlatmayla `pause` fazının tablosu, sürüm
başına bir çalıştırmayla 24 sayfalık tablo ve ne içerdiklerini kendileri söyleyen yerel kütüphane
tablolarıdır. Hazırlanmış kütüphaneler, benchmark'ın her çalıştırmasından önce sayfa önbelleğinden
çıkarıldı. `written`, `older_written`, `reread`, `long` ve `endurance` fazları, 0.1.16'daki gibi
çalışmadı. Ham çıktı `research/2026-12-05-0.1.17/measurement/` içinde, yerel kütüphane için de
`research/2026-12-05-local-library/results/` içindedir.

Geçişte ve ondan sonraki 2026-12-05 çalıştırmalarında sonuç klasörü, `CONTRIBUTING.md` kuralına
aykırı olarak checkout'un içindeydi. `install` fazı için bu, kendi kısmının söylediği gibi neyin
kurulduğunu değiştirdi ve faz checkout'un dışında yeniden çalıştırıldı; projesi o klasörde duran
`crates` fazı da öyle, içerideki çalıştırmalarla uyuşan sürelerle. `measure.py` artık sonuç klasörü
checkout'un içindeyse durur.

### 0.1.17'da istekler

`tests/acceptance.rs` benchmark'ı, 0.1.16'ya karşı üç ve 0.1.17'ye karşı üç çalıştırma, sırayla, her
biri başka süreçlerden 0.03 ila 0.04 işlemcilik yükle.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.16 medyan | 0.1.16 p95 | 0.1.17 medyan | 0.1.17 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.596 ila 6.736 | 7.836 ila 10.871 | 6.647 ila 7.210 | 8.263 ila 10.576 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.930 ila 37.199 | 48.677 ila 53.470 | 35.930 ila 36.800 | 49.664 ila 57.332 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.168 ila 0.184 | 0.230 ila 0.243 | 0.144 ila 0.185 | 0.171 ila 0.260 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.382 ila 6.529 | 7.248 ila 9.520 | 6.503 ila 6.554 | 7.808 ila 9.151 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 7.995 ila 8.093 | 9.306 ila 11.208 | 8.069 ila 8.233 | 8.752 ila 11.625 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.359 ila 10.563 | 11.218 ila 16.102 | 10.289 ila 10.349 | 11.035 ila 13.611 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.172 ila 36.893 | 44.627 ila 45.658 | 36.411 ila 36.576 | 41.340 ila 43.993 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.137 ila 25.620 | 27.136 ila 33.628 | 25.338 ila 25.633 | 26.739 ila 27.289 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.472 ila 33.694 | 35.061 ila 39.476 | 33.521 ila 34.711 | 34.757 ila 35.933 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.570 ila 0.593 | 0.580 ila 0.600 | 0.594 ila 0.602 | 0.600 ila 0.610 |
| Adım sınırının durdurduğu istek | 10 | 514.370 ila 520.456 | 522.161 ila 529.299 | 514.971 ila 517.280 | 525.097 ila 530.594 |

- **İkisi dışında her satır medyanda 0.1.16'nın aralığıyla örtüştü.** Tanılama mesajlı yanıt hemen
  altında kaldı, 10.359 ila 10.563 ms'ye karşı 10.289 ila 10.349 ms; iki sürümde de test sürecinin
  aynı kodu olan native `fib(27)` ise hemen üstünde, 0.570 ila 0.593 ms'ye karşı 0.594 ila 0.602 ms.
- **Bir düzenlemeden sonraki istek aralığın üst ucunda kaldı:** 7 satırlık program için 6.382 ila
  6.529 ms'ye karşı 6.503 ila 6.554 ms, 59 satırlık program için 7.995 ila 8.093 ms'ye karşı 8.069
  ila 8.233 ms. Her hazırlık artık sayfayı yorumlayıcının dışında çalışacak şeyler için denetler;
  aşağıdaki `interface` fazı bunun için iki programı yan yana koyar.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.16 medyan | 0.1.16 p95 | 0.1.17 medyan | 0.1.17 p95 | 0.1.17 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 67.062 ila 67.137 | 77.629 ila 78.374 | 67.027 ila 67.123 | 69.020 ila 78.322 | 79.093 ila 112.814 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.400 ila 0.429 | 0.540 ila 0.747 | 0.418 ila 0.432 | 0.728 ila 0.769 | 1.033 ila 1.343 |
| Depodan okunan liste | 300 | 0.374 ila 0.408 | 0.411 ila 0.461 | 0.381 ila 0.417 | 0.412 ila 0.470 | 0.473 ila 0.733 |

Adres yazıldıktan bir süre sonra gönderilen ilk istek, `pause` fazıyla ölçüldü: satır başına
`examples/calculator.rs` ile sunucunun 15 başlatılması.

| İlk istekten önceki bekleme | 0.1.16 medyan | 0.1.16 en düşük ve en yüksek | 0.1.17 medyan | 0.1.17 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 35.3 | 33.7 ila 955.6 | 35.3 | 34.1 ila 42.7 |
| 0.2 saniye | 26.7 | 25.5 ila 39.5 | 26.6 | 24.1 ila 39.1 |
| 0.5 saniye | 26.8 | 25.6 ila 29.2 | 27.0 | 25.6 ila 40.3 |
| 1.0 saniye | 27.6 | 25.8 ila 40.3 | 26.8 | 26.0 ila 41.5 |

- **İlk istek 0.1.16'daki kadar sürer,** medyanda en fazla 0.8 ms farkla. 0.1.16'nın duraklamasız
  bir ilk isteği 955.6 ms sürdü.

### 0.1.17'da sıradan sayfalar

Projenin test programları ve kabul örneği; her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma başına
2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.16 | İstek başına adım, 0.1.17 | 0.1.16 medyan | 0.1.17 medyan | 0.1.17 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.177 ila 0.191 | 0.165 ila 0.168 | 0.204 ila 0.226 | 0.03 ila 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.218 ila 0.232 | 0.215 ila 0.261 | 0.289 ila 0.336 | 0.32 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.326 ila 0.366 | 0.314 ila 0.332 | 0.370 ila 0.556 | 0.49 ila 0.50 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 ila 0.431 | 0.367 ila 0.414 | 0.407 ila 0.452 | 1.31 ila 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.381 ila 0.385 | 0.370 ila 0.408 | 0.468 ila 0.623 | 1.61 ila 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.472 ila 0.477 | 0.451 ila 0.456 | 0.500 ila 0.555 | 1.79 ila 1.92 |
| `system.rs` | 101 | 39,785 ila 39,915 | 39,743 ila 39,915 | 0.497 ila 0.538 | 0.485 ila 0.532 | 0.554 ila 0.574 | 1.26 ila 1.28 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 ila 0.871 | 0.823 ila 0.852 | 0.920 ila 1.006 | 4.37 ila 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.080 ila 1.089 | 1.044 ila 1.061 | 1.193 ila 1.253 | 5.13 ila 5.44 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.457 ila 3.498 | 3.359 ila 3.399 | 3.772 ila 4.472 | 24.76 ila 26.60 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.125 ila 9.247 | 8.687 ila 9.048 | 10.021 ila 10.326 | 77.77 ila 82.37 |

- **Altı program 0.1.16'nın aralığıyla örtüşür, beşi onun altında yanıt verir:** `doubled.rs` 0.177
  ila 0.191 ms'ye karşı 0.165 ila 0.168 ms ile, ve aralıkları 0.1.16'nınkilerin başladığı yerin
  altında biten `numbers.rs`, `collections.rs`, `math.rs` ve `integers.rs`. Her program aynı sayıda
  adım atar; `system.rs` iki sürümde de `HashMap`'ini rastgele baytlarla başlatır. Bu beşinin neden
  daha aşağıda kaldığı araştırılmadı.

### 0.1.17'da aynı çağrı dört yoldan

`interface` fazı, 0.1.2 bölümündeki gibi: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu ve
`rusterpret mcp` ile bir sunucu, 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs`, Python'daki bir istemci tarafından dört yoldan soruldu. Faz yalnızca yeni
programı ölçer. Geçişte 21:47'den 21:50'ye, başka süreçlerden 0.02 işlemcilik yükle çalıştı.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.341 ila 0.343 | 0.424 ila 0.448 | 0.755 ila 0.998 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.399 ila 0.473 | 0.432 ila 0.550 | 0.597 ila 0.801 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.431 ila 0.475 | 0.465 ila 0.561 | 0.647 ila 0.873 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.118 ila 0.138 | 0.126 ila 0.262 | 0.165 ila 0.317 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.592 ila 0.672 | 0.689 ila 0.727 | 1.201 ila 1.396 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.649 ila 0.650 | 0.749 ila 0.762 | 1.141 ila 1.223 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.678 ila 0.682 | 0.763 ila 0.782 | 1.327 ila 1.480 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.330 ila 0.337 | 0.360 ila 0.571 | 0.642 ila 0.738 |

Bir değişiklikten sonraki ilk istek, çalıştırma başına 200 değişiklik, kaydetme ve istek ayrı ayrı
ölçüldü:

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 7.095 ila 7.268 | 0.084 ila 0.099 | 2.447 ila 25.195 | 6.996 ila 7.156 |
| HTTP API | `/small` | 7.373 ila 7.425 | 0.392 ila 0.414 | 0.851 ila 21.805 | 6.984 ila 7.019 |
| HTTP üzerinden MCP | `/small` | 7.437 ila 7.798 | 0.413 ila 0.558 | 0.737 ila 0.799 | 7.001 ila 7.242 |
| standart girdi üzerinden MCP | `/small` | 6.859 ila 6.979 | 0.117 ila 0.119 | 4.758 ila 21.742 | 6.726 ila 6.853 |
| Tarayıcı | `/large` | 36.804 ila 37.362 | 0.211 ila 0.219 | 0.292 ila 0.425 | 36.596 ila 37.126 |
| HTTP API | `/large` | 37.460 ila 37.661 | 0.789 ila 0.799 | 1.063 ila 1.083 | 36.699 ila 36.866 |
| HTTP üzerinden MCP | `/large` | 37.327 ila 37.763 | 0.822 ila 0.834 | 1.082 ila 1.136 | 36.553 ila 36.930 |
| standart girdi üzerinden MCP | `/large` | 36.666 ila 37.119 | 0.232 ila 0.237 | 0.345 ila 0.429 | 36.425 ila 36.824 |

İki program sırayla, her biri üç çalıştırma, 22:46'dan 22:51'e, başka süreçlerden 0.02 işlemcilik
yükle: değişmemiş bir sayfa ve bir kaydetmeden sonraki istek.

| Ölçüm | Yol | Sayfa | 0.1.16 medyan | 0.1.16 p95 | 0.1.17 medyan | 0.1.17 p95 |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Değişmemiş bir sayfa | Tarayıcı | `/small` | 0.339 ila 0.424 | 0.436 ila 0.506 | 0.358 ila 0.453 | 0.410 ila 0.513 |
| Değişmemiş bir sayfa | HTTP API | `/small` | 0.458 ila 0.500 | 0.491 ila 0.580 | 0.436 ila 0.463 | 0.503 ila 0.538 |
| Değişmemiş bir sayfa | HTTP üzerinden MCP | `/small` | 0.444 ila 0.485 | 0.504 ila 0.557 | 0.483 ila 0.486 | 0.556 ila 0.560 |
| Değişmemiş bir sayfa | standart girdi üzerinden MCP | `/small` | 0.139 ila 0.151 | 0.148 ila 0.267 | 0.148 ila 0.150 | 0.162 ila 0.301 |
| Değişmemiş bir sayfa | Tarayıcı | `/large` | 0.615 ila 0.674 | 0.683 ila 0.734 | 0.610 ila 0.612 | 0.688 ila 0.702 |
| Değişmemiş bir sayfa | HTTP API | `/large` | 0.681 ila 0.737 | 0.913 ila 0.938 | 0.671 ila 0.672 | 0.839 ila 0.916 |
| Değişmemiş bir sayfa | HTTP üzerinden MCP | `/large` | 0.706 ila 0.707 | 0.808 ila 0.822 | 0.699 ila 0.705 | 0.800 ila 0.957 |
| Değişmemiş bir sayfa | standart girdi üzerinden MCP | `/large` | 0.343 ila 0.351 | 0.580 ila 0.617 | 0.334 ila 0.342 | 0.571 ila 0.824 |
| Bir kaydetmeden sonraki istek | Tarayıcı | `/small` | 6.881 ila 7.167 | 7.553 ila 8.354 | 7.092 ila 7.239 | 8.088 ila 8.822 |
| Bir kaydetmeden sonraki istek | HTTP API | `/small` | 7.059 ila 7.166 | 7.467 ila 8.002 | 7.223 ila 7.275 | 7.986 ila 8.076 |
| Bir kaydetmeden sonraki istek | HTTP üzerinden MCP | `/small` | 6.979 ila 7.231 | 7.481 ila 8.155 | 7.269 ila 7.335 | 8.148 ila 8.257 |
| Bir kaydetmeden sonraki istek | standart girdi üzerinden MCP | `/small` | 6.650 ila 6.727 | 7.542 ila 8.412 | 6.805 ila 6.873 | 7.760 ila 9.258 |
| Bir kaydetmeden sonraki istek | Tarayıcı | `/large` | 36.241 ila 37.075 | 42.765 ila 43.872 | 36.799 ila 37.036 | 43.666 ila 45.181 |
| Bir kaydetmeden sonraki istek | HTTP API | `/large` | 36.505 ila 36.871 | 48.155 ila 49.829 | 36.638 ila 36.842 | 43.825 ila 50.150 |
| Bir kaydetmeden sonraki istek | HTTP üzerinden MCP | `/large` | 36.646 ila 37.034 | 45.499 ila 46.630 | 36.492 ila 37.210 | 44.016 ila 49.794 |
| Bir kaydetmeden sonraki istek | standart girdi üzerinden MCP | `/large` | 36.186 ila 36.489 | 40.093 ila 42.307 | 36.237 ila 36.682 | 42.401 ila 45.053 |

- **Küçük sayfanın bir değişikliğinden sonra istek her yoldan 0.1.16'dakinden 0.1 ila 0.2 ms daha
  uzun sürer,** 6.650 ila 7.231 ms'ye karşı 6.805 ila 7.335 ms, ve dört yolun üçünde iki programın
  aralıkları örtüşmez. Bu, her hazırlıkta sayfanın denetimidir.
- **Büyük sayfa bir değişiklikten sonra her yoldan 0.1.16'nın aralığıyla örtüşür,** değişmemiş küçük
  bir sayfa da öyle. Değişmemiş büyük bir sayfa her yoldan 0.1.16'nın hemen altında kaldı, en fazla
  0.07 ms farkla.
- **Geçişte bir kaydetme medyanda 0.08 ila 0.83 ms sürdü, küçük sayfanın tek tek kaydetmeleri ise
  25.2 ms'ye kadar.** 0.1.16 geçişinin karşılaştığı, medyanda yaklaşık 20 ms'lik kaydetme geri
  gelmedi.

### 0.1.17'da playground

`playground` fazı, 0.1.13 bölümündeki gibi, üç çalıştırma; her biri sınırsız 15 oturum için bir
playground, önizlemeleri ikinci bir portta. Sayfa 124 satırlık `examples/playground/index.rs`'dir.
Çalıştırmalar başka süreçlerden 0.02 ila 0.03 işlemcilik yükle karşılaştı.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 8.044 ila 8.795 | 8.787 ila 9.511 | 8.963 ila 10.968 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 72.181 ila 74.275 | 75.027 ila 87.610 | 82.145 ila 89.599 |
| Değişmemiş bir önizleme | 2000 | 0.434 ila 0.539 | 0.534 ila 0.741 | 1.088 ila 1.362 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 23.632 ila 24.174 | 26.953 ila 29.178 | 35.045 ila 106.459 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 11.059 ila 11.641 | 12.158 ila 12.257 | 12.328 ila 12.989 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 71.954 ila 73.544 | 77.569 ila 85.327 | 85.904 ila 88.903 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.404 ila 0.431 | 0.489 ila 0.509 | 0.897 ila 0.967 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.391 ila 23.504 | 24.863 ila 26.132 | 33.061 ila 37.038 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.4 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.6 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 129.0 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 143.6 ila 158.5 MiB |
| 15 oturumla playground'un kendisi | 1 | 29.1 ila 29.3 MiB |

- **Bir oturum 8.0 ila 8.8 ms'de başlar,** 0.1.16 bölümündeki 7.9 ila 8.8 ms'ye karşı; ilk
  önizlemesi 71.5 ila 73.7 ms'ye karşı 72.2 ila 74.3 ms sürer. Önizleme gösterene kadar bir kaydetme
  24.2 ila 25.2 ms'ye karşı 23.6 ila 24.2 ms, `serve`'den aynı sayfa aynı çalıştırmalarda 23.4 ila
  23.5 ms sürdü.
- **Bir oturum ilk önizlemesinden sonra iki sürecinde 129.0 MiB tutar,** 0.1.16'dakinden 0.8 ila 0.9
  MiB fazla: sunucu 32.1 MiB'a karşı 32.4 MiB, analiz süreci 96.1 ila 96.2 MiB'a karşı 96.6 MiB. 200
  kaydetmeden sonra bir oturum iki çalıştırmada 143.6 ve 144.1 MiB, birinde 158.5 MiB tuttu;
  0.1.16'da 142.7 ila 142.9 MiB idi.

### 0.1.17'da crates.io'dan bir kütüphaneyle bir proje

`crates` fazı, 0.1.15 bölümündeki gibi, geçişte 21:51'den 21:52'ye üç çalıştırma, başka süreçlerden
0.02 ila 0.03 işlemcilik yükle.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 476.04 ila 484.95 |  |  |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 467 ila 476 |  |  |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 276.97 ila 289.56 | 284.39 ila 291.94 |  |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 265 ila 274 | 269 ila 281 |  |
| Değişmemiş bir istek | 2000 | 0.39 ila 0.51 | 0.48 ila 0.59 | 36.82 ila 37.71 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 7.52 ila 7.72 | 8.29 ila 9.29 | 11.07 ila 36.07 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 272.87 ila 275.27 | 279.98 ila 285.52 | 286.13 ila 290.49 |

Aynı fazın üç programla sırayla, her biri üç çalıştırmayla alınan medyanları, 2026-12-06'da
04:21'den 04:22'ye, sonuç klasörü checkout'un dışında ve başka süreçlerden 0.01 ila 0.02 işlemcilik
yükle: 0.1.16, 0.1.17 ve 0.1.17 kodunun `cargo config get env` çağrısı olmayan bir derlemesi.

| Ölçüm, medyan | 0.1.16 | 0.1.17 | Çağrı olmadan 0.1.17 |
| --- | ---: | ---: | ---: |
| Proje üzerindeki ilk başlatma | 454.77 ila 499.39 | 468.43 ila 478.85 | 466.18 ila 487.76 |
| Aynı proje üzerinde sonraki başlatmalar | 267.21 ila 272.82 | 273.82 ila 285.10 | 263.32 ila 271.56 |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 256 ila 259 | 265 ila 271 | 255 ila 259 |
| Değişmemiş bir istek | 0.38 ila 0.39 | 0.38 ila 0.50 | 0.39 ila 0.51 |
| Sayfanın bir değişikliğinden sonra kaydetme ve `GET` | 7.13 ila 7.21 | 7.24 ila 7.77 | 7.30 ila 7.52 |
| `Cargo.toml` dosyasının bir değişikliğinden sonra kaydetme ve `GET` | 263.63 ila 264.40 | 273.18 ila 276.23 | 262.06 ila 265.42 |

- **Sonraki bir başlatma ve `Cargo.toml` değişikliği 0.1.16'dakinden yaklaşık 10 ms daha uzun
  sürer,** yüzde 3 ila 4: 267.21 ila 272.82 ms'ye karşı 273.82 ila 285.10 ms ve 263.63 ila 264.40
  ms'ye karşı 273.18 ila 276.23 ms. 0.1.17'den beri arayüzü olmayan bir sunucu, bağımlılıkların her
  hazırlığında cargo'ya yapılandırmasının `env` tablosunu sorar; bu, cargo'nun bir süreci daha
  demektir ve `[env]` içindeki bir adı soran sayfa reddedilsin, `cargo run` ile olandan başka bir
  değer almasın diye yapılır. Bu çağrı olmayan derleme 0.1.16'nın sürelerine ulaşır, 263.32 ila
  271.56 ms ve 262.06 ila 265.42 ms.
- **Sayfanın bir değişikliği 7.24 ila 7.77 ms sürer,** 0.1.16 için 7.13 ila 7.21 ms'ye karşı. Çağrı
  olmayan derleme 7.30 ila 7.52 ms sürdü; yani sayfanın bir değişikliğinin ödediği şey bu çağrı
  değildir.
- **Proje üzerindeki ilk başlatma** 455 ila 499 ms'ye karşı 468 ila 479 ms sürdü.
- **Ondan önce ölçülen iki çift aynı tabloyu verdi,** sonuç klasörü checkout'un içindeyken:
  2026-12-05'te 23:10'da 0.1.16 ve 0.1.17, sonraki bir başlatma için 265.00 ila 271.10 ms ve 274.68
  ila 279.43 ms ile, ve 2026-12-06'da 03:42'de 0.1.17 ile çağrı olmayan derleme, 275.34 ila 283.36
  ms ve 267.07 ila 273.95 ms ile (ham çıktı klasöründeki `side-by-side-22-50/` ve
  `crates-without-env/`).

### 0.1.17'de kendi kütüphanelerin

`research/2026-12-05-local-library/probe.py`, 2026-12-05'te 21:14'ten 21:16'ya, 0.7 ila 1.2 yükte,
release derlemeleri, her türden 40 istek, art arda, her değişiklik isteğinden hemen önce yazıldı,
program başına bir çalıştırma. 0.1.17'nin kodu `e8ab26d` ile yan yana konur, çünkü 0.1.16 yerel
kütüphaneli hiçbir projeyi sunmaz. Her yanıt `cargo run`'ın yazdırdığı değerle karşılaştırıldı.

| Değişiklikten yanıta | 0.1.17 medyan | 0.1.17 p95 | `e8ab26d` medyan | `e8ab26d` p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, değişmemiş istek | 0.5 | 0.7 | 0.4 | 0.6 |
| `project/`, kütüphanenin bir fonksiyonunun değişmesi | 16.3 | 18.3 | 16.4 | 20.2 |
| `project/`, sayfanın değişmesi | 10.0 | 10.3 | 9.8 | 10.3 |
| `project/`, `Cargo.toml` değişikliği, cargo ile | 202.0 | 210.6 | 202.2 | 208.0 |
| 400 fonksiyonlu bir kütüphane, sayfa 200'ünü çağırır: bir fonksiyonun değişmesi | 100.6 | 112.5 | 100.1 | 111.1 |
| Aynısı, sayfanın değişmesi | 18.5 | 19.2 | 18.5 | 19.6 |
| `pxfm` 0.1.30 (3,715 KiB Rust) içeren bir sayfa, sayfanın değişmesi | 9.0 | 12.7 | 8.9 | 9.9 |
| `linux-raw-sys` 0.12.1 (16,495 KiB) içeren bir sayfa, sayfanın değişmesi | 8.4 | 9.3 | 9.1 | 9.9 |

Sunucunun bir başlatılmasından sonraki ilk istek, 15 başlatmanın medyanı, iki programla sırayla iki
turda, 2026-12-06'da 04:10'da, 1.7 ila 2.2 yükte:

| Bir başlatmadan sonraki ilk istek | 0.1.17 | `e8ab26d` |
| --- | ---: | ---: |
| `pxfm` 0.1.30 içeren bir sayfa | 315.8 ve 317.3 | 276.9 ve 277.4 |
| `linux-raw-sys` 0.12.1 içeren bir sayfa | 265.7 ve 265.9 | 260.6 ve 260.0 |

- **Bir değişiklik denetimlerden önceki kadar sürer.** İlk tablonun her medyanı `e8ab26d`'den en
  fazla 1 ms uzaktadır; `pxfm` ile p95 2.8 ms daha yukarıdadır.
- **Bir başlatmadan sonraki ilk istek bir crate'in denetimini bir kez öder:** `pxfm` ile 39 ila 40
  ms, `linux-raw-sys` ile 5 ila 6 ms. Denetim crate'in her fonksiyonunun MIR'ını sorar ve analiz
  süreci sonucunu crate hash'i altında saklar.
- **Bu önbellek olmadan** `pxfm` içeren sayfanın bir değişikliği 9.0 ms değil 39.6 ms,
  `linux-raw-sys` ile 8.9 ms değil 18.0 ms sürdü (`results/check-without-cache.txt`), çünkü her
  hazırlık her crate'i yeniden denetliyordu.
- **Bir kütüphanenin değişikliğinin maliyeti, sayfanın ondan ne kullandığına bağlıdır.** Hazırlıklar
  arasında yerel bir kütüphaneden hiçbir şey saklanmaz; bu yüzden her hazırlık sayfanın kullandığını
  yeniden çevirir: sayfanın 200'ünü çağırdığı 400 fonksiyonlu bir kütüphanede, kütüphanenin bir
  değişikliği için 100.6 ms ve sayfanın bir değişikliği için 18.5 ms.

| Yerleşik bellek, 400 fonksiyonlu bir kütüphane | Sunucu | Analiz süreci |
| --- | ---: | ---: |
| İlk istekten sonra 0.1.17 | 33,780 KiB | 105,348 KiB |
| Bir fonksiyonun 100 değişikliğinden sonra 0.1.17 | 34,560 KiB | 133,768 KiB |
| 1,000 değişiklikten sonra 0.1.17 | 34,756 KiB | 135,212 KiB |
| `e8ab26d`, ilk istekten sonra ve 100 değişiklikten sonra | 33,688 ve 34,468 KiB | 104,264 ve 135,296 KiB |
| Aynı çalıştırmada 0.1.17, ilk istekten sonra ve 100 değişiklikten sonra | 33,872 ve 34,652 KiB | 98,492 ve 134,236 KiB |

- **Analiz süreci ilk 100 değişiklikte 133,768 ila 135,296 KiB'a büyür, sonrasında neredeyse hiç;**
  `e8ab26d`'de de 0.1.17'de de böyledir, yani denetimler ve onların önbelleği bunu değiştirmez.
  Nedeni araştırılmadı. Analiz sürecinin sakladığı kütüphane fonksiyonları 980'de kaldı ve hiçbir
  yanıt yanlış değildi.

### 0.1.17'da Linux'ta sıfırdan bir kurulum

`install` fazı, üç çalıştırma, 0.1.7 altında anlatıldığı gibi, 2026-12-06'da 04:12'den 04:16'ya,
kodu son kod olan `e222cae` üzerindeki checkout'tan, 0.54 ila 2.05 yükte; `measure.py`'nin 0.9'un
altında bir yük için üç beklemesinin hepsi ona ulaştı. Her yanıt durumu, sürümü, nasıl hazırlandığı
ve gövdesi için denetlendi. Bu, fazın üçüncü geçişidir; ondan önceki ikisi tabloların altında
anılır.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.8 s | 0.6 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 21.0 s | 19.6 s | 19.4 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 11.8 s | 11.8 s | 11.3 s |
| Kurulu komutun boyutu | 2,151,264 bayt | 2,151,264 bayt | 2,151,304 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.59 s | 14.51 s | 14.41 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.59 s | 14.50 s | 14.40 s |
| Sonrasında önbellek klasörünün boyutu | 105,776,010 bayt | 105,776,401 bayt | 105,776,139 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 114.06 ms | 113.44 ms | 110.54 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.41 ila 31.09 | 31.88 ila 41.76 | 48.38 ila 50.31 | 52.08 ila 54.32 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.287 ila 0.300 | 0.364 ila 0.377 | 0.429 ila 0.516 | 0.475 ila 0.573 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.395 ila 6.450 | 8.466 ila 9.910 | 22.792 ila 23.135 | 24.164 ila 25.724 |
| Kaydetmenin kendisi | 200 | 0.152 ila 0.155 | 171.392 ila 351.857 | 0.079 ila 0.186 | 0.228 ila 0.250 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.571 ila 6.608 | 179.507 ila 360.234 | 22.925 ila 23.315 | 24.422 ila 29.883 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.8 ila 92.9 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 152.4 ila 161.0 MiB |  |

- **Tek seferlik kurulum 45.8 ila 48.2 saniye sürdü,** 0.1.16'daki 46.0 ila 48.4 saniyeye karşı:
  toolchain 20.6 ila 22.6 s'ye karşı 19.4 ila 21.0 s, derleme 10.3 ila 10.4 s'ye karşı 11.3 ila 11.8
  s ve ilk başlatma 14.3 ila 14.6 s'ye karşı 14.4 ila 14.6 s. Kurulan komut 2,151,264 ila 2,151,304
  bayttır, 0.1.16'dan 201,456 ila 201,656 bayt fazla.
- **Bir değişiklikten sonraki ilk istek, kaydetmenin sonundan itibaren sayıldığında,
  `examples/calculator.rs` için 6.2 ila 6.8 ms'ye karşı 6.40 ila 6.45 ms,** `examples/vorgaenge`
  için 22.5 ila 23.1 ms'ye karşı 22.8 ila 23.1 ms sürdü. Her çalıştırmanın ilk sayfası olan küçük
  dosyanın kaydedilmesi medyanda 0.15 ms, p95'te 171 ila 352 ms sürdü; 0.1.16 bölümünde p95'i 47 ila
  470 ms sürmüştü.
- **İlk geçiş, 2026-12-05'te 21:52'den 22:11'e,** 0.12 ila 1.39 yükte, yavaş bir indirmeyle
  karşılaştı: rustup 34.3 ila 155.7 s, toolchain 81.0 ila 558.1 s sürdü. Sonuç klasörü checkout'un
  içindeydi ve toolchain'i 1,551,792,329 bayttı, 24,708,217 fazla; bu, 274 bayt farkla rustfmt ve
  clippy bileşenlerinin boyutudur; checkout'un `rust-toolchain.toml` dosyası ikisini de geliştirme
  için adlandırır. Onları hangi adımın kurduğu belirlenmedi. Klasör checkout'un dışındayken, önceki
  her bölümdeki gibi, toolchain yeniden 1,527,084,112 bayttır. İstekleri tabloyla uyuşur: bir
  değişiklikten sonraki ilk istek, kaydetmenin sonundan itibaren 6.4 ila 6.7 ms ve 23.0 ila 23.5 ms
  sürdü.
- **İkinci geçiş, 2026-12-06'da 03:43'ten 03:54'e,** ikinci ve üçüncü çalıştırmasını makinenin başka
  bir projesi derleme yaparken, 7.46'ya varan yükte yaptı ve esas alınmaz: üçüncü çalıştırmasının
  ilk başlatması 20.34 s, küçük dosyanın kaydedilmesi orada medyanda 18.5 ms sürdü. İlk
  çalıştırması, 0.86 ila 2.11 yükte, kurulumun dört adımı için 0.6 s, 21.1 s, 11.5 s ve 14.26 s
  sürdü.

### 0.1.17'da ilk başlatma ve boyut

| Ölçüm | 0.1.16 | 0.1.17 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.48 ila 14.78 s | 14.39 ila 14.75 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | kurulduğu haliyle 1,945,224 bayt | 2,141,872 bayt |
| temiz bir target dizininden `cargo build --release` | 0.1.16 bölümünde 10.42 s | 11.59 s, 0.9 yükte |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 792,072 bayt | 792,072 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 34.3 ila 34.4 MiB | 34.6 ila 36.5 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 34.3 ila 34.4 MiB | 34.6 ila 36.5 MiB |

İki sürümün ilk başlatmaları örtüşür ve hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde
10.1 daha büyüktür, kurulduğu haliyle 0.1.16'dan 196,648 bayt fazla; bir seçeneği değerinden
ayırmayı da yapan son kod ise 2,146,264 bayt verir, yüzde 10.3 fazla; 0.1.17 yerel kütüphanelerin
planını ve derlenmesini, cargo'nun bir pakete verdiği ortamı ve bu bölümün başında adı geçen
denetimleri ekler. Benchmark'ın 2,000 hazırlaması boyunca sunucu iki sürümde de büyümedi. Bu
çalıştırmalarda 0.1.16 için 34.3 ila 34.4 MiB'a ve 0.1.16 bölümündeki 34.2 ila 36.2 MiB'a karşı 34.6
ila 36.5 MiB tuttu.

### Memory with 24 pages in 0.1.17

`pages` fazı, 0.1.4 bölümündeki gibi, sürüm başına bir çalıştırma, 21:47'de.

| Okuma anı | 0.1.16, sunucu | 0.1.17, sunucu | 0.1.16, analiz süreci | 0.1.17, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.8 MiB | 27.1 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 75.9 MiB | 76.0 MiB | 127.4 MiB | 121.7 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.1 MiB | 82.1 MiB | 129.5 MiB | 125.0 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 133.7 MiB | 134.0 MiB |

- **Sunucu 0.1.16'daki kadar bellek alır.** Analiz süreci ikinci değişiklikten sonra 133.7 MiB'a
  karşı 134.0 MiB'da biter; 24 sayfadan sonra bu çalıştırmada 0.1.16'nın 5.7 MiB altında kaldı.
  Sürüm başına bir çalıştırma ikisini ayırmaz.

## 0.1.16

2026-12-05'te, 0.0.3 altında anlatılan Linux makinesinde, aynı toolchain ile ölçüldü. Bir isteğin
yolunda değişen: analiz, derleyicinin uyarılarını ve tanılama mesajlarını metinlerinin yanında veri
olarak kaydeder ve arayüzün yanıtları onları taşır. Makine, 0.1.15'in tabloları ölçüldükten sonra,
2026-12-05 05:31'de yeniden başlatıldı. Bu yüzden 0.1.16, `measure.py`'nin iki programı da
çalıştırdığı yerlerde, yani benchmark'ta ve `starts`, `pause` ile `pages` fazlarında 0.1.15 ile
sırayla karşılaştırılır; `interface` ve `playground` için 0.1.15'in aynı günkü çalıştırmalarıyla,
`crates` ve `install` için 0.1.15'in bölümüyle karşılaştırılır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-12-05 05:31'deki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,945,056 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.15, 1,881,296 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | tek geçiş, 16:42'den 17:34'e, günlüğünün satırlarında 1.17 ila 4.47 yükte; `measure.py`'nin 0.9'un altında bir yük için 25 beklemesinin hiçbiri ona ulaşmadı. Başka bir ajanın bir Miri çalıştırması benchmark sırasında yaklaşık bir işlemci aldı: benchmark'ın tutulan çalıştırmaları 1.02 ila 1.08 işlemcilik başka süreçlerle karşılaştı, sonraki fazlar 0.10 ila 0.14; `crates` fazı 19:20'den 19:21'e yeniden tek başına, 0.85 ila 0.91 yükte, yalnızca `interface` fazını değiştiren `2c629d6` sürümündeki `measure.py` ile |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, depodaki `measure.py` ile, programı yayımlanan program olan `a97e2db`
commit'i üzerinde ölçüldü. Her tablo, bir sütun aksini söylemedikçe milisaniye cinsinden, üç
çalıştırmanın en düşük ve en yüksek değerini verir; bunun dışında kalanlar, çalıştırma başına bir
değerle tek seferlik kurulum tablosu, satır başına 15 başlatmayla `pause` fazının tablosu ve sürüm
başına bir çalıştırmayla 24 sayfalık tablodur. Hazırlanmış kütüphaneler, benchmark'ın her
çalıştırmasından önce sayfa önbelleğinden çıkarıldı. `written`, `older_written`, `reread`, `long` ve
`endurance` fazları, 0.1.15'teki gibi çalışmadı. Geçişin ve ondan sonraki çalıştırmaların ham
çıktısı `research/2026-12-05-0.1.16/measurement/` içindedir.

### 0.1.16'da istekler

`tests/acceptance.rs` benchmark'ı, 0.1.15'e karşı üç ve 0.1.16'ya karşı üç çalıştırma, sırayla, her
biri başka süreçlerden yaklaşık bir işlemcilik yükle.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.15 medyan | 0.1.15 p95 | 0.1.16 medyan | 0.1.16 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.529 ila 7.338 | 7.566 ila 10.901 | 6.507 ila 7.015 | 10.617 ila 11.100 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 35.191 ila 37.377 | 50.419 ila 51.073 | 35.823 ila 36.272 | 50.349 ila 53.149 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.156 ila 0.205 | 0.194 ila 0.246 | 0.146 ila 0.199 | 0.187 ila 0.236 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.349 ila 6.622 | 7.412 ila 8.525 | 6.462 ila 6.525 | 8.189 ila 9.051 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.059 ila 8.308 | 9.738 ila 11.266 | 8.262 ila 8.337 | 9.706 ila 12.083 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.335 ila 10.466 | 11.600 ila 22.417 | 10.454 ila 10.640 | 12.465 ila 15.906 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 37.122 ila 40.669 | 47.149 ila 50.271 | 37.627 ila 39.133 | 47.413 ila 49.686 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.496 ila 25.659 | 33.707 ila 36.199 | 25.471 ila 25.541 | 27.134 ila 33.381 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.721 ila 34.148 | 34.965 ila 35.206 | 33.926 ila 34.404 | 35.578 ila 41.065 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.601 ila 0.615 | 0.611 ila 0.630 | 0.607 ila 0.633 | 0.615 ila 0.643 |
| Adım sınırının durdurduğu istek | 10 | 520.766 ila 524.282 | 526.133 ila 537.256 | 520.962 ila 535.270 | 529.731 ila 560.337 |

- **Her satır 0.1.15'in aralığıyla örtüştü.** Hazırlanmış 7 satırlık bir sayfanın isteği medyanda
  0.156 ila 0.205 ms'ye karşı 0.146 ila 0.199 ms sürdü, onun bir değişikliğinden sonraki ilk istek
  6.35 ila 6.62 ms'ye karşı 6.46 ila 6.53 ms.
- **Tanılama mesajlı yanıt üst uçta kaldı:** 10.335 ila 10.466 ms'ye karşı 10.454 ila 10.640 ms.
  Analizin artık tanılama mesajının verilerini kaydettiği yol budur.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.15 medyan | 0.1.15 p95 | 0.1.16 medyan | 0.1.16 p95 | 0.1.16 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 67.063 ila 67.082 | 78.150 ila 89.571 | 67.054 ila 67.057 | 68.307 ila 78.387 | 91.014 ila 133.961 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.394 ila 0.421 | 0.481 ila 0.675 | 0.416 ila 0.427 | 0.506 ila 0.709 | 0.905 ila 1.124 |
| Depodan okunan liste | 300 | 0.373 ila 0.386 | 0.395 ila 0.671 | 0.365 ila 0.391 | 0.384 ila 0.679 | 0.473 ila 0.728 |

Adres yazıldıktan bir süre sonra gönderilen ilk istek, `pause` fazıyla ölçüldü: satır başına
`examples/calculator.rs` ile sunucunun 15 başlatılması.

| İlk istekten önceki bekleme | 0.1.15 medyan | 0.1.15 en düşük ve en yüksek | 0.1.16 medyan | 0.1.16 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 41.3 | 33.5 ila 1340.4 | 36.0 | 33.5 ila 43.9 |
| 0.2 saniye | 27.0 | 24.9 ila 41.8 | 26.5 | 25.5 ila 42.3 |
| 0.5 saniye | 26.4 | 24.6 ila 39.4 | 26.7 | 25.4 ila 41.9 |
| 1.0 saniye | 26.5 | 25.5 ila 43.6 | 26.3 | 25.1 ila 41.9 |

- **İlk istek 0.1.15'teki kadar sürer,** medyanda en fazla 0.5 ms farkla; bunun dışında kalan
  duraklamasız satırda 0.1.15'in bir ilk isteği 1340.4 ms sürdü ve medyanı 41.3 ms'de kaldı.

### 0.1.16'da sıradan sayfalar

Projenin test programları ve kabul örneği; her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma başına
2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.15 | İstek başına adım, 0.1.16 | 0.1.15 medyan | 0.1.16 medyan | 0.1.16 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.170 ila 0.206 | 0.149 ila 0.171 | 0.171 ila 0.233 | 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.226 ila 0.267 | 0.224 ila 0.261 | 0.294 ila 0.330 | 0.38 ila 0.39 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.331 ila 0.339 | 0.328 ila 0.338 | 0.543 ila 0.574 | 0.51 ila 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.387 ila 0.422 | 0.376 ila 0.417 | 0.647 ila 0.660 | 1.34 ila 1.40 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.368 ila 0.417 | 0.374 ila 0.414 | 0.425 ila 0.623 | 1.65 ila 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.464 ila 0.502 | 0.463 ila 0.468 | 0.712 ila 0.806 | 1.92 ila 1.99 |
| `system.rs` | 101 | 39,775 ila 39,959 | 39,775 ila 39,915 | 0.505 ila 0.528 | 0.496 ila 0.505 | 0.669 ila 0.871 | 1.33 ila 1.36 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 ila 0.867 | 0.857 ila 0.868 | 0.951 ila 0.952 | 4.64 ila 4.79 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.042 ila 1.096 | 1.050 ila 1.098 | 1.153 ila 1.248 | 5.29 ila 5.60 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.422 ila 3.481 | 3.317 ila 3.437 | 3.945 ila 4.247 | 26.51 ila 27.24 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.945 ila 9.015 | 8.887 ila 9.213 | 10.125 ila 10.424 | 88.89 ila 90.29 |

- **Her program 0.1.15'in aralıkları içinde yanıt verir ya da onlarla örtüşür,** aynı adım sayısıyla;
  `system.rs` iki sürümde de `HashMap`'ini rastgele baytlarla başlatır.

### 0.1.16'da aynı çağrı dört yoldan

`interface` fazı, 0.1.2 bölümündeki gibi: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu ve
`rusterpret mcp` ile bir sunucu; 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs`, Python'daki bir istemci tarafından dört yoldan sorgulandı. Faz yalnızca yeni
programı ölçer. Geçişte 17:15'ten 17:20'ye, başka süreçlerden 0.10 ila 0.12 işlemcilik yükle çalıştı.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.295 ila 0.374 | 0.351 ila 0.401 | 0.794 ila 0.915 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.384 ila 0.389 | 0.397 ila 0.414 | 0.715 ila 0.816 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.408 ila 0.410 | 0.423 ila 0.450 | 0.738 ila 0.853 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.114 ila 0.123 | 0.198 ila 0.239 | 0.276 ila 0.323 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.553 ila 0.554 | 0.582 ila 0.595 | 1.141 ila 1.374 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.587 ila 0.588 | 0.611 ila 0.629 | 1.227 ila 1.389 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.617 ila 0.619 | 0.645 ila 0.675 | 1.130 ila 1.220 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.295 ila 0.313 | 0.329 ila 0.570 | 0.401 ila 0.849 |

Bir değişiklikten sonraki ilk istek, geçişte, ölçüldüğü gibi:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 23.330 ila 25.822 | 37.450 ila 47.108 | 59.595 ila 85.128 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 24.287 ila 25.771 | 41.891 ila 45.544 | 58.460 ila 98.668 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 23.159 ila 24.930 | 38.417 ila 48.548 | 66.236 ila 375.909 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 20.314 ila 23.596 | 33.916 ila 36.992 | 51.522 ila 56.091 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 37.076 ila 37.229 | 43.454 ila 49.564 | 51.542 ila 258.187 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.472 ila 37.740 | 47.529 ila 50.064 | 54.724 ila 299.986 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.672 ila 37.876 | 46.853 ila 49.948 | 52.416 ila 202.844 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.439 ila 36.632 | 42.009 ila 43.638 | 46.528 ila 269.204 |

- **Küçük sayfanın bir değişikliğinden sonra geçiş 20.3 ila 25.8 ms sürdü;** 0.1.15 aynı gün 6.13 ila
  6.78 ms, kendi bölümünde 6.76 ila 7.58 ms sürmüştü. Büyük sayfa 34.0 ila 34.7 ms ve 36.6 ila 37.7
  ms'ye karşı 36.4 ila 37.9 ms sürdü. Değişmemiş bir sayfa 0.1.15'in aralıklarıyla örtüştü.
- **Aynı program geçişten sonraki hiçbir çalıştırmada daha yavaş değildi.** İki program yan yana,
  100 değişiklikli aynı döngüde, 17:36'da: küçük sayfa 0.1.15 için 6.84 ila 7.14 ms, 0.1.16 için
  6.84 ila 7.07 ms; büyük sayfa 37.4 ila 40.8 ms ve 36.6 ila 37.9 ms. Faz tek başına 17:40'ta,
  `pages` ve `interface` fazları 17:47'de, `starts`, `pause`, `pages` ve `interface` 17:57'de, her
  biri üç çalıştırmayla: küçük sayfa her yolda 6.66 ila 7.69 ms, büyük sayfa 37.0 ila 42.7 ms. Bu
  çalıştırmalar başka süreçlerden 0.94 ila 1.23 işlemcilik yükle, geçişten daha fazlasıyla
  karşılaştı.
- **`interface` fazı kaydetmeyi ve isteği birlikte ölçtü.** Aynı geçişin `install` fazı onları ayrı
  ölçer, o da `examples/calculator.rs` ile: 17:28'deki ilk çalıştırmasında yalnız kaydetme medyanda
  19.694 ms, ondan sonraki istek 6.801 ms sürdü; 17:30 ve 17:32'deki çalıştırmalarında kaydetme
  0.159 ve 0.152 ms sürdü. 17:25'ten 17:27'ye çalışan `crates` fazı, 6 satırlık bir sayfanın bir
  kaydedilmesi ve bir `GET` isteği için 0.1.15'teki 7.03 ila 7.08 ms'ye karşı 22.04 ila 24.79 ms
  sürdü. Farkı `interface` fazının kendisinde kaydetmenin yaptığı, bu fazlardan çıkarılan bir
  sonuçtur, o fazın bir ölçümü değildir. Küçük bir dosyanın kaydedilmesinin bu zaman diliminde neden
  yaklaşık 20 ms sürdüğü belirlenmedi.

O zamandan beri faz, kaydetmeyi ve isteği ayrı ölçer, iki sunucunun günlüklerini saklar ve diskteki
baskıyı `/proc/pressure/io`'dan kaydeder. `measure.py`, kısaltan, yazan ve senkronizasyon olmadan
kapatan `Path.write_text` ile kaydeder; arayüzün `write` işlemi `truncate` ile açar ve `sync_all`
olmadan yazar. Bununla yalnız bu fazın bir çalıştırması, 18:21'den 18:31'e, başka süreçlerden 1.02
ila 1.03 işlemcilik yükle ve çalıştırma başına bir sürecin diski beklediği 12 ila 17 ms ile:

| Yol | Sayfa | Değişiklikten yanıta, medyan | Bundan kaydetme, medyan | Kaydetme, en yüksek | Bundan istek, medyan |
| --- | --- | ---: | ---: | ---: | ---: |
| Tarayıcı | `/small` | 6.854 ila 7.186 | 0.109 ila 0.137 | 0.217 ila 25.263 | 6.741 ila 7.051 |
| HTTP API | `/small` | 6.907 ila 7.578 | 0.379 ila 0.536 | 0.706 ila 18.218 | 6.529 ila 7.044 |
| HTTP üzerinden MCP | `/small` | 6.929 ila 7.614 | 0.393 ila 0.537 | 0.749 ila 29.651 | 6.520 ila 7.072 |
| standart girdi üzerinden MCP | `/small` | 6.665 ila 6.748 | 0.125 ila 0.131 | 0.229 ila 26.334 | 6.504 ila 6.606 |
| Tarayıcı | `/large` | 37.205 ila 40.264 | 0.162 ila 0.217 | 0.300 ila 1.264 | 36.965 ila 40.033 |
| HTTP API | `/large` | 36.836 ila 37.534 | 0.712 ila 0.831 | 1.027 ila 1.116 | 36.132 ila 36.741 |
| HTTP üzerinden MCP | `/large` | 37.108 ila 37.623 | 0.773 ila 0.861 | 1.050 ila 13.225 | 36.327 ila 36.739 |
| standart girdi üzerinden MCP | `/large` | 40.112 ila 40.811 | 0.239 ila 0.247 | 0.389 ila 0.718 | 39.836 ila 40.588 |

- **Bu çalıştırmada bir kaydetme medyanda yaklaşık 0.1 ila 0.9 ms sürdü, küçük sayfanın tek tek
  kaydetmeleri ise 18 ila 29 ms'ye kadar.**

### 0.1.16'da playground

`playground` fazı, 0.1.13 bölümündeki gibi, üç çalıştırma; her biri sınırsız 15 oturum için bir
playground, önizlemeleri ikinci bir portta. Sayfa 124 satırlık `examples/playground/index.rs`'dir.
Çalıştırmalar başka süreçlerden 0.13 ila 0.14 işlemcilik yükle karşılaştı.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 7.861 ila 8.802 | 8.408 ila 10.652 | 8.430 ila 12.145 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 71.541 ila 73.710 | 82.742 ila 87.227 | 87.631 ila 89.821 |
| Değişmemiş bir önizleme | 2000 | 0.431 ila 0.687 | 0.546 ila 0.747 | 1.147 ila 1.214 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 24.154 ila 25.161 | 34.172 ila 35.061 | 38.925 ila 176.682 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.842 ila 11.110 | 11.503 ila 14.960 | 11.555 ila 15.686 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 70.600 ila 72.150 | 75.046 ila 85.504 | 84.888 ila 89.920 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.388 ila 0.463 | 0.472 ila 0.502 | 0.968 ila 1.084 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 24.076 ila 24.228 | 34.132 ila 35.489 | 45.083 ila 295.380 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 32.1 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.1 ila 96.2 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 128.1 ila 128.2 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 142.7 ila 142.9 MiB |
| 15 oturumla playground'un kendisi | 1 | 28.9 ila 29.0 MiB |

- **Bir oturum 7.9 ila 8.8 ms'de başlar,** 0.1.15'in aynı günkü 8.37 ila 8.42 ms'sine karşı; ilk
  önizlemesi, onun bölümündeki 72.4 ila 73.4 ms'ye karşı 71.5 ila 73.7 ms sürer. Önizleme gösterene
  kadar bir kaydetme 24.2 ila 25.2 ms, `serve`'den aynı sayfa aynı çalıştırmalarda 24.1 ila 24.2 ms
  sürdü.
- **Bir oturum ilk önizlemesinden sonra iki sürecinde 128.1 ila 128.2 MiB tutar,** 0.1.15'teki 128.1
  ila 128.3 MiB gibi.

### 0.1.16'da crates.io'dan bir kütüphaneyle bir proje

`crates` fazı, 0.1.15 bölümündeki gibi, 2026-12-05'te 19:20'den 19:21'e tek başına üç çalıştırma,
0.85 ila 0.91 yükte, başka süreçlerden 0.03 ila 0.04 işlemcilik yükle. Geçişte 17:25'ten 17:27'ye,
bir kaydetmenin yavaş olduğu zaman diliminde çalıştı, yukarıdaki `interface` fazına bakın; aşağıdaki
maddeler o çalıştırmaları da verir.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 465.90 ila 493.00 |  |  |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 458 ila 485 |  |  |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 259.05 ila 265.04 | 260.11 ila 268.00 |  |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 248 ila 252 | 250 ila 253 |  |
| Değişmemiş bir istek | 2000 | 0.36 ila 0.48 | 0.51 ila 0.53 | 35.16 ila 35.30 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 6.88 ila 7.23 | 8.19 ila 8.50 | 11.09 ila 41.62 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 260.19 ila 263.49 | 265.82 ila 268.54 | 270.21 ila 275.04 |

- **Sonraki başlatmalar ve `Cargo.toml` değişikliği 0.1.15'teki kadar sürdü:** 265 ila 279 ms'ye
  karşı 259 ila 265 ms ve 262 ila 265 ms'ye karşı 260 ila 263 ms; geçişte 267 ila 275 ms ve 258 ila
  261 ms.
- **Sayfanın bir değişikliği 6.88 ila 7.23 ms sürdü,** 0.1.15'teki 7.03 ila 7.08 ms'ye karşı.
  Geçişte medyanda 22.04 ila 24.79 ms, p95'te 34.86 ila 43.69 ms sürdü.
- **Proje üzerindeki ilk başlatma 466 ila 493 ms sürdü,** 0.1.15'teki 405 ila 467 ms'ye ve
  geçişteki 506 ila 536 ms'ye karşı, her çalıştırmada önbellek klasöründe projenin yeni bir
  klasörüyle. Nedeni araştırılmadı.

### 0.1.16'da Linux'ta sıfırdan bir kurulum

`install` fazı, üç çalıştırma, 0.1.7 altında anlatıldığı gibi, `a97e2db` üzerindeki checkout'tan,
17:28'den 17:34'e. Her yanıt durumu, sürümü, nasıl hazırlandığı ve gövdesi için denetlendi.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.9 s | 0.7 s | 1.0 s |
| Toolchain, indirildi ve kuruldu | 22.6 s | 20.6 s | 21.3 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 10.3 s | 10.4 s | 10.4 s |
| Kurulu komutun boyutu | 1,949,696 bayt | 1,949,808 bayt | 1,949,648 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.59 s | 14.31 s | 14.60 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.58 s | 14.30 s | 14.60 s |
| Sonrasında önbellek klasörünün boyutu | 105,764,226 bayt | 105,764,337 bayt | 105,764,642 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 112.15 ms | 115.70 ms | 109.60 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.46 ila 31.09 | 33.10 ila 39.76 | 48.85 ila 49.32 | 52.15 ila 54.39 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.281 | 0.365 ila 0.381 | 0.381 ila 0.499 | 0.490 ila 0.632 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.165 ila 6.801 | 8.524 ila 9.433 | 22.505 ila 23.104 | 24.490 ila 27.974 |
| Kaydetmenin kendisi | 200 | 0.152 ila 19.694 | 46.946 ila 469.553 | 0.146 ila 0.242 | 0.237 ila 10.826 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.335 ila 26.798 | 54.376 ila 477.129 | 22.691 ila 24.202 | 28.271 ila 36.115 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.5 ila 92.7 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 159.6 ila 160.0 MiB |  |

- **Tek seferlik kurulum 46.0 ila 48.4 saniye sürdü,** 0.1.15'teki 42.9 ila 44.3 saniyeye karşı:
  toolchain 18.2 ila 19.9 s'ye karşı 20.6 ila 22.6 s, derleme 9.3 ila 9.7 s'ye karşı 10.3 ila 10.4 s
  ve ilk başlatma 14.3 ila 14.6 s'ye karşı 14.3 ila 14.6 s. Kurulan komut 1,949,648 ila 1,949,808
  bayttır, 0.1.15'ten 80,792 ila 81,056 bayt fazla.
- **Bir değişiklikten sonraki ilk istek, kaydetmenin sonundan itibaren sayıldığında,
  `examples/calculator.rs` için 6.1 ila 6.3 ms'ye karşı 6.2 ila 6.8 ms,** `examples/vorgaenge` için
  22.6 ila 22.8 ms'ye karşı 22.5 ila 23.1 ms sürdü. Kaydetmenin kendisi ilk çalıştırmada medyanda
  19.7 ms, diğer ikisinde 0.15 ms sürdü.

### 0.1.16'da ilk başlatma ve boyut

| Ölçüm | 0.1.15 | 0.1.16 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.94 ila 15.37 s | 14.86 ila 15.18 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | kurulduğu haliyle 1,881,296 bayt | 1,945,056 bayt |
| temiz bir target dizininden `cargo build --release` | 0.1.15 bölümünde 9.50 s | 10.42 s, 2.5 yükte |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 792,072 bayt | 792,072 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 34.2 ila 36.1 MiB | 34.2 ila 36.2 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 34.2 ila 36.1 MiB | 34.2 ila 36.2 MiB |

İki sürümün ilk başlatmaları örtüşür ve hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde
3.4 daha büyüktür, kurulduğu haliyle 0.1.15'ten 63,760 bayt fazla; 0.1.16 tanılama mesajlarının
yayıcısını, verilerini ve bir sabit bağlantının denetimlerini ekler. Benchmark'ın 2,000 hazırlaması
boyunca sunucu iki sürümde de büyümedi.

### 0.1.16'da 24 sayfayla bellek

`pages` fazı, 0.1.4 bölümündeki gibi, sürüm başına bir çalıştırma, 17:14'te, ve yeniden 17:47 ile
18:11'deki iki sonraki çalıştırmada.

| Okuma anı | 0.1.15, sunucu | 0.1.16, sunucu | 0.1.15, analiz süreci | 0.1.16, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.7 MiB | 27.0 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 75.9 MiB | 75.9 MiB | 118.0 MiB | 126.2 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.0 MiB | 82.0 MiB | 120.7 MiB | 132.6 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 121.7 MiB | 133.2 MiB |

- **Sunucu 0.1.15'teki kadar bellek alır.** 0.1.16'nın analiz süreci bu çalıştırmada 0.1.15'in 8.2
  ila 11.9 MiB üzerinde kaldı. Sonraki iki çalıştırmada 24 sayfadan sonra 0.1.15 için 125.0 ve 119.3
  MiB'a karşı 119.9 ve 123.7 MiB'da, ikinci değişiklikten sonra 133.4 ve 134.9 MiB'a karşı 135.1 ve
  133.6 MiB'da kaldı; kendi bölümünde 0.1.15 121.0 ve 135.0 MiB'da kalmıştı. Sürüm başına bir
  çalıştırma ikisini ayırmaz.

## 0.1.15

2026-12-04 tarihinde, 0.0.3 altında tanımlanan Linux makinesinde, aynı toolchain ile ve 0.1.1'den
0.1.14'e kadarki ölçümlerle makinenin aynı başlatılmasından sonra ölçüldü. Bir isteğin yolunda
değişen şey: bir `Cargo.toml` ve bir `Cargo.lock` içeren bir klasörün sayfası, bağımlılıklarının
kütüphanelerini çağırabilir; sunucu bunları adresini yazdırmadan önce ve bu dosyalardan biri
değiştikten sonra yeniden cargo ile hazırlar; bunu yeni `crates` aşaması ölçer. Bunlar olmayan bir
klasör için benchmark ile `pause`, `pages`, `interface` ve `playground` aşamaları yeni programı
0.1.14 ve 0.1.13 ile karşılaştırır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, ölçüldüğü haliyle 1,864,200 baytlık ikili dosya; `7d48808` başlangıç denetimiyle yayımlanan program 1,881,248 bayttır |
| Karşılaştırılan | crates.io'dan kurulduğu haliyle `rusterpret` 0.1.14, 1,733,984 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | tek geçiş, 21:49'dan 22:30'a, günlüğünün satırlarında 0.07 ila 3.26 yükte; `measure.py`'nin 0.9'un altında bir yük için 28 beklemesinin hepsi buna ulaştı ve tutulan çalıştırmalar başka süreçlerin 0.02 ila 0.09 işlemcisiyle karşılaştı. Port denetimi `crates` aşamasını iki kez, 22:14'te ve 22:16'da durdurdu; bu bölümün son kısmına bakın |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey deponun `measure.py` betiğiyle `cf1472e` commit'inde ölçüldü; ölçüm
başladığında çalışma kopyası `1565303` noktasındaydı ve bu, ondan yalnızca `README.md` ve
`CHANGELOG.md` dosyalarında ayrılır. Bunun programı, ölçümden sonra gelen ve bir sunucu başladığında
bir kez çalışan `7d48808` önbellek klasörü başlangıç denetimi dışında yayımlanan programdır;
`interface` ve `playground` aşamaları onunla yeniden çalıştırıldı, aşağıda başlangıç denetimiyle
ilgili kısma bakın. Her tablo üç çalıştırmanın en düşük ve en yüksek değerini verir, bir sütun başka
bir şey söylemedikçe milisaniye olarak; çalıştırma başına bir değer veren tek seferlik kurulum
tablosu, satır başına 15 başlatma veren `pause` aşamasının tablosu ve sürüm başına bir çalıştırma
veren 24 sayfalık tablo hariç. Hazırlanmış kütüphaneler benchmark'ın her çalıştırmasından önce sayfa
önbelleğinden çıkarıldı. `written`, `older_written`, `reread`, `long` ve `endurance` aşamaları,
0.1.14'te olduğu gibi çalıştırılmadı. `crates` ve `install` aşamaları, bu bölümün son kısmının
anlattığı gibi `measure.py` çevresindeki bir sarmalayıcı üzerinden çalıştı. Ham çıktı, sarmalayıcı
ve portun yeniden üretimi `research/2026-12-04-first-crate/measurement/` içindedir.

### 0.1.15'te istekler

`tests/acceptance.rs` benchmark'ı, dönüşümlü olarak üç çalıştırma 0.1.14'e ve üç çalıştırma 0.1.15'e
karşı. Tutulan çalıştırmalar 0.1.14 için başka süreçlerin 0.09, 0.07 ve 0.04 işlemcisiyle, 0.1.15
için 0.06, 0.04 ve 0.04 işlemcisiyle karşılaştı.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.14 medyan | 0.1.14 p95 | 0.1.15 medyan | 0.1.15 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.754 ila 6.932 | 7.313 ila 8.205 | 6.781 ila 6.971 | 7.776 ila 8.780 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 35.092 ila 35.898 | 50.587 ila 52.257 | 35.793 ila 36.656 | 38.412 ila 52.291 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.145 ila 0.190 | 0.175 ila 0.234 | 0.155 ila 0.187 | 0.198 ila 0.246 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.500 ila 6.637 | 7.726 ila 9.202 | 6.439 ila 6.592 | 7.994 ila 9.168 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.262 ila 8.301 | 9.285 ila 11.075 | 8.063 ila 8.338 | 9.601 ila 11.126 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.276 ila 10.522 | 11.311 ila 14.395 | 10.142 ila 10.420 | 11.443 ila 15.607 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.246 ila 36.816 | 41.964 ila 43.889 | 36.030 ila 36.590 | 43.061 ila 45.561 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.315 ila 25.553 | 27.816 ila 33.991 | 25.417 ila 25.465 | 26.919 ila 27.835 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.239 ila 33.537 | 34.643 ila 41.899 | 33.423 ila 38.567 | 34.617 ila 42.918 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.601 ila 0.620 | 0.622 ila 0.631 | 0.589 ila 0.599 | 0.597 ila 0.618 |
| Adım sınırının durdurduğu istek | 10 | 514.167 ila 518.517 | 525.314 ila 527.225 | 513.429 ila 538.144 | 522.466 ila 561.685 |

- **Her satır 0.1.14'ün aralığıyla örtüştü,** Rusterpret'te değil test sürecinde çalışan native
  Rust'taki `fib(27)` dışında. Hazırlanmış 7 satırlık bir sayfanın isteği medyanda 0.145 ila 0.190
  ms yerine 0.155 ila 0.187 ms, onun bir değişiklikten sonraki ilk isteği 6.50 ila 6.64 ms yerine
  6.44 ila 6.59 ms sürdü.
- **0.1.15'in üçüncü çalıştırmasında iki satır daha yüksek kaldı:** `fib(27)` medyanda 38.57 ms,
  adım sınırı 538.1 ms sürdü; diğer iki çalıştırma 33.42 ila 34.22 ms ve 513.4 ila 520.5 ms sürdü,
  0.1.14 de 33.24 ila 33.54 ms ve 514.2 ila 518.5 ms. Çalıştırma başka süreçlerin 0.04 işlemcisiyle
  karşılaştı ve neden daha yüksek kaldığı incelenmedi.
- **Her çalıştırmada yeni bir sürecin ilk isteklerinden biri 918.7 ila 947.6 ms sürdü,** 0.1.14'teki
  979.3 ila 983.7 ms yerine; 0.1.14 bölümünde olduğu gibi hangisi olduğu incelenmedi.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.14 medyan | 0.1.14 p95 | 0.1.15 medyan | 0.1.15 p95 | 0.1.15 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 66.987 ila 67.079 | 67.967 ila 89.588 | 66.999 ila 67.051 | 68.003 ila 89.627 | 102.063 ila 122.453 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.402 ila 0.419 | 0.568 ila 0.801 | 0.419 ila 0.433 | 0.746 ila 0.777 | 1.055 ila 1.313 |
| Depodan okunan liste | 300 | 0.364 ila 0.387 | 0.431 ila 0.638 | 0.370 ila 0.384 | 0.402 ila 0.578 | 0.697 ila 0.711 |

- **Bir işi kaydetmek medyanda 67.00 ila 67.05 ms sürdü,** 66.99 ila 67.08 ms yerine. Zaten
  kaydedilmiş bir iş 0.402 ila 0.419 ms yerine 0.419 ila 0.433 ms, liste 0.364 ila 0.387 ms yerine
  0.370 ila 0.384 ms sürdü.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: satır başına
`examples/calculator.rs` ile sunucunun 15 başlatılması.

| İlk istekten önceki bekleme | 0.1.14 medyan | 0.1.14 en düşük ve en yüksek | 0.1.15 medyan | 0.1.15 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 36.3 | 34.1 ila 960.1 | 35.7 | 34.6 ila 52.5 |
| 0.2 saniye | 27.3 | 25.8 ila 39.1 | 27.3 | 26.3 ila 37.1 |
| 0.5 saniye | 27.4 | 25.8 ila 37.7 | 26.9 | 26.1 ila 42.0 |
| 1.0 saniye | 27.3 | 26.3 ila 42.8 | 27.5 | 26.0 ila 29.3 |

- **İlk istek 0.1.14'teki kadar sürer,** her satırda medyanda 0.6 ms içinde. 0.1.14'ün beklemesiz 15
  ilk isteğinden biri 960.1 ms sürdü.

### 0.1.15'te sıradan sayfalar

Projenin test programları ve kabul örneği; her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecine yerel olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma başına
2,000 kez ölçüldü. Yerel süreler mikrosaniyedir.

| Program | Satır | İstek başına adım, 0.1.14 | İstek başına adım, 0.1.15 | 0.1.14 medyan | 0.1.15 medyan | 0.1.15 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.148 ila 0.185 | 0.146 ila 0.184 | 0.169 ila 0.237 | 0.03 ila 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.219 ila 0.259 | 0.219 ila 0.252 | 0.268 ila 0.329 | 0.32 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.328 ila 0.370 | 0.311 ila 0.340 | 0.353 ila 0.557 | 0.51 ila 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.380 ila 0.419 | 0.381 ila 0.427 | 0.443 ila 0.494 | 1.26 ila 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 ila 0.376 | 0.370 ila 0.417 | 0.469 ila 0.626 | 1.54 ila 1.62 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.460 ila 0.498 | 0.456 ila 0.496 | 0.499 ila 0.545 | 1.77 ila 1.87 |
| `system.rs` | 101 | 39,664 ila 39,834 | 39,755 ila 39,846 | 0.500 ila 0.549 | 0.487 ila 0.520 | 0.549 ila 0.569 | 1.23 ila 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 ila 0.863 | 0.821 ila 0.858 | 0.944 ila 1.040 | 4.49 ila 4.53 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.045 ila 1.055 | 1.056 ila 1.065 | 1.167 ila 1.229 | 5.15 ila 5.38 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.316 ila 3.405 | 3.314 ila 3.384 | 3.650 ila 4.446 | 24.79 ila 26.32 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.822 ila 8.925 | 8.918 ila 9.055 | 10.061 ila 10.383 | 79.05 ila 81.11 |

- **On bir programdan on tanesi 0.1.14'ün aralıkları içinde yanıt verir ya da onlarla örtüşür,**
  aynı adım sayısıyla; `system.rs` her iki sürümde de `HashMap`'ini rastgele baytlarla başlatır.
- **`collections.rs` her çalıştırmada daha yüksek kaldı,** aynı adımlarla 1.045 ila 1.055 ms yerine
  1.056 ila 1.065 ms. Nedeni incelenmedi.

### 0.1.15'te aynı çağrı dört yoldan

`interface` aşaması, 0.1.2 bölümündeki gibi: `--api` ile bir sunucu ve `rusterpret mcp` ile bir
sunucu, iki sayfalık bir klasör üzerinde, 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs`, Python'daki bir istemci tarafından dört yoldan sorulur, başka süreçlerin 0.02 ila
0.04 işlemcisiyle. Aşama yalnızca yeni programı ölçer; 0.1.14'ün sayıları kendi bölümündekilerdir.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.291 ila 0.354 | 0.367 ila 0.370 | 0.836 ila 0.912 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.321 ila 0.383 | 0.397 ila 0.405 | 0.558 ila 0.688 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.406 ila 0.453 | 0.423 ila 0.511 | 0.582 ila 0.700 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.099 ila 0.113 | 0.105 ila 0.206 | 0.261 ila 0.613 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.555 ila 0.621 | 0.587 ila 0.667 | 1.115 ila 1.181 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.585 ila 0.587 | 0.611 ila 0.617 | 1.117 ila 1.144 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.615 ila 0.616 | 0.643 ila 0.656 | 1.114 ila 1.219 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.300 ila 0.305 | 0.308 ila 0.562 | 0.377 ila 0.682 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 6.924 ila 7.217 | 7.985 ila 10.424 | 10.129 ila 46.791 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.250 ila 7.498 | 7.817 ila 10.360 | 9.165 ila 44.615 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.388 ila 7.584 | 8.119 ila 8.490 | 10.655 ila 26.348 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.761 ila 6.813 | 7.873 ila 9.209 | 14.169 ila 30.865 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 37.161 ila 37.264 | 43.632 ila 44.164 | 50.409 ila 56.220 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.350 ila 37.529 | 47.669 ila 50.923 | 52.140 ila 53.581 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.455 ila 37.648 | 47.613 ila 48.356 | 52.676 ila 53.935 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.640 ila 36.959 | 42.516 ila 43.665 | 46.382 ila 54.109 |

- **Bir değişiklikten sonra her satır 0.1.14'ün aralığıyla örtüştü:** küçük sayfa için 6.66 ila 7.49
  ms yerine 6.76 ila 7.58 ms, büyük sayfa için 36.46 ila 37.78 ms yerine 36.64 ila 37.65 ms.
- **Değişmemiş bir sayfa için büyük sayfanın iki satırı her çalıştırmada daha yüksek kaldı:** HTTP
  API medyanda 0.580 ila 0.582 ms yerine 0.585 ila 0.587 ms, HTTP üzerinden MCP 0.609 ila 0.612 ms
  yerine 0.615 ila 0.616 ms sürdü, 0.003 ila 0.007 ms daha fazla. Nedeni incelenmedi. Diğer satırlar
  0.1.14'ün aralıklarıyla örtüştü.

### 0.1.15'te playground

`playground` aşaması, 0.1.13 bölümündeki gibi, üç çalıştırma; her biri sınırsız 15 oturum için bir
playground, önizlemeleri ikinci bir portta. Sayfa 124 satırlık `examples/playground/index.rs`
dosyasıdır. Çalıştırmalar başka süreçlerin 0.03, 0.02 ve 0.04 işlemcisiyle karşılaştı, bittiklerinde
yük 0.95 ila 1.01 idi. Playground 0.1.14 için ölçülmedi; 0.1.13'ün sayıları, yoğun bir makinede
ölçülen kendi bölümündekilerdir.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 7.718 ila 8.351 | 8.440 ila 10.546 | 8.588 ila 10.577 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 72.355 ila 73.354 | 74.635 ila 86.284 | 79.814 ila 86.892 |
| Değişmemiş bir önizleme | 2000 | 0.508 ila 0.613 | 0.553 ila 0.769 | 1.096 ila 1.236 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 23.872 ila 24.341 | 26.060 ila 27.845 | 34.700 ila 37.144 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.751 ila 10.764 | 11.549 ila 11.910 | 11.578 ila 12.382 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 70.922 ila 73.701 | 75.168 ila 77.169 | 76.299 ila 85.191 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.373 ila 0.441 | 0.454 ila 0.581 | 0.910 ila 1.096 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.346 ila 23.503 | 25.584 ila 26.725 | 32.971 ila 34.827 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 31.9 ila 32.0 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.2 ila 96.3 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 128.1 ila 128.3 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 142.6 ila 142.8 MiB |
| 15 oturumla playground'un kendisi | 1 | 28.8 MiB |

- **Bir oturum yaklaşık 8 ms'de başlar ve ilk önizlemesi 72 ila 73 ms sürer,** 0.1.13'teki 7.8 ila
  8.3 ms ve 71 ila 74 ms gibi; bir sıfırlama 10.8 ms, ondan sonraki ilk önizleme 71 ila 74 ms sürer.
- **Değişmemiş bir önizleme medyanda 0.508 ila 0.613 ms sürdü,** aynı çalıştırmada `serve` üzerinden
  aynı sayfadan 0.08 ila 0.23 ms daha fazla; 0.1.13'te 0.507 ila 0.512 ms sürüyordu. **Önizleme
  gösterene kadar bir kaydetme 23.9 ila 24.3 ms sürdü,** aynı çalıştırmada diske bir kaydetmeden ve
  `serve` üzerinden bir `GET` isteğinden 0.4 ila 1.0 ms daha fazla.
- **Bir oturum ilk önizlemesinden sonra iki sürecinde 128.1 ila 128.3 MiB tutar,** 0.1.13'teki 127.8
  ila 127.9 MiB yerine, 200 kaydetmeden sonra da 142.4 ila 142.5 MiB yerine 142.6 ila 142.8 MiB. Bir
  oturumun sunucusu 31.7'den 31.9 ila 32.0 MiB'ye büyüdü.

### 0.1.15'te crates.io'dan bir kütüphaneyle bir proje

Bu sürümde yeni olan `crates` aşaması, üç çalıştırma. Her biri kabulün projesini, 6 satırlık sayfası
`strsim` 0.11.1'i çağıran `research/2026-12-04-first-crate/project/` klasörünü kendine ait bir
klasöre kopyalar; `config.toml` dosyası crates.io'yu `tests/crates/` dizin kaynağından alan bir
cargo klasörüyle, böylece hiçbir şey indirilmez. Sunucuyu proje üzerinde beş kez başlatır ve
günlüğünden bağımlılıkların hazırlanmasının ne kadar sürdüğünü okur, ardından sayfayı 2,000 kez
sorar, sayfayı her seferinde `3` ve `1` değerlerinden diğeriyle 200 kez kaydeder ve `Cargo.toml`
dosyasını eklenmiş bir yorumla 20 kez kaydeder; her kaydetmeyi bir istek izler. Her yanıt değeri
için, bir kaydetmeden sonraki her yanıt da onu bu isteğin hazırlayıp hazırlamadığı için denetlenir.
Çalıştırmalar başka süreçlerin 0.02, 0.02 ve 0.04 işlemcisiyle karşılaştı. Python'da bir istemci,
her istek için yeni bir bağlantı.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Proje üzerinde ilk başlatma, adres yazdırılana kadar | 1 | 405.27 ila 466.72 |  |  |
| Bundan bağımlılıkların hazırlanması, günlüğe göre | 1 | 398 ila 459 |  |  |
| Aynı proje üzerinde sonraki başlatmalar | 4 | 265.31 ila 279.32 | 265.71 ila 279.72 |  |
| Bunlardan bağımlılıkların hazırlanması, günlüğe göre | 4 | 257 ila 261 | 258 ila 272 |  |
| Değişmemiş bir istek | 2000 | 0.37 ila 0.49 | 0.46 ila 0.56 | 35.80 ila 36.19 |
| Kaydetme ve `GET`, sayfanın bir değişikliğinden sonraki ilk istek | 200 | 7.03 ila 7.08 | 7.80 ila 8.21 | 10.41 ila 122.19 |
| Kaydetme ve `GET`, `Cargo.toml` dosyasının bir değişikliğinden sonraki ilk istek | 20 | 262.29 ila 265.05 | 268.01 ila 270.03 | 268.49 ila 281.17 |

- **Sayfanın bir değişikliği, `Cargo.toml` içermeyen bir klasördeki kadar hızlıdır:** kaydetmeden
  yanıta 7.03 ila 7.08 ms; `interface` aşamasının 8 satırlık ve kütüphanesiz küçük sayfası, bir
  tarayıcı gibi kaydedilip sorulduğunda 6.92 ila 7.22 ms sürdü. Değişmemiş bir istek 0.37 ila 0.49
  ms sürdü.
- **Proje üzerinde bir başlatma ve `Cargo.toml` değişikliğinden sonraki ilk istek, cargo için
  yaklaşık çeyrek saniye daha uzun sürer:** sonraki bir başlatma adrese kadar 265 ila 279 ms sürdü,
  bunun 257 ila 261 ms'si bağımlılıkların hazırlanmasıydı; `Cargo.toml` değişikliği yanıta kadar 262
  ila 265 ms sürdü.
- **Bir çalıştırmanın ilk başlatması 405.27, 466.72 ve 461.73 ms sürdü,** bunun 398, 459 ve 454
  ms'si hazırlıktı. Önbellek klasörü cargo'nun denetlediklerini proje başına bir klasörde tutar;
  ikinci ve üçüncü çalıştırmada projenin klasörü yeniydi, ilk çalıştırmanın klasörü ise daha önce,
  port denetiminin durdurduğu iki deneme ve portun yeniden üretimi tarafından hazırlanmıştı. İlk
  çalıştırmanın ilk başlatmasının sonrakilere ek olarak ne yaptığı incelenmedi.

### 0.1.15'te Linux'ta sıfırdan bir kurulum

`install` aşaması, 0.1.7 altında anlatıldığı gibi üç çalıştırma, `cf1472e` noktasındaki çalışma
kopyasından, 22:25'ten 22:30'a. Aşamanın 22:23'teki ilk başlatması çalışma kopyasını değişmiş olarak
kaydetti, çünkü sarmalayıcı içinde derlenmiş Python'dan bir klasör, `__pycache__`, bırakmıştı; ilk
çalıştırmasından sonra durduruldu, klasör kaldırıldı ve sayıları kullanılmadı. Her yanıt durumu,
sürümü, nasıl hazırlandığı ve gövdesi için denetlendi. Çalıştırmalar 0.84 ila 0.88 arası bir yükte
başladı.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.8 s | 0.7 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 18.6 s | 18.2 s | 19.9 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 9.5 s | 9.7 s | 9.3 s |
| Kurulu komutun boyutu | 1,868,856 bayt | 1,868,776 bayt | 1,868,752 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.57 s | 14.30 s | 14.44 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.56 s | 14.30 s | 14.43 s |
| Sonrasında önbellek klasörünün boyutu | 105,764,329 bayt | 105,764,201 bayt | 105,764,605 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 109.58 ms | 124.84 ms | 113.06 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.11 ila 30.77 | 31.28 ila 32.90 | 47.52 ila 48.64 | 49.37 ila 50.64 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.279 ila 0.292 | 0.355 ila 0.390 | 0.370 ila 0.504 | 0.480 ila 0.534 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.111 ila 6.317 | 8.627 ila 9.428 | 22.556 ila 22.759 | 24.346 ila 27.285 |
| Kaydetmenin kendisi | 200 | 0.146 ila 0.151 | 172.888 ila 348.331 | 0.078 ila 0.121 | 0.219 ila 0.230 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.271 ila 6.490 | 182.588 ila 355.903 | 22.743 ila 22.866 | 24.620 ila 27.369 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 6 ila 8 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.5 ila 92.6 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 156.3 ila 160.4 MiB |  |

Sayıların söyledikleri, 0.1.14 bölümüne göre:

- **Tek seferlik kurulum 42.9 ila 44.3 saniye sürdü,** 0.1.14'teki 43.9 ila 44.7 saniye yerine:
  toolchain 20.3 ila 21.0 s yerine 18.2 ila 19.9 s, derleme 8.8 ila 8.9 s yerine 9.3 ila 9.7 s ve
  ilk başlatma 13.9 ila 14.4 s yerine 14.3 ila 14.6 s. Kurulan komut 1,868,752 ila 1,868,856
  bayttır, 0.1.14'ten 130,176 ila 130,480 bayt fazla.
- **Sunucunun bir başlatılmasından sonraki ilk istek `examples/calculator.rs` için 30.1 ila 30.8 ms
  sürdü,** 29.7 ila 30.1 ms yerine, `examples/vorgaenge` için de 48.5 ila 48.6 ms yerine 47.5 ila
  48.6 ms. Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden sayılarak 6.1 ila 6.3 ms
  yerine 6.1 ila 6.3 ms, değişmemiş bir istek 0.278 ila 0.377 ms yerine 0.279 ila 0.292 ms sürdü.
- **Kaydetmenin kendisi küçük sayfa için medyanda 0.15 ms ve p95'te 173 ila 348 ms sürdü;** disk bir
  sabit disktir.

### 0.1.15'te ilk başlatma ve boyut

| Ölçüm | 0.1.14 | 0.1.15 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.03 ila 14.71 s | 14.64 ila 14.83 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | kurulduğu haliyle 1,733,984 bayt | 1,864,200 bayt |
| temiz bir target dizininden `cargo build --release` | 0.1.14 bölümünde 8.80 s | 9.50 s, 0.87 yükte |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 792,072 bayt | 792,072 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 35.9 MiB | 34.1 ila 36.1 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 35.9 MiB | 34.1 ila 36.1 MiB |

İki sürümün ilk başlatmaları örtüşür. Hazırlanmış kütüphane aynıdır. İkili dosya yüzde 7.5 daha
büyüktür, kurulduğu haliyle 0.1.14'ten 130,216 bayt fazla; 0.1.15 bağımlılıkların cargo ile
hazırlanmasını ve denetimlerini ekler. Benchmark'ın 2,000 hazırlığı boyunca sunucu iki sürümde de
büyümedi.

### 0.1.15'te 24 sayfayla bellek

`pages` aşaması, 0.1.4 bölümündeki gibi, sürüm başına bir çalıştırma, 22:10'da, 0.6 ila 0.7 yükte.

| Okuma anı | 0.1.14, sunucu | 0.1.15, sunucu | 0.1.14, analiz süreci | 0.1.15, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.3 MiB | 26.3 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 75.9 MiB | 126.2 MiB | 121.0 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.0 MiB | 82.0 MiB | 132.3 MiB | 133.9 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 133.7 MiB | 135.0 MiB |

- **Sunucu 0.1.14'teki kadar bellek alır.** Analiz süreci, 24 sayfanın ilk hazırlığından sonra
  0.1.14'ün 5.2 MiB altında, iki değişiklikten sonra da 1.6 ve 1.3 MiB üstünde kaldı, her biri bir
  çalıştırmayla; 0.1.14'te aynı satırlar 0.1.13'ün 2.7 MiB altı ile 8.5 MiB üstü arasında kalmıştı.

### 0.1.15'te başlangıç denetimi, yeniden ölçüldü

Önbellek klasörünün başlangıç denetimi ölçümden sonra, `7d48808` noktasına kadar değişti: artık her
başlatma önbellek klasörünün yolunu bir kez çözer ve arayüz açıkken bir başlatma onu parça parça
yürür. `interface` ve `playground` aşamaları sunucuları ve oturumları arayüz açıkken başlatır;
2026-12-05 tarihinde 13:27'den 13:31'e `7d48808` üzerinde, her biri üç çalıştırmayla, başka
süreçlerin 0.02 ila 0.04 işlemcisiyle yeniden çalıştırıldılar. Makine o gün 05:31'de yeniden
başlatılmıştı; bu yüzden bu çalıştırmalar makinenin başlatılmasını yukarıdaki tablolarla paylaşmaz
ve onların yerini almaz. Ham çıktı `research/2026-12-04-first-crate/measurement/start-check/`
içindedir.

- **Hiçbir istek daha yavaş değildi.** `interface` aşamasının her satırı tablosuyla örtüştü ya da
  altında kaldı: bir değişiklikten sonraki ilk istek küçük sayfa için 6.76 ila 7.58 ms yerine 6.13
  ila 6.78 ms, büyük sayfa için 36.64 ila 37.65 ms yerine 34.00 ila 34.74 ms sürdü. Arayüz olmadan
  `serve` üzerinden aynı sayfa da daha hızlıydı; bir kaydetme ve bir `GET` için 23.35 ila 23.50 ms
  yerine 21.15 ila 21.40 ms. Yani fark kodla değil, makinenin yeniden başlatılmasıyla gelir.
- **Bir oturumun başlatılması medyanda 8.37 ila 8.42 ms sürdü,** 7.72 ila 8.35 ms yerine, bir
  sıfırlama da 10.75 ila 10.76 ms yerine 10.87 ila 10.90 ms. Bir oturum, denetimi yapan, arayüzü
  açık bir sunucu başlatır. Farkın denetimden mi yoksa makinenin yeniden başlatılmasından mı
  kaynaklandığı ayrıca ölçülmedi.

### 0.1.15'te port denetimi

`measure.py` başlattığı her sunucudan önce portunun boş olduğunu denetler. `crates` aşaması sunucuyu
art arda beş kez başlatır ve her başlatmayı adresini yazdırdıktan hemen sonra sonlandırır. 22:14'te
ve 22:16'da denetim, aşamanın başlangıcından yaklaşık bir saniye sonra portu dolu buldu ve ölçüm
durdu. `research/2026-12-04-first-crate/measurement/port-release.py` içindeki yeniden üretim
sunucuyu aynı şekilde 50 kez başlatır: 5 başlatmada dinleyen soket, süreç sonlandırılıp beklendikten
sonra hâlâ bağlıydı, hiçbir süreç onu tutmuyordu ve bir milisaniyeden kısa sürede yeniden boşaldı
(`port-release.txt`); saklanmayan ilk bir yeniden üretim 25'te 3 buldu. `TIME-WAIT` durumundaki çok
sayıda bağlantı bunun nedeni değildir: 3,000 istekten sonra port boştu.

`crates` ve `install` aşamaları ardından, `measure.py`'nin port denetimini port için 2 saniyeye
kadar bekleyecek şekilde saran `research/2026-12-04-first-crate/measurement/measure-retry.py`
üzerinden çalıştı; iki kez, her seferinde 10 ms bekledi, ikisi de `crates` aşamasında. `measure.py`
ölçümden sonra `e1536ad` ile aynı değişikliği aldı ve `crates` aşaması ardından sarmalayıcı olmadan
art arda üç kez çalıştı. Bu yalnızca ölçümü ilgilendirir: hiçbir test bir sunucuyu sabit bir portta
iki kez başlatmaz ve bir insan bir sunucuyu bir milisaniye içinde yeniden başlatmaz.

## 0.1.14

2026-12-04 tarihinde, 0.0.3 altında tanımlanan Linux makinesinde, aynı toolchain ile ve 0.1.1'den
0.1.13'e kadarki ölçümlerle makinenin aynı başlatılmasından sonra ölçüldü. Bir isteğin yolunda
değişen şey: programlar için arayüzü açık bir sunucu, ağdan gelen bir isteğin `Host` başlığını yanıt
vermeden önce kendi adlarıyla karşılaştırır; arayüz olmadan yalnızca arayüzün kapalı olduğunu
denetler. Yorumlayıcı, hazırlık ve playground değişmedi.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,733,920 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.13, 1,727,488 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | tek tur, 18:27 ila 18:55 arası, 0.40 ila 2.30 arası bir yükte; `measure.py`'nin 0.9'un altındaki bir yük için yaptığı 19 beklemenin hepsi ona ulaştı ve tutulan çalıştırmalar başka süreçlerin 0.02 ila 0.06 arası işlemcisiyle karşılaştı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey depodaki `measure.py` ile `9311720` commit'inde ölçüldü; bunun programı,
`Cargo.toml`'un hâlâ 0.1.13 olarak verdiği sürüm numarası dışında yayımlanan programdır; yayımlanan
sürüm ayrıca bir testi değiştirir. Her tablo üç çalıştırmanın en düşük ve en yüksek değerini verir,
bir sütun başka bir şey söylemedikçe milisaniye olarak; çalıştırma başına bir değer veren tek
seferlik kurulum tablosu, satır başına 15 başlatma veren `pause` aşamasının tablosu ve sürüm başına
bir çalıştırma veren 24 sayfalık tablo hariç. Hazırlanmış kütüphaneler benchmark'ın her
çalıştırmasından önce sayfa önbelleğinden atıldı. `written`, `long` ve `endurance` aşamaları
çalıştırılmadı, çünkü yorumlayıcı ve hazırlık değişmedi; `playground` da çalıştırılmadı, çünkü bir
playground'un oturumları hiçbir portta dinlemez ve playground kendi isteklerini kendisi yanıtlar.
Ham çıktı `research/2026-12-04-clients/measure/` içindedir.

### 0.1.14'te istekler

`tests/acceptance.rs` benchmark'ı, dönüşümlü olarak üç çalıştırma 0.1.13'e ve üç çalıştırma 0.1.14'e
karşı. Tutulan çalıştırmalar 0.1.13 için başka süreçlerin 0.06, 0.04 ve 0.04 işlemcisiyle, 0.1.14
için 0.04, 0.03 ve 0.04 işlemcisiyle karşılaştı.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.13 medyan | 0.1.13 p95 | 0.1.14 medyan | 0.1.14 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.867 ila 6.883 | 9.165 ila 10.820 | 6.788 ila 7.148 | 7.564 ila 10.814 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 35.705 ila 36.788 | 49.160 ila 53.057 | 35.577 ila 37.553 | 46.033 ila 58.433 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.145 ila 0.185 | 0.177 ila 0.222 | 0.156 ila 0.186 | 0.209 ila 0.239 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.447 ila 6.618 | 7.535 ila 8.958 | 6.502 ila 6.712 | 7.404 ila 8.914 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 7.998 ila 8.352 | 8.895 ila 12.225 | 8.189 ila 8.329 | 9.321 ila 9.567 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.286 ila 10.407 | 11.099 ila 15.307 | 10.330 ila 10.393 | 11.079 ila 16.363 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.403 ila 36.738 | 43.328 ila 46.736 | 36.591 ila 36.785 | 43.066 ila 43.514 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.248 ila 25.423 | 27.169 ila 27.758 | 25.323 ila 25.428 | 26.698 ila 27.121 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.606 ila 33.696 | 34.949 ila 36.848 | 33.414 ila 33.585 | 34.417 ila 34.909 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.550 ila 0.597 | 0.558 ila 0.606 | 0.565 ila 0.586 | 0.577 ila 0.592 |
| Adım sınırının durdurduğu istek | 10 | 515.185 ila 521.239 | 521.624 ila 569.365 | 512.346 ila 516.297 | 521.449 ila 528.140 |

- **Bir satır dışında her satır 0.1.13'ün aralığıyla örtüştü:** `fib(27)`, yorumlayıcı değişmeden,
  medyanda 33.61 ila 33.70 ms yerine 33.41 ila 33.59 ms sürdü; neden daha düşük kaldığı incelenmedi.
  Hazırlanmış 7 satırlık bir sayfanın isteği 0.145 ila 0.185 ms yerine 0.156 ila 0.186 ms, onun bir
  değişiklikten sonraki ilk isteği 6.45 ila 6.62 ms yerine 6.50 ila 6.71 ms sürdü. İki sürümün her
  çalıştırmasında, yeni bir sürecin ilk isteklerinden biri 869 ila 942 ms sürdü; hangisi olduğu
  incelenmedi.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.13 medyan | 0.1.13 p95 | 0.1.14 medyan | 0.1.14 p95 | 0.1.14 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 66.974 ila 67.050 | 67.932 ila 68.242 | 66.968 ila 66.983 | 67.901 ila 68.242 | 89.475 ila 145.155 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.426 ila 0.429 | 0.568 ila 0.769 | 0.404 ila 0.419 | 0.729 ila 0.752 | 1.043 ila 1.308 |
| Depodan okunan liste | 300 | 0.367 ila 0.378 | 0.397 ila 0.444 | 0.363 ila 0.385 | 0.390 ila 0.653 | 0.679 ila 0.702 |

- **Bir işi kaydetmek medyanda 66.97 ila 66.98 ms sürdü,** 66.97 ila 67.05 ms yerine. Zaten
  kaydedilmiş bir iş 0.426 ila 0.429 ms yerine 0.404 ila 0.419 ms, liste 0.367 ila 0.378 ms yerine
  0.363 ila 0.385 ms sürdü.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: satır başına
`examples/calculator.rs` ile sunucunun 15 başlatılması.

| İlk istekten önceki bekleme | 0.1.13 medyan | 0.1.13 en düşük ve en yüksek | 0.1.14 medyan | 0.1.14 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 36.9 | 34.1 ila 48.2 | 37.4 | 34.4 ila 50.9 |
| 0.2 saniye | 27.3 | 25.6 ila 43.8 | 27.0 | 25.9 ila 40.5 |
| 0.5 saniye | 27.3 | 26.2 ila 27.8 | 27.2 | 25.9 ila 38.1 |
| 1.0 saniye | 26.9 | 26.1 ila 36.4 | 27.4 | 26.1 ila 28.8 |

- **İlk istek 0.1.13'teki kadar sürer,** her satırda medyanda 0.5 ms içinde.

### 0.1.14'te sıradan sayfalar

Projenin test programları ve kabul örneği; her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecine yerel olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma başına
2,000 kez ölçüldü. Yerel süreler mikrosaniyedir.

| Program | Satır | İstek başına adım, 0.1.13 | İstek başına adım, 0.1.14 | 0.1.13 medyan | 0.1.14 medyan | 0.1.14 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.144 ila 0.191 | 0.153 ila 0.171 | 0.189 ila 0.219 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.253 ila 0.262 | 0.220 ila 0.230 | 0.248 ila 0.315 | 0.36 ila 0.39 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.330 ila 0.364 | 0.321 ila 0.384 | 0.414 ila 0.472 | 0.51 ila 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.378 ila 0.431 | 0.378 ila 0.422 | 0.479 ila 0.626 | 1.29 ila 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 ila 0.422 | 0.377 ila 0.402 | 0.459 ila 0.622 | 1.60 ila 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.458 ila 0.466 | 0.460 ila 0.495 | 0.492 ila 0.534 | 1.79 ila 1.93 |
| `system.rs` | 101 | 39,775 ila 39,852 | 39,775 ila 39,785 | 0.485 ila 0.529 | 0.507 ila 0.524 | 0.540 ila 0.582 | 1.20 ila 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.858 ila 0.879 | 0.829 ila 0.845 | 0.985 ila 1.012 | 4.48 ila 4.77 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.047 ila 1.076 | 1.041 ila 1.049 | 1.111 ila 1.197 | 5.13 ila 5.47 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.378 ila 3.451 | 3.369 ila 3.395 | 3.995 ila 4.490 | 26.80 ila 27.17 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.025 ila 9.068 | 8.922 ila 9.069 | 9.937 ila 10.400 | 85.10 ila 91.10 |

- **On bir programdan dokuzu 0.1.13'ün aralıkları içinde yanıt verir ya da onlarla örtüşür,** aynı
  adım sayısıyla; `system.rs` her iki sürümde de `HashMap`'ini rastgele baytlarla başlatır.
- **`waiting.rs` ve `details.rs` her çalıştırmada daha düşük kaldı,** 0.253 ila 0.262 ms yerine
  0.220 ila 0.230 ms ve 0.858 ila 0.879 ms yerine 0.829 ila 0.845 ms, aynı adımlarla. Yorumlayıcı
  değişmedi ve neden daha düşük kaldıkları incelenmedi.

### 0.1.14'te aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu, 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs`, Python'daki bir istemci tarafından dört yoldan sorgulandı; başka süreçlerin 0.02
ila 0.04 arası işlemcisiyle. Aşama yalnızca yeni programı ölçer; 0.1.13'ün sayıları kendi
bölümündekilerdir. İki sunucuda da arayüz açıktır, bu yüzden bir tarayıcının ve HTTP API'nin her
isteği `Host` başlığının karşılaştırmasından geçer.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.293 ila 0.393 | 0.324 ila 0.427 | 0.617 ila 0.856 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.318 ila 0.379 | 0.394 ila 0.397 | 0.631 ila 0.867 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.402 ila 0.459 | 0.419 ila 0.494 | 0.549 ila 0.714 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.091 ila 0.107 | 0.097 ila 0.113 | 0.148 ila 0.178 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.548 ila 0.617 | 0.578 ila 0.648 | 1.037 ila 1.253 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.580 ila 0.582 | 0.606 ila 0.618 | 1.141 ila 1.210 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.609 ila 0.612 | 0.640 ila 0.653 | 1.037 ila 1.270 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.298 ila 0.307 | 0.317 ila 0.566 | 0.390 ila 0.671 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 6.656 ila 7.106 | 7.343 ila 8.398 | 10.631 ila 59.537 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 6.858 ila 7.442 | 7.393 ila 7.969 | 8.831 ila 30.426 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.836 ila 7.492 | 7.638 ila 8.293 | 9.793 ila 69.949 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.754 ila 6.786 | 7.748 ila 8.392 | 12.054 ila 45.564 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 36.405 ila 37.408 | 43.195 ila 45.344 | 52.074 ila 58.543 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.331 ila 37.528 | 47.112 ila 51.229 | 53.127 ila 55.620 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.589 ila 37.780 | 47.378 ila 51.004 | 52.468 ila 55.564 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.460 ila 36.686 | 42.825 ila 43.798 | 50.379 ila 52.657 |

- **Bir değişiklikten sonra her satır 0.1.13'ün aralığıyla örtüştü ya da onun altında kaldı:** küçük
  sayfa için 6.82 ila 7.59 ms yerine 6.66 ila 7.49 ms, büyük sayfa için 36.59 ila 38.24 ms yerine
  36.46 ila 37.78 ms.
- **Değişmemiş bir sayfa için ilk çalıştırma üç satırda daha yüksekti:** bir `GET` medyanda küçük
  sayfa için 0.393 ms, büyük sayfa için 0.617 ms sürdü; diğer iki çalıştırma 0.293 ila 0.350 ms ve
  0.548 ila 0.550 ms sürmüştü, 0.1.13'ün 0.282 ila 0.349 ms ve 0.489 ila 0.551 ms'si gibi; HTTP
  üzerinden MCP 0.402 ila 0.403 ms yerine 0.459 ms sürdü; HTTP API aynı çalıştırmada 0.318 ms sürdü,
  0.1.13'tekinden düşük. Diğer satırlar 0.1.13'ün aralıklarına 0.012 ms içinde kaldı. `Host`
  başlığının karşılaştırmasının bir maliyeti olup olmadığı ayrıca ölçülmedi.

### 0.1.14'te Linux'ta sıfırdan bir kurulum

`install` aşaması, 0.1.7 altında anlatıldığı gibi üç çalıştırma, `9311720` noktasındaki çalışma
kopyasından; bunun programı, `Cargo.toml`'un hâlâ 0.1.13 olarak verdiği sürüm numarası dışında
yayımlanan programdır; ham çıktının 0.1.13 adını vermesinin nedeni budur. Her yanıt durumu, sürümü,
nasıl hazırlandığı ve gövdesi için denetlendi. Çalıştırmalar 0.83 ila 0.84 arası bir yükte başladı.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.7 s | 0.7 s | 0.8 s |
| Toolchain, indirildi ve kuruldu | 21.0 s | 20.4 s | 20.3 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 8.9 s | 8.8 s | 8.9 s |
| Kurulu komutun boyutu | 1,738,576 bayt | 1,738,376 bayt | 1,738,536 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.11 s | 14.36 s | 13.90 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.10 s | 14.35 s | 13.90 s |
| Sonrasında önbellek klasörünün boyutu | 105,764,320 bayt | 105,764,447 bayt | 105,764,724 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 115.80 ms | 110.47 ms | 112.79 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 29.69 ila 30.09 | 30.86 ila 39.72 | 48.54 ila 48.58 | 50.60 ila 53.27 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.278 ila 0.377 | 0.350 ila 0.407 | 0.503 ila 0.505 | 0.533 ila 0.541 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.105 ila 6.274 | 8.692 ila 9.011 | 22.713 ila 22.888 | 24.181 ila 29.193 |
| Kaydetmenin kendisi | 200 | 0.090 ila 0.155 | 181.182 ila 258.586 | 0.078 ila 0.145 | 0.154 ila 0.197 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.246 ila 6.435 | 188.848 ila 266.902 | 22.832 ila 23.040 | 24.280 ila 29.415 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ms | 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.5 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 153.3 ila 159.6 MiB |  |

Sayıların söyledikleri, yoğun bir makinede ölçülen 0.1.13 bölümüne göre:

- **Tek seferlik kurulum 43.9 ila 44.7 saniye sürdü,** 0.1.13'teki 52.2 ila 62.2 saniye yerine:
  toolchain 25.0 ila 30.1 s yerine 20.3 ila 21.0 s, derleme 9.7 ila 11.5 s yerine 8.8 ila 8.9 s ve
  ilk başlatma 16.6 ila 16.9 s yerine 13.9 ila 14.4 s, daha düşük bir yükte. Kurulan komut 1,738,376
  ila 1,738,576 bayttır, 0.1.13'ten 6,208 ila 6,448 bayt fazla.
- **Sunucunun bir başlatılmasından sonraki ilk istek ve bir değişiklikten sonraki ilk istek
  0.1.13'teki kadar ya da daha kısa sürer:** `examples/calculator.rs` için, kaydetmenin sonundan
  sayılarak, 30.1 ila 30.4 ms yerine 29.7 ila 30.1 ms ve 6.3 ila 8.0 ms yerine 6.1 ila 6.3 ms.
  Değişmemiş bir istek iki çalıştırmada eskisi gibi 0.278 ve 0.286 ms, ikinci çalıştırmada 0.377 ms
  sürdü.
- **Kaydetmenin kendisi küçük sayfa için medyanda 0.09 ila 0.16 ms ve p95'te 181 ila 259 ms sürdü;**
  disk dönen bir sabit disktir.

### 0.1.14'te ilk başlatma ve boyut

| Ölçüm | 0.1.13 | 0.1.14 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.61 ila 14.77 s | 14.32 ila 14.89 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | kurulduğu hâliyle 1,727,488 bayt | 1,733,920 bayt |
| temiz bir target dizininden `cargo build --release` | 8.62 s, 0.1.13 bölümünde | 8.80 s, 0.86 yükte |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 792,072 bayt | 792,072 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 34.0 ila 35.9 MiB | 34.0 ila 35.9 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 34.0 ila 35.9 MiB | 34.0 ila 35.9 MiB |

İki sürümün ilk başlatmaları örtüşür. Hazırlanmış kütüphane aynıdır. İkili dosya yüzde 0.4 daha
büyüktür, kurulu 0.1.13'ten 6,432 bayt fazla. Benchmark'ın 2,000 hazırlığı boyunca sunucu iki
sürümde de büyümedi.

### 0.1.14'te 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması, sürüm başına bir çalıştırma, 18:47'de, 0.6 yükte.

| Okuma anı | 0.1.13, sunucu | 0.1.14, sunucu | 0.1.13, analiz süreci | 0.1.14, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 75.9 MiB | 118.2 MiB | 126.7 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.0 MiB | 82.0 MiB | 134.2 MiB | 131.5 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 134.8 MiB | 132.6 MiB |

- **Sunucu 0.1.13'teki kadar bellek kullanır.** Analiz süreci 24 sayfanın ilk hazırlığından sonra
  0.1.13'ün 8.5 MiB üstünde, iki değişiklikten sonra 2.7 ve 2.2 MiB altında kaldı, her biri bir
  çalıştırmayla. Analiz sürecinin kodu değişmedi; 0.1.13'te aynı satır 0.1.12'nin 2.3 MiB altı ile
  2.7 MiB üstü arasında kalmıştı.

## 0.1.13

2026-12-04 tarihinde, 0.0.3 altında anlatılan Linux makinesinde, aynı toolchain ile ve 0.1.1 ila
0.1.12 ölçümleriyle makinenin aynı başlatılışından sonra, iki turda ölçüldü (aşağıdaki yüke
bakın). Bir isteğin izlediği yolda değişenler: `serve` ve `mcp` için yalnızca bir isteğin başlık
baytlarının okunurken tutulduğu yer; böylece okunamayan bir isteğe verilen yanıt, ulaştığı kapının
başlıklarını alabilir; sunucu böyle bir yanıtı değiştirmeden iletir. Yeni olan, kendi aşaması olan
playground'dur.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,727,504 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.12, 1,516,368 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | iki tur. 14:08 ile 15:27 arasındaki ilk tur her aşamayı çalıştırdı; bu sırada makinenin başka bir projesi testlerini ve derlemelerini çalıştırıyordu, son dakikanın yükü 54'e kadar çıktı (onun crate'leri için `rustc` ve `rust-lld`); `measure.py`'ın 0.9'un altında bir yük için yaptığı 24 beklemeden 2'si buna ulaştı. Bu turun `benchmarks` ve `starts` aşamaları bir karşılaştırmayı taşımadı ve `pause` ile `interface` ile birlikte, 15:40 ile 16:15 arasında, 0.4 ila 3.5 yükte ikinci bir turda yeniden çalıştırıldı; bu turda 17 beklemeden 10'u eşiğe ulaştı ve tutulan çalıştırmalar diğer süreçlerin 0.02 ila 1.06 işlemcisiyle karşılaştı. Bu dört aşamanın tabloları ikinci turdandır; ilk tur bu bölümün sonunda anlatılır ve `research/2026-12-04-playground/measure/` içinde saklanır |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, depodaki `measure.py` ile `aa1e014` commit'i üzerinde ölçüldü; bu commit'in
kodu, `Cargo.toml` dosyasının hâlâ 0.1.12 olarak verdiği sürüm numarası dışında yayımlanan koddur.
Her tablo, bir sütun aksini söylemedikçe milisaniye cinsinden, üç çalıştırmanın en düşük ve en
yüksek değerini verir; çalıştırma başına tek değer içeren tek seferlik kurulum tablosu, satır
başına 15 başlatma içeren `pause` aşamasının tablosu ve sürüm başına tek çalıştırma içeren 24
sayfalık tablo hariç. Hazırlanmış kütüphaneler benchmark'ın her çalıştırmasından önce sayfa
önbelleğinden çıkarıldı. `written`, `long` ve `endurance` aşamaları 0.1.13 için çalıştırılmadı:
yorumlayıcının ve hazırlığın kodu değişmedi.

### 0.1.13'te istekler

`tests/acceptance.rs` benchmark'ı, 0.1.12'ye karşı üç ve 0.1.13'e karşı üç çalıştırma,
dönüşümlü olarak, ikinci turda. Tutulan çalıştırmalar 0.1.12 için diğer süreçlerin 1.04, 1.06 ve
0.51 işlemcisiyle, 0.1.13 için 0.75, 0.48 ve 0.15 işlemcisiyle karşılaştı.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.12 medyan | 0.1.12 p95 | 0.1.13 medyan | 0.1.13 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.860 ila 7.330 | 10.145 ila 11.102 | 6.742 ila 7.330 | 7.583 ila 9.914 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 36.009 ila 37.749 | 46.652 ila 52.253 | 35.191 ila 41.117 | 38.647 ila 51.099 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.160 ila 0.174 | 0.206 ila 0.259 | 0.159 ila 0.186 | 0.224 ila 0.228 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.614 ila 6.704 | 7.472 ila 29.795 | 6.351 ila 9.865 | 7.602 ila 35.831 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.278 ila 8.543 | 9.355 ila 36.347 | 7.949 ila 22.450 | 11.102 ila 39.586 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.287 ila 14.336 | 11.785 ila 38.417 | 10.278 ila 24.108 | 10.997 ila 39.159 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.243 ila 38.483 | 46.623 ila 51.133 | 36.647 ila 37.899 | 45.588 ila 49.275 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.301 ila 25.611 | 30.756 ila 34.832 | 25.419 ila 25.990 | 26.751 ila 35.791 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.827 ila 34.724 | 35.392 ila 36.770 | 33.337 ila 33.853 | 34.476 ila 35.172 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.610 ila 0.620 | 0.619 ila 0.630 | 0.617 ila 0.667 | 0.629 ila 0.675 |
| Adım sınırının durdurduğu istek | 10 | 525.397 ila 532.090 | 545.978 ila 552.805 | 516.398 ila 527.815 | 524.712 ila 555.037 |

- **7 satırlık hazırlanmış bir sayfanın isteği medyanda 0.159 ila 0.186 ms sürdü,** 0.160 ila
  0.174 ms'ye karşılık, ve her satır 0.1.12'nin aralığıyla örtüştü. 0.1.13'ün ilk çalıştırmasında,
  diğer süreçlerin 0.75 işlemcisiyle, üç satır daha yüksekti: bir düzenlemeden sonraki ilk istek 7
  satırlık program, 59 satırlık program ve tür hatası için medyanda 9.87, 22.45 ve 24.11 ms sürdü;
  diğer iki çalıştırması ise 6.35 ila 6.41, 7.95 ila 8.12 ve 10.28 ila 10.36 ms sürdü, 0.1.12'nin
  6.61 ila 6.70, 8.28 ila 8.54 ve 10.29 ila 14.34 ms'si gibi.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.12 medyan | 0.1.12 p95 | 0.1.13 medyan | 0.1.13 p95 | 0.1.13 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 67.079 ila 111.681 | 86.514 ila 177.960 | 67.036 ila 68.028 | 68.298 ila 189.929 | 100.287 ila 823.904 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.404 ila 0.438 | 0.491 ila 0.756 | 0.405 ila 0.432 | 0.482 ila 0.683 | 0.922 ila 1.205 |
| Depodan okunan liste | 300 | 0.376 ila 0.398 | 0.426 ila 0.698 | 0.366 ila 0.427 | 0.409 ila 0.447 | 0.697 ila 0.745 |

- **Sabit diski iki kez bekleyen bir işin kaydedilmesi medyanda 67.04 ila 68.03 ms sürdü,** 67.08
  ila 111.68 ms'ye karşılık; en yükseği, 0.1.12'nin üçüncü çalıştırması, diğer süreçlerin 0.51
  işlemcisiyle karşılaştı ve onu neyin yavaşlattığı incelenmedi. Zaten kaydedilmiş bir iş 0.404 ila
  0.438 ms'ye karşılık 0.405 ila 0.432 ms, liste 0.376 ila 0.398 ms'ye karşılık 0.366 ila 0.427 ms
  sürdü.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, ikinci turda `pause` aşamasıyla
ölçüldü: satır başına `examples/calculator.rs` ile sunucunun 15 başlatılışı.

| İlk istekten önceki bekleme | 0.1.12 medyan | 0.1.12 en düşük ve en yüksek | 0.1.13 medyan | 0.1.13 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 37.8 | 34.6 ila 44.5 | 35.5 | 34.2 ila 50.1 |
| 0.2 saniye | 27.7 | 26.0 ila 40.3 | 27.6 | 25.9 ila 41.9 |
| 0.5 saniye | 27.9 | 26.6 ila 43.0 | 27.6 | 26.8 ila 38.4 |
| 1.0 saniye | 27.1 | 25.7 ila 30.0 | 27.1 | 25.7 ila 39.4 |

- **İlk istek 0.1.12'deki kadar sürer,** bir duraklamadan sonra 0.3 ms içinde, duraklama olmadan
  37.8 ms'ye karşılık 35.5 ms; bu, ikisinin de dağılımı içindedir: ilk turda aynı satır 35.2 ms'ye
  karşılık 37.4 ms idi.

### 0.1.13'te sıradan sayfalar

Projenin test programları ve kabul örneği, her biri `x=39` ile hazırlanmış bir sayfa olarak ve
test sürecine yerel olarak derlenmiş aynı işlev olarak, 300 ms ısınmadan sonra çalıştırma başına
2,000 kez ölçüldü, ikinci turda. Yerel süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.12 | İstek başına adım, 0.1.13 | 0.1.12 medyan | 0.1.13 medyan | 0.1.13 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.152 ila 0.168 | 0.143 ila 0.173 | 0.161 ila 0.241 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.235 ila 0.266 | 0.218 ila 0.257 | 0.248 ila 0.326 | 0.34 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.337 ila 0.367 | 0.325 ila 0.330 | 0.384 ila 0.532 | 0.50 ila 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.408 ila 0.442 | 0.381 ila 0.417 | 0.430 ila 0.659 | 1.29 ila 1.39 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.384 ila 0.411 | 0.377 ila 0.416 | 0.628 ila 0.658 | 1.69 ila 1.71 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 ila 0.513 | 0.460 ila 0.510 | 0.499 ila 0.709 | 1.86 ila 1.97 |
| `system.rs` | 101 | 39,743 ila 39,908 | 39,775 ila 39,915 | 0.500 ila 0.516 | 0.494 ila 0.535 | 0.535 ila 0.875 | 1.31 ila 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 ila 0.899 | 0.844 ila 0.869 | 0.947 ila 0.997 | 4.46 ila 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.095 ila 1.109 | 1.058 ila 1.084 | 1.135 ila 1.206 | 5.36 ila 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.418 ila 3.493 | 3.347 ila 3.497 | 3.907 ila 4.679 | 26.45 ila 27.43 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.136 ila 9.167 | 8.714 ila 8.907 | 9.844 ila 10.115 | 81.68 ila 85.60 |

- **On bir programdan sekizi 0.1.12'nin aralıkları içinde yanıt verir ya da onlarla örtüşür,** aynı
  adım sayısıyla; `system.rs`, `HashMap`'ini iki sürümde de rastgele baytlardan başlatır.
- **`examples/vorgaenge`, `collections.rs` ve `integers.rs` her çalıştırmada daha düşüktü,** 0.337
  ila 0.367 ms'ye karşılık 0.325 ila 0.330 ms, 1.095 ila 1.109 ms'ye karşılık 1.058 ila 1.084 ms ve
  9.14 ila 9.17 ms'ye karşılık 8.71 ila 8.91 ms, aynı adımlarla. Yorumlayıcı değişmedi ve neden
  daha düşük oldukları incelenmedi. İlk turda `examples/vorgaenge` de daha düşüktü, 0.341 ila
  0.361 ms'ye karşılık 0.327 ila 0.335 ms; `collections.rs`, 1.071 ila 1.074 ms'ye karşılık 1.054
  ila 1.082 ms, ve `integers.rs`, 9.09 ila 9.19 ms'ye karşılık 8.87 ila 9.32 ms ile örtüştü.

### 0.1.13'te aynı çağrı dört yoldan

`interface` aşaması, 0.1.2 bölümündeki gibi: iki sayfalık bir klasör üzerinde `--api` ile bir
sunucu ve `rusterpret mcp` ile bir sunucu, 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs`, Python'daki bir istemci tarafından dört yoldan sorgulandı, ikinci turda, diğer
süreçlerin 0.02 ila 0.04 işlemcisiyle. Aşama yalnızca yeni programı ölçer. 0.1.12'nin sayıları,
yoğun bir makinede ölçülmüş olan kendi bölümündekilerdir.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.282 ila 0.349 | 0.334 ila 0.387 | 0.780 ila 0.911 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.377 ila 0.390 | 0.391 ila 0.403 | 0.594 ila 0.945 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.399 ila 0.402 | 0.416 ila 0.425 | 0.587 ila 0.798 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.091 ila 0.095 | 0.097 ila 0.107 | 0.140 ila 0.168 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.489 ila 0.551 | 0.566 ila 0.597 | 1.137 ila 1.225 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.579 | 0.603 ila 0.608 | 1.193 ila 1.318 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.608 ila 0.609 | 0.634 ila 0.638 | 1.186 ila 1.368 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.289 ila 0.299 | 0.298 ila 0.594 | 0.458 ila 0.696 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 6.995 ila 7.100 | 7.579 ila 8.058 | 11.921 ila 56.627 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.408 ila 7.520 | 7.915 ila 8.043 | 9.135 ila 11.068 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.505 ila 7.591 | 8.101 ila 8.137 | 10.904 ila 39.652 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.824 ila 6.871 | 7.708 ila 9.456 | 33.949 ila 65.633 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 37.231 ila 37.476 | 43.457 ila 44.519 | 51.933 ila 58.017 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.460 ila 37.586 | 48.844 ila 49.779 | 52.096 ila 54.555 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.437 ila 38.238 | 44.398 ila 51.118 | 51.490 ila 56.676 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.587 ila 37.077 | 41.088 ila 43.207 | 49.751 ila 50.772 |

- **Her satır 0.1.12 bölümünün aralıkları içinde ya da altındaydı,** değişmemiş bir sayfa için de
  bir değişiklikten sonra da: küçük sayfa için bir değişiklikten sonra 6.70 ila 11.64 ms'ye
  karşılık 6.82 ila 7.59 ms, büyük sayfa için 37.36 ila 136.10 ms'ye karşılık 36.59 ila 38.24 ms.

### 0.1.13'te playground

Bu sürümde yeni olan `playground` aşaması, üç çalıştırma; her biri sınırı olmayan 15 oturumluk bir
playground, önizlemeleri ikinci bir portta ve oturumlarının klasörleri sabit diskte. Her
çalıştırma 15 oturumu birbiri ardına başlatır ve her birinden ilk önizlemesini ister, her oturumun
iki sürecinin ve playground'un kendisinin yerleşik belleğini okur, bir oturumu 2,000 kez sorgular
ve sayfasını 200 kez kaydeder, her kaydetmede düğmenin yeni bir etiketi olur, ve her oturumu
sıfırlar. Ardından aynı sayfayı `serve` ile sunar ve aynı sayıda sorgular ve kaydeder; bu,
playground'un karşılaştırıldığı ölçüdür. Her yanıt göstermesi gereken etiket ve bu isteğin onu
hazırlayıp hazırlamadığı bakımından denetlenir. Sayfa `examples/playground/index.rs`, 124 satır.
Çalıştırmalar diğer süreçlerin 0.04, 0.89 ve 1.05 işlemcisiyle karşılaştı, bittiklerinde yük 3.3
ila 4.0 idi. Python'da bir istemci, her istek için yeni bir bağlantı.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: |
| Bir oturumun başlatılması: yanıtına kadar `POST /.rusterpret/playground/session` | 15 | 7.798 ila 8.278 | 8.241 ila 8.769 | 8.433 ila 11.574 |
| Bir oturumun, sayfasını hazırlayan ilk önizlemesi | 15 | 71.027 ila 74.184 | 76.057 ila 81.528 | 80.605 ila 89.293 |
| Değişmemiş bir önizleme | 2000 | 0.507 ila 0.512 | 0.544 ila 0.683 | 1.122 ila 4.606 |
| Arayüz üzerinden, önizleme onu gösterene kadar bir kaydetme | 200 | 24.211 ila 29.481 | 33.028 ila 49.072 | 65.665 ila 224.742 |
| Bir sıfırlama: oturum sona erer ve yenisi başlar | 15 | 10.734 ila 11.067 | 11.336 ila 14.659 | 12.168 ila 191.696 |
| Bir sıfırlamadan sonraki ilk önizleme | 15 | 71.786 ila 74.789 | 78.588 ila 86.766 | 84.756 ila 86.893 |
| `serve` ile aynı sayfa: değişmemiş bir `GET` | 2000 | 0.379 ila 0.393 | 0.449 ila 0.502 | 0.859 ila 4.205 |
| `serve` ile aynı sayfa: diske bir kaydetme ve `GET` | 200 | 23.633 ila 27.146 | 28.110 ila 91.019 | 60.187 ila 383.226 |

| Yerleşik bellek | Çalıştırma başına örnek sayısı | Medyan |
| --- | ---: | ---: |
| İlk önizlemesinden sonra bir oturumun sunucusu | 15 | 31.7 MiB |
| İlk önizlemesinden sonra bir oturumun analiz süreci | 15 | 96.1 ila 96.3 MiB |
| İlk önizlemesinden sonra bir oturumun iki süreci | 15 | 127.8 ila 127.9 MiB |
| 200 kaydetmeden sonra bir oturumun iki süreci | 1 | 142.4 ila 142.5 MiB |
| 15 oturumla playground'un kendisi | 1 | 28.8 MiB |

- **Bir oturum yaklaşık 8 ms'de başlar ve ilk önizlemesi 71 ila 74 ms sürer.** Bir oturum, kendi
  analiz süreci olan kendi başına bir süreçtir; bu yüzden ilk önizlemesi sayfasını yeni bir analiz
  sürecinde hazırlar; bir sıfırlama aynısını bir kez daha yapar, 11 ms ve 72 ila 75 ms.
- **Değişmemiş bir önizleme medyanda 0.51 ms sürer, aynı çalıştırmada `serve` ile aynı sayfadan
  0.12 ila 0.13 ms fazla.** İstek playground'dan ve oturumdan geçer ve yanıt bir boru üzerinden
  JSON olarak geri gelir.
- **Önizleme gösterene kadar bir kaydetme medyanda 24.2 ila 29.5 ms sürer, aynı çalıştırmada diske
  bir kaydetme ve `serve` ile bir `GET`'ten 0.6 ila 2.3 ms fazla.**
- **Bir oturum ilk önizlemesinden sonra iki sürecinde 128 MiB tutar,** sunucusunda 31.7 MiB ve
  analiz sürecinde 96 MiB, 200 kaydetmeden sonra ise 142 MiB. Bir çalıştırmanın 15 oturumu birlikte
  yaklaşık 1.9 GiB tuttu ve bir playground'un varsayılan olarak tuttuğu 8 oturum yaklaşık 1.0 GiB
  tutar. Playground'un kendisi 15 oturumla 28.8 MiB tutar.

### 0.1.13'te Linux'ta sıfırdan bir kurulum

`install` aşaması, üç çalıştırma, 0.1.7 altında anlatıldığı gibi, `aa1e014` üzerindeki checkout'tan;
bu checkout'un kodu, `Cargo.toml` dosyasının hâlâ 0.1.12 olarak verdiği sürüm numarası dışında
yayımlanan koddur; tablo bu yüzden 0.1.12 adını verir. Her yanıt durumu, sürümü, nasıl hazırlandığı
ve gövdesi bakımından denetlendi ve her yanıt ham bir dosyanın bir satırıdır. Çalıştırmalar 3.5, 5.8
ve 11.5 yükte başladı; sonuncusu makinenin başka bir projesinin derlemesi sırasında.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.8 s | 0.7 s | 3.7 s |
| Toolchain, indirildi ve kuruldu | 28.1 s | 25.0 s | 30.1 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 11.4 s | 9.7 s | 11.5 s |
| Kurulu komutun boyutu | 1,732,168 bayt | 1,732,128 bayt | 1,732,160 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 16.59 s | 16.78 s | 16.86 s |
| Bunun içinde standart kütüphanenin hazırlanması | 16.58 s | 16.77 s | 16.86 s |
| Sonrasında önbellek klasörünün boyutu | 105,767,704 bayt | 105,768,205 bayt | 105,768,126 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 117.89 ms | 115.38 ms | 114.97 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.08 ila 30.37 | 31.98 ila 34.36 | 49.45 ila 50.59 | 55.86 ila 73.20 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.276 ila 0.292 | 0.357 ila 0.398 | 0.390 ila 0.537 | 0.550 ila 0.605 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.292 ila 8.002 | 7.469 ila 10.944 | 23.024 ila 23.251 | 25.153 ila 25.959 |
| Kaydetmenin kendisi | 200 | 0.139 ila 130.974 | 38.687 ila 453.123 | 0.225 ila 5.901 | 0.267 ila 24.101 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.471 ila 139.651 | 45.312 ila 461.034 | 23.328 ila 28.859 | 27.484 ila 51.409 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.5 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 155.1 ila 162.2 MiB |  |

Sayıların söyledikleri, yine yoğun bir makinede ölçülmüş olan 0.1.12 bölümüne karşılık:

- **Tek seferlik kurulum 52.2 ila 62.2 saniye sürdü,** 0.1.12'nin iki çalıştırmasındaki 44.9 ve
  47.5 saniyeye ve üçüncüsündeki 102.5 saniyeye karşılık. Toolchain'in indirilip kurulması 25.0 ila
  30.1 s sürdü, 0.1.12'nin daha sakin iki çalıştırmasındaki 20.5 ila 23.1 s'ye karşılık; derleme
  8.5 ila 9.2 s'ye karşılık 9.7 ila 11.5 s, ilk başlatma 15.1 s'ye karşılık 16.6 ila 16.9 s.
  Bunun hangi kısmının yük, hangi kısmının yeni kod olduğu ayrı ölçülmedi; ikinci turun, daha düşük
  yükte 0.1.12 ile dönüşümlü ilk başlatmaları örtüşür (aşağıda). Kurulan komut 1,732,128 ila
  1,732,168 bayttır, 0.1.12'den 207,568 ila 207,688 bayt fazla; bunun 58,721 baytı, içine
  derlenen playground sayfasının ve örneğinin dosyalarıdır.
- **Sunucunun bir başlatılışından sonraki ilk istek, değişmemiş bir istek ve bir değişiklikten
  sonraki ilk istek, çalıştırmaların aralıkları içinde 0.1.12'deki kadar sürer:** 30.1 ila
  31.6 ms'ye karşılık 30.1 ila 30.4 ms, 0.28 ila 0.30 ms'ye karşılık 0.28 ila 0.29 ms ve
  `examples/calculator.rs` için, kaydetmenin bitişinden sayılarak, 6.5 ila 7.4 ms'ye karşılık 6.3
  ila 8.0 ms.
- **Kaydetmenin kendisi küçük sayfa için iki çalıştırmada medyanda 79 ve 131 ms sürdü,** üçüncüsünde
  0.14 ms; disk, makinenin başka projelerinin aynı anda yazdığı bir sabit disktir. 0.1.12'nin bir
  kaydetmesi de çalıştırmalarından birinde aynı şekilde 41 ila 45 ms sürmüştü.

### 0.1.13'te ilk başlatma ve boyut

| Ölçüm | 0.1.12 | 0.1.13 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma, ikinci turda | 14.41 ila 14.77 s | 13.85 ila 14.62 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | kurulduğu hâliyle 1,516,368 bayt | 1,727,504 bayt |
| temiz bir target dizininden `cargo build --release` | 7.87 s, 0.1.12 bölümünde | 8.62 s, 0.85 yükte |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 792,072 bayt | 792,072 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 33.8 ila 35.7 MiB | 34.0 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 33.8 ila 35.7 MiB | 34.0 MiB |

İki sürümün ilk başlatmaları örtüşür. Hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya
yüzde 13.9 daha büyüktür, kurulduğu hâliyle 0.1.12'den 211,136 bayt fazla. Playground sayfasının
ve örneğinin dosyaları, 58,721 bayt, içine derlenir; geri kalanın nasıl bölündüğü ölçülmedi.
Benchmark'ın 2,000 hazırlığı boyunca sunucu iki sürümde de büyümedi.

### 0.1.13'te 24 sayfayla bellek

`pages` aşaması, 0.1.4 bölümündeki gibi, sürüm başına bir çalıştırma, 15:08'de, 4.3 yükte.

| Okuma anı | 0.1.12, sunucu | 0.1.13, sunucu | 0.1.12, analiz süreci | 0.1.13, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.6 MiB | 27.1 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 75.9 MiB | 75.9 MiB | 112.2 MiB | 114.9 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.0 MiB | 82.0 MiB | 130.5 MiB | 130.3 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 132.8 MiB | 130.5 MiB |

- **Sunucu 0.1.12'deki kadar bellek tutar,** analiz süreci ise 2.3 MiB aşağısı ile 2.7 MiB yukarısı
  arasındadır, her biri bir çalıştırmayla, önceki sürümler arasındaki gibi.

### 0.1.13 ölçümünün ilk turu

İlk tur yedi aşamanın hepsini 14:08 ile 15:27 arasında çalıştırdı; bu sırada makinenin başka bir
projesi testlerini ve derlemelerini çalıştırıyordu. Sayıları günlük ve beklemelerle birlikte
`research/2026-12-04-playground/measure/first-pass/` içinde, ikinci tur `second-pass/` içinde
saklanır. Yukarıdaki `pages`, `playground` ve `install` aşamaları ilk turdandır: playground
çalıştırmaları diğer süreçlerin 0.04 ila 1.05 işlemcisiyle karşılaştı ve `pages` karşılaştırması
bellekle ilgilidir. Diğerleri şu nedenlerle yeniden ölçüldü:

- **`benchmarks`:** 0.1.13'ün üçüncü çalıştırması 3.3 yükte başladı, diğer projenin 54'e kadar
  yük getiren bir derlemesine denk geldi ve 2 yerine 9 dakika sürdü. `measure.py` onu iki kez
  yeniden çalıştırdı ve diğer süreçlerin 1.55 işlemcisiyle karşılaşan çalıştırmayı tuttu; bu
  çalıştırmada 196 satırlık programın bir düzenlemesinden sonraki ilk istek medyanda 121.8 ms,
  kaydedilen bir iş 1085 ms sürdü. 0.1.12'nin çalıştırmaları 0.75 ve 1.48 işlemciyle karşılaştı ve
  tek tek satırlarda aynı şekilde daha yüksekti.
- **`starts`:** 0.1.12'nin boş bir önbellek klasörüyle ilk başlatması bir kez, 7.4 yükte, 150.34 s
  sürdü; diğer iki başlatması 15.1 ila 18.0 s, 0.1.13 ise 14.9 ila 15.9 s sürdü; temiz bir target
  dizininden release derlemesi 5.2 yükte 46.26 s sürdü. Bunlar sonuç değil, yükün kanıtlarıdır.
- **`interface`:** üç çalıştırmanın hepsinde ve dört yolun hepsinde küçük sayfanın bir
  değişikliğinden sonraki ilk istek medyanda 22.73 ila 33.17 ms sürdü, bir kez de HTTP üzerinden MCP
  ile 97.14 ms, diğer süreçlerin 0.31 ila 0.94 işlemcisiyle; 0.1.12 bölümünde ise 6.70 ila
  11.64 ms idi; büyük sayfa önceki gibi 36.52 ila 39.06 ms sürdü. Aynı klasörde yan yana,
  `serve --api`, yanında bir `rusterpret mcp` ve değişikliklerden önce 2,000 istekle, iki program
  da 5 ila 7 yükte 7.0 ila 7.6 ms sürdü ve ikinci turda aşama 6.8 ila 7.6 ms verdi. İlk turu küçük
  sayfa için neyin yavaşlattığı bulunamadı; bu, sürümün bir özelliği değildir.
- **`pause`**, bir dakika sürdüğü için yeniden çalıştırıldı: duraklama olmadan ilk turda 35.2 ms'ye
  karşılık 37.4 ms, ikincisinde 37.8 ms'ye karşılık 35.5 ms verdi.

## 0.1.12

2026-12-04 tarihinde 10:07 ile 10:56 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ila 0.1.11 ölçümleriyle makinenin aynı başlatılışından sonra, yoğun bir
makinede ölçüldü (aşağıdaki yüke bakın). Bir isteğin izlediği yolda değişenler: sunucu bir sayfanın
kaynağını her istekte ve teslim ettiği her dosyayı, sunulan klasörün açık bir tanımlayıcısından
başlayarak `O_NOFOLLOW` ile okur; bu, hazırlanmış bir sayfanın her isteğinde bir `openat`, bir
`close` ve bir `lseek` fazladır (bkz. "0.1.12'de istek başına bir açık klasör fazla"); arayüzün
işlemleri yollarını bir sayfanın çağrıları gibi yürür; ve arayüz açıkken derleyici bir sayfanın
dosyalarını aynı yürüyüşle okur.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,520,104 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.11, 1,487,272 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | yoğun. Makinenin diğer iki projesinin testleri, fuzzing'i ve Miri'si bütün sabah, aynı diskte çalıştı ve 08:00 ile 10:07 arasında sakin bir makine beklemek sonuç vermedi. Her çalıştırmadan önce `measure.py` son dakikanın yük ortalamasının 0.9'un altına inmesini bekledi ve beklemeyi yazdırdı: 19 beklemeden 9'u eşiğe ulaştı, 10'u ulaşmadı, sekizi 60 s ve ikisi 300 s sonra, sonlarında 1.80 ila 11.06 yükle; ardından yine de ölçtü. Diğer süreçler, benchmark'ın 0.1.11 ile çalıştırmalarında 0.34 ila 1.33, 0.1.12 ile olanlarda 0.05 ila 0.61 işlemci, `interface` aşamasının üç çalıştırmasında 0.12, 1.67 ve 2.08 işlemci kullandı. `install` aşaması bunları saymaz; üç çalıştırması 4.75, 4.03 ve 2.86 yükte başladı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `starts`, `pause`, `pages`,
`interface` ve `install` aşamalarıyla, kodu yayımlanan kod olan `3f7f65c` commit'i üzerinde ölçüldü.
Yan yana karşılaştırmalar nasıl ölçüldüklerini kendileri söyler. Her tablo, üç çalıştırmanın en
düşük ve en yüksek değerini verir; bir sütun aksini söylemedikçe milisaniye cinsinden. Bunun
istisnaları, çalıştırma başına tek değerle tek seferlik kurulumun tablosu, satır başına 15
başlatmayla `pause` aşamasının tablosu, sürüm başına tek çalıştırmayla 24 sayfalık tablo ve yan yana
karşılaştırmalardır. Hazırlanmış kütüphaneler, benchmark'ın her çalıştırmasından önce sayfa
önbelleğinden atıldı. `written`, `long` ve `endurance` aşamaları 0.1.12 için çalıştırılmadı: analiz
süreçleri bir sayfanın dosyalarını yalnızca arayüz açıkken başka bir yolla okur, bu aşamalar ise
arayüzü kullanmaz; onlar için 0.1.8'in `endurance` sayıları geçerlidir. Yük nedeniyle bu bölümün
sayıları sakin bir makinenin sayıları değildir. İki sürümün aynı aşamada dönüşümlü çalıştığı
yerlerde ikisi de aynı türden yükle karşılaştı; bir satırın sakin bir makinede ölçülmüş olan 0.1.11
bölümüyle karşılaştırıldığı yerlerde metin bunu söyler.

### 0.1.12'de Linux'ta sıfırdan bir kurulum

`install` aşaması, üç çalıştırma, 0.1.7 altında anlatıldığı gibi, `3f7f65c` üzerindeki çalışma
kopyasından. Her yanıtın durum kodu, sürümü, nasıl hazırlandığı ve gövdesi denetlendi ve her yanıt
ham bir dosyanın bir satırıdır. Üç çalıştırmanın üçü de yukarıda anlatılan yükle karşılaştı, en çok
da ilki.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.9 s | 0.8 s | 0.8 s |
| Toolchain, indirildi ve kuruldu | 50.8 s | 20.5 s | 23.1 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 9.2 s | 8.5 s | 8.5 s |
| Kurulu komutun boyutu | 1,524,480 bayt | 1,524,520 bayt | 1,524,560 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 41.58 s | 15.12 s | 15.12 s |
| Bunun içinde standart kütüphanenin hazırlanması | 41.57 s | 15.11 s | 15.11 s |
| Sonrasında önbellek klasörünün boyutu | 105,752,850 bayt | 105,752,128 bayt | 105,752,064 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 113.48 ms | 114.08 ms | 117.44 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.10 ila 31.56 | 34.06 ila 42.06 | 49.49 ila 50.74 | 57.56 ila 64.69 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.277 ila 0.302 | 0.371 ila 0.388 | 0.381 ila 0.458 | 0.554 ila 0.601 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.486 ila 7.358 | 9.258 ila 12.039 | 23.344 ila 24.294 | 26.730 ila 34.536 |
| Kaydetmenin kendisi | 200 | 0.162 ila 45.167 | 30.310 ila 400.027 | 0.193 ila 41.014 | 0.268 ila 276.456 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.774 ila 53.834 | 39.210 ila 410.190 | 23.550 ila 66.202 | 27.200 ila 301.836 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 81.1 ila 92.3 MiB |  |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 156.6 ila 160.8 MiB |  |

Sayılar ne söylüyor, sakin bir makinede ölçülmüş olan 0.1.11 bölümüne kıyasla:

- **Tek seferlik kurulum ikinci ve üçüncü çalıştırmada 44.9 ve 47.5 saniye sürdü,** 0.1.11 için 41.8
  ila 43.4 saniyeye karşılık; ilk çalıştırmada ise 102.5 saniye sürdü: onun toolchain'inin indirilip
  kurulması 50.8 s, ilk başlatılışı 41.6 s sürdü, başlarken yük 4.75 idi. Diğer iki çalıştırmada
  standart kütüphane ilk başlatmada 14.2 ila 14.5 s'ye karşılık 15.1 s, derleme ise 7.6 ila 7.9 s'ye
  karşılık 8.5 ila 9.2 s sürdü. Kurulu komut 1,491,808 ila 1,491,880 bayta karşılık 1,524,480 ila
  1,524,560 bayttır ve önbellek klasörü 11,246 ila 12,392 bayt daha küçüktür; bu incelenmedi.

- **İlk başlatmadan sonraki ilk istek 113 ila 117 ms sürer,** 111 ila 116 ms'ye karşılık. Sunucunun
  daha sonraki bir başlatılmasından sonra küçük sayfa için 30.1 ila 31.6 ms, modüllü sayfa için 49.5
  ila 50.7 ms sürer; 29.5 ila 30.1 ms ve 47.9 ila 49.6 ms'ye karşılık.

- **Değişmemiş bir istek küçük sayfa için 0.28 ila 0.30 ms sürer,** 0.28 ila 0.29 ms'ye karşılık;
  modüllü sayfa için 0.39 ila 0.51 ms'ye karşılık 0.38 ila 0.46 ms sürer, Python ile yazılmış
  istemciyle.

- **Bir değişiklikten sonraki ilk istek küçük sayfa için 6.5 ila 7.4 ms sürer,** modüllü sayfa için
  23.3 ila 24.3 ms, kaydetmenin sonundan itibaren sayılarak; 6.2 ila 6.3 ms ve 22.4 ila 22.7 ms'ye
  karşılık. Kaydetmenin kendisi ilk iki çalıştırmada medyanda 0.16 ila 0.21 ms, üçüncüsünde 41 ila
  45 ms sürdü; bunun nedeni incelenmedi.

### 0.1.12'de istekler

`tests/acceptance.rs` dosyasının benchmark'ı, dönüşümlü olarak 0.1.11'a karşı üç ve 0.1.12'e karşı
üç çalıştırma.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.11 medyan | 0.1.11 p95 | 0.1.12 medyan | 0.1.12 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.739 ila 7.209 | 10.148 ila 11.518 | 6.734 ila 7.085 | 7.442 ila 10.777 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.960 ila 35.518 | 47.221 ila 50.534 | 34.982 ila 47.973 | 48.951 ila 56.515 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.144 ila 0.198 | 0.173 ila 0.250 | 0.179 ila 0.206 | 0.220 ila 0.270 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.202 ila 6.622 | 6.904 ila 7.573 | 6.374 ila 6.624 | 7.318 ila 7.831 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.189 ila 8.268 | 9.418 ila 36.969 | 8.037 ila 8.339 | 8.773 ila 11.660 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.326 ila 10.693 | 15.387 ila 46.151 | 10.257 ila 10.410 | 15.108 ila 15.968 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 37.358 ila 40.291 | 50.003 ila 52.240 | 36.686 ila 37.178 | 43.347 ila 50.052 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.592 ila 25.952 | 29.091 ila 38.784 | 25.389 ila 33.583 | 27.894 ila 119.152 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.885 ila 34.569 | 35.351 ila 42.064 | 32.512 ila 34.189 | 34.883 ila 35.064 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.554 ila 0.559 | 0.567 ila 0.573 | 0.530 ila 0.557 | 0.562 ila 0.569 |
| Adım sınırının durdurduğu istek | 10 | 518.741 ila 524.226 | 524.431 ila 537.178 | 506.139 ila 525.614 | 524.977 ila 544.513 |

- **7 satırlık hazırlanmış bir sayfanın isteği medyanda 0.179 ila 0.206 ms sürdü,** 0.144 ila 0.198
  ms'ye karşılık; en hızlı isteği her çalıştırma çiftinde 0.1.11'inkinden 6 ila 16 µs yukarıdaydı,
  0.134 ila 0.135 ms'ye karşılık 0.140 ila 0.151 ms. Nedeni istek başına bir açık klasör fazlasıdır,
  aşağıda.

- **Diğer satırlar, çalıştırmaların aralıkları içinde, 0.1.11'deki kadar ya da daha kısa sürer,**
  örneğin 7 satırlık programın düzenlenmesinden sonra 6.20 ila 6.62 ms'ye karşılık 6.37 ila 6.62 ms,
  196 satırlık programın düzenlenmesinden sonra 37.36 ila 40.29 ms'ye karşılık 36.69 ila 37.18 ms ve
  `fib(27)` için 33.89 ila 34.57 ms'ye karşılık 32.51 ila 34.19 ms. İki satır bazı çalıştırmalarda
  daha yüksekti: yeni bir sürecin ilk isteği medyanda iki çalıştırmada 34.98 ve 36.30 ms,
  üçüncüsünde 47.97 ms sürdü; üçüncünün en hızlı isteği 34.20 ms sürdü. Bir modülün düzenlenmesinden
  sonraki ilk istek ise bir çalıştırmada 25.39 ms, diğer ikisinde 30.23 ve 33.58 ms sürdü; bu ikisi
  diğer süreçlerin 0.59 ve 0.61 işlemcisiyle ve 49.4 ile 119.2 ms'lik bir p95 ile karşılaştı; 0.1.11
  için 25.59 ila 25.95 ms'ye karşılık.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.11 medyan | 0.1.11 p95 | 0.1.12 medyan | 0.1.12 p95 | 0.1.12 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 78.128 ila 78.525 | 134.608 ila 301.749 | 67.220 ila 137.792 | 78.817 ila 226.415 | 100.593 ila 1443.084 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.392 ila 0.426 | 0.539 ila 0.739 | 0.423 ila 0.429 | 0.504 ila 0.732 | 1.022 ila 1.216 |
| Depodan okunan liste | 300 | 0.369 ila 0.396 | 0.397 ila 0.419 | 0.376 ila 0.398 | 0.397 ila 0.660 | 0.709 ila 0.718 |

- **Sabit diske iki kez bekleyen bir kaydın saklanması medyanda 67.22 ila 137.79 ms sürdü,** 78.13
  ila 78.53 ms'ye karşılık; 0.1.11 kendi bölümünde, sakin bir makinede, 67.00 ila 67.02 ms sürmüştü.
  Zaten saklanmış bir kayıt 0.392 ila 0.426 ms'ye karşılık 0.423 ila 0.429 ms, liste ise 0.369 ila
  0.396 ms'ye karşılık 0.376 ila 0.398 ms sürdü.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.11 medyan | 0.1.11 en düşük ve en yüksek | 0.1.12 medyan | 0.1.12 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 35.1 | 34.1 ila 1254.5 | 35.9 | 34.5 ila 49.5 |
| 0.2 saniye | 27.3 | 25.7 ila 35.0 | 27.2 | 25.9 ila 30.2 |
| 0.5 saniye | 26.6 | 25.8 ila 29.2 | 27.5 | 26.4 ila 44.0 |
| 1.0 saniye | 27.3 | 25.8 ila 40.8 | 27.6 | 26.6 ila 28.3 |

- **İlk istek medyanda 0.1.11'deki kadar ya da 0.9 ms'ye kadar daha uzun sürer:** beklemesiz 35.1
  ms'ye karşılık 35.9 ms, bir beklemeden sonra ise 26.6 ila 27.3 ms'ye karşılık 27.2 ila 27.6 ms.

### 0.1.12'de istek başına bir açık klasör fazla

0.1.11 bir sayfanın kaynağını her istekte yoluyla okuyordu. 0.1.12 sunulan klasörü kanonik yoluyla
`O_PATH` ve `O_NOFOLLOW` kullanarak, ardından kaynağı ona göre açar; böylece arada bir bağlantıyla
değiştirilen bir klasör başka bir yere götürmez. `tests/programs/doubled.rs` sayfasının 100
değişmemiş isteği üzerinde, 3 ısınma isteğinden sonra, iki sürüm de etiketlerinden ve
commit'lerinden `cargo install --path` ile derlenmiş olarak `strace` ile sayıldığında, 0.1.12'nin
bir isteği 0.1.11'in bir isteğinden bir `openat`, bir `close` ve bir `lseek` fazla yapar ve diğer
her sistem çağrısını aynı sayıda yapar: 1'e karşılık 2 `openat`, 2'ye karşılık 3 `close` ve
`read_to_string` çağrısının açık bir dosya üzerinde yaptığı `lseek`. HTTP üzerinden Python ile
yazılmış bir istemciyle dönüşümlü olarak, 5.5 ila 9.1 yükte 300 isteklik dokuz turda sorulduğunda,
kurulu 0.1.11 turların medyanlarında 0.269 ila 0.295 ms, 0.1.11 kodu 0.273 ila 0.312 ms ve 0.1.12
kodu 0.273 ila 0.306 ms sürdü; ikisi de aynı yolla derlenmişti: birkaç mikrosaniyelik bir fark bu
istemcinin saçılımından küçüktür. Rust ile yazılmış istemcisiyle benchmark, en hızlı isteklerde 6
ila 16 µs'lik bir fark gösterir; bunun ne kadarının üç çağrıdan geldiği ayrıca ölçülmedi. Klasörü
istekler arasında açık tutmak bu çağrıları kazandırır ve açık iştir
(`research/2026-12-04-request-reads`).

### 0.1.12'de sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.11 | İstek başına adım, 0.1.12 | 0.1.11 medyan | 0.1.12 medyan | 0.1.12 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.143 ila 0.192 | 0.177 ila 0.193 | 0.220 ila 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.204 ila 0.247 | 0.229 ila 0.271 | 0.329 ila 0.372 | 0.34 ila 0.36 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.323 ila 0.357 | 0.335 ila 0.349 | 0.399 ila 0.545 | 0.54 ila 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 ila 0.395 | 0.390 ila 0.427 | 0.450 ila 0.692 | 1.26 ila 1.35 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.379 ila 0.389 | 0.372 ila 0.388 | 0.430 ila 0.652 | 1.67 ila 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.461 ila 0.483 | 0.469 ila 0.478 | 0.507 ila 0.740 | 1.87 ila 1.90 |
| `system.rs` | 101 | 39,745 ila 39,852 | 39,775 ila 39,912 | 0.507 ila 0.523 | 0.502 ila 0.529 | 0.536 ila 0.877 | 1.25 ila 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.833 ila 0.851 | 0.842 ila 0.849 | 0.941 ila 0.965 | 4.23 ila 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.052 ila 1.088 | 1.061 ila 1.106 | 1.154 ila 1.793 | 5.22 ila 5.40 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.329 ila 3.381 | 3.428 ila 3.470 | 3.678 ila 4.606 | 24.87 ila 25.96 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.983 ila 9.145 | 9.131 ila 9.168 | 10.470 ila 16.016 | 82.02 ila 85.43 |

- **On bir programın onu 0.1.11'deki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her biri
  öncekiyle aynı sayıda adım yürütür; `system.rs` kendi `HashMap` yapısını iki sürümde de rastgele
  baytlardan başlatır.

- **`math.rs` her çalıştırmada daha yüksekti,** aynı adımlarla: 3.33 ila 3.38 ms'ye karşılık 3.43
  ila 3.47 ms. Yan yana, Python ile yazılmış bir istemciyle 10.7 ila 11.0 yükte 200 isteklik yedi
  turda, kurulu 0.1.11, 0.1.11 kodu ve 0.1.12 kodu, ikisi de `cargo install --path` ile derlenmiş
  olarak, turların medyanlarında 3.618 ila 3.760, 3.579 ila 3.760 ve 3.568 ila 3.723 ms sürdü; koda
  uyan bir sıra olmadan, 0.1.11'de olduğu gibi (`research/2026-12-04-request-reads`).

### 0.1.12'de aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: `--api` ile bir sunucu ve `rusterpret mcp` ile bir
sunucu, iki sayfalık bir klasör üzerinde, 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs`; Python ile yazılmış bir istemci tarafından dört yoldan soruldu. Aşama yalnızca
yeni programı ölçer. 0.1.11'in sayıları kendi bölümündekilerdir ve sakin bir makinede ölçülmüştür.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.298 ila 0.353 | 0.377 ila 0.411 | 0.757 ila 0.898 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.385 ila 0.402 | 0.400 ila 0.462 | 0.654 ila 0.831 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.408 ila 0.428 | 0.426 ila 0.491 | 0.552 ila 0.932 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.091 ila 0.097 | 0.097 ila 0.103 | 0.167 ila 0.200 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.561 ila 0.589 | 0.626 ila 0.916 | 1.240 ila 2.524 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.591 ila 0.638 | 0.623 ila 1.072 | 1.204 ila 4.480 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.622 ila 0.676 | 0.659 ila 1.329 | 1.188 ila 3.763 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.293 ila 0.315 | 0.560 ila 0.564 | 0.692 ila 0.717 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 7.111 ila 7.904 | 7.808 ila 9.005 | 9.055 ila 50.419 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.408 ila 8.554 | 8.164 ila 154.014 | 59.912 ila 521.879 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.268 ila 11.637 | 8.138 ila 230.837 | 11.242 ila 1014.234 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.698 ila 7.639 | 8.309 ila 9.933 | 33.637 ila 63.889 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 37.356 ila 42.906 | 44.248 ila 90.308 | 54.003 ila 358.259 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.709 ila 51.374 | 50.273 ila 232.571 | 54.640 ila 527.526 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 38.018 ila 62.001 | 49.198 ila 250.643 | 52.443 ila 657.871 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.391 ila 136.103 | 50.424 ila 240.904 | 113.487 ila 827.357 |

- **İlk çalıştırmada, diğer süreçlerin 0.12 işlemcisiyle, değişmemiş bir sayfa için her satır
  0.1.11'in aralığı içinde ya da en fazla 0.006 ms yukarısındaydı:** küçük sayfa için tarayıcı, HTTP
  API ve HTTP üzerinden MCP yoluyla en fazla 0.349, 0.380 ve 0.404 ms'ye karşılık 0.353, 0.385 ve
  0.408 ms, büyük sayfa için HTTP üzerinden MCP yoluyla 0.616 ms'ye karşılık 0.622 ms;
  benchmark'taki gibi birkaç mikrosaniye. **Bir değişiklikten sonra en fazla 0.38 ms yukarıdaydı,**
  büyük sayfa için standart girdi üzerinden MCP yoluyla en fazla 37.010 ms'ye karşılık 37.391 ms.

- **Diğer iki çalıştırma diğer süreçlerin 1.67 ve 2.08 işlemcisiyle karşılaştı** ve daha yüksekti:
  değişmemiş bir sayfa için 0.676 ms'ye kadar, büyük sayfanın bir değişikliğinden sonra medyanda
  136.1 ms'ye kadar.

### 0.1.12'de ilk başlatma ve boyut

| Ölçüm | 0.1.11 | 0.1.12 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.07 ila 14.80 s | 14.64 ila 14.78 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | kurulduğu hâliyle 1,487,272 bayt | 1,520,104 bayt |
| temiz bir target dizininden `cargo build --release` | 7.75 s, 0.1.11 bölümünde | 7.87 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 792,072 bayt | 792,072 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 33.7 ila 35.6 MiB | 33.8 ila 35.7 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 33.7 ila 35.6 MiB | 33.8 ila 35.7 MiB |

İki sürümün ilk başlatılışları örtüşür; her biri 0.9'un altında bir yük bekledi ve ona ulaştı.
Hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde 2.2 daha büyüktür, kurulu hâliyle
0.1.11'den 32,832 bayt fazla. 0.1.12, arayüzün işlemleri ve derleyici için yürüyüşü, sunucunun bağlı
okumalarını ve uzantısız bir dosya kuralını ekler. Benchmark'ın 2,000 hazırlaması boyunca sunucu iki
sürümde de büyümedi.

### 0.1.12'de 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması, sürüm başına bir çalıştırma, saat 10:47'de, 8 yükte.

| Okuma anı | 0.1.11, sunucu | 0.1.12, sunucu | 0.1.11, analiz süreci | 0.1.12, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.5 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 75.9 MiB | 75.9 MiB | 124.2 MiB | 124.0 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.0 MiB | 82.0 MiB | 130.5 MiB | 129.2 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 130.6 MiB | 135.4 MiB |

- **Sunucu 0.1.11'deki kadar bellek kullanır,** analiz süreci ise her biri tek çalıştırmayla 1.3 MiB
  aşağısı ile 4.8 MiB yukarısı arasındadır; 0.1.11'de aynı biçimde 0.1.10'un 0.5 ila 3.9 MiB
  yukarısındaydı.

## 0.1.11

2026-12-03 tarihinde 23:34 ile ertesi günün 00:02'si arasında, 0.0.3 altında anlatılan Linux
makinesinde, aynı toolchain ile ve 0.1.1 ila 0.1.10 ölçümleriyle makinenin aynı başlatılışından
sonra ölçüldü. Bir isteğin izlediği yolda değişenler: bir sayfanın yol alan her çağrısı o yolu
sunulan klasörün açık bir tanımlayıcısından başlayarak yürür, bir istek bu tanımlayıcıyı böyle ilk
çağrısında açar ve yorumlayıcı `chdir`, `futimens` ve `fsetattrlist` çağrılarını yanıtlar. Hiçbir
dosya fonksiyonu çağırmayan bir sayfa 0.1.10'dakiyle aynı kodu çalıştırır. Ölçümün saat 23:26'daki
ilk başlatılışı durduruldu, çünkü aday sürüm hâlâ 0.1.10 numarasını taşıyordu ve bu yüzden
hazırlanmış kütüphanesini eski programla paylaşıyordu; ölçüm sürecine ulaşmayan bir durdurma onu
altı dakika boyunca ikinci başlatılışın yanında çalışır hâlde bıraktı. İkisi de durduruldu, sonuç
klasörü boşaltıldı ve bu bölümdeki her şey saat 23:34'teki başlatılıştan gelir.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,487,232 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.10, 1,442,272 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. Her çalıştırmadan önce `measure.py` son dakikanın yük ortalamasının 0.9'un altına inmesini bekledi ve beklemeyi yazdırdı: her biri eşiğe ulaşan 19 bekleme, en uzunu 60 s sonra. Benchmark'ın her çalıştırması sırasında diğer süreçler 0.04 ila 0.09 işlemci kullandı. `install` aşaması onları saymaz. Makinenin başka bir projesi bu zaman aralığı için ağır işini erteledi |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `starts`, `pause`, `pages`,
`interface` ve `install` aşamalarıyla, kodu yayımlanan kod olan `e5d4f0e` commit'i üzerinde
ölçüldü; çalışma ağacı yalnızca belgelerdeki değişiklikleri içeriyordu. Yan yana karşılaştırmalar
nasıl ölçüldüklerini kendileri söyler. Her tablo, üç çalıştırmanın en düşük ve en yüksek değerini
verir; bir sütun aksini söylemedikçe milisaniye cinsinden. Bunun istisnaları, çalıştırma başına tek
değerle tek seferlik kurulumun tablosu, satır başına 15 başlatmayla `pause` aşamasının tablosu,
sürüm başına tek çalıştırmayla 24 sayfalık tablo ve yan yana karşılaştırmalardır. Hazırlanmış
kütüphaneler, benchmark'ın her çalıştırmasından önce sayfa önbelleğinden atıldı. `written`, `long`
ve `endurance` aşamaları 0.1.11 için çalıştırılmadı: analiz süreçleri değişmedi ve onlar için
0.1.8'in `endurance` sayıları geçerlidir.

### 0.1.11'de Linux'ta sıfırdan bir kurulum

`install` aşaması, üç çalıştırma, 0.1.7 altında anlatıldığı gibi, `e5d4f0e` üzerindeki çalışma
kopyasından. Her yanıtın durum kodu, sürümü, nasıl hazırlandığı ve gövdesi denetlendi ve her yanıt
ham bir dosyanın bir satırıdır.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.6 s | 0.7 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 20.6 s | 19.0 s | 20.5 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 7.6 s | 7.7 s | 7.9 s |
| Kurulu komutun boyutu | 1,491,808 bayt | 1,491,880 bayt | 1,491,808 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.50 s | 14.42 s | 14.25 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.50 s | 14.42 s | 14.24 s |
| Sonrasında önbellek klasörünün boyutu | 105,764,168 bayt | 105,764,096 bayt | 105,764,456 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 111.41 ms | 115.40 ms | 116.21 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 29.54 ila 30.13 | 31.76 ila 33.06 | 47.93 ila 49.58 | 50.16 ila 67.46 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.280 ila 0.292 | 0.349 ila 0.354 | 0.388 ila 0.506 | 0.483 ila 0.534 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.246 ila 6.345 | 8.579 ila 9.392 | 22.438 ila 22.691 | 23.395 ila 31.691 |
| Kaydetmenin kendisi | 200 | 0.152 ila 0.185 | 459.439 ila 506.471 | 0.081 ila 0.148 | 0.179 ila 0.249 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.403 ila 6.538 | 468.155 ila 517.465 | 22.565 ila 22.858 | 23.580 ila 32.001 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ms | 7 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.2 MiB | |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 156.5 ila 159.4 MiB | |

Sayılar ne söylüyor, 0.1.10 bölümüne kıyasla:

- **Tek seferlik kurulum bu makinede 41.8 ila 43.4 saniye sürer,** 0.1.10 için 42.2 ila 42.6
  saniyeye karşılık: rustup için 0.6 ila 0.7 s, süresi ağa bağlı olan 1.5 GB boyutundaki toolchain
  için 19.0 ila 20.6 s, derleme için 7.3 ila 7.5 s'ye karşılık 7.6 ila 7.9 s ve ilk başlatmada
  standart kütüphane için 14.2 ila 14.5 s. Kurulu komut 1,446,672 ila 1,446,824 bayta karşılık
  1,491,808 ila 1,491,880 bayttır; önbellek klasörü de 11,097 ila 12,231 bayt daha büyüktür, bu konu
  incelenmedi.
- **İlk başlatmadan sonraki ilk istek 111 ila 116 ms sürer,** 112 ila 118 ms'ye karşılık. Sunucunun
  daha sonraki bir başlatılmasından sonra küçük sayfa için 29.5 ila 30.1 ms, modüllü sayfa için 47.9
  ila 49.6 ms sürer; 29.6 ila 30.3 ms ve 47.8 ila 49.1 ms'ye karşılık.
- **Değişmemiş bir istek küçük sayfa için 0.28 ila 0.29 ms sürer,** 0.28 ms'ye karşılık; modüllü
  sayfa için 0.39 ila 0.51 ms, 0.38 ila 0.50 ms'ye karşılık; istemci Python ile yazılmıştır.
- **Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren sayıldığında küçük sayfa
  için 6.2 ila 6.3 ms,** modüllü sayfa için 22.4 ila 22.7 ms sürer; 6.4 ila 6.5 ms ve 22.4 ila 22.9
  ms'ye karşılık. Kaydetmenin kendisi medyanda 0.08 ila 0.19 ms sürdü; küçük sayfa için p95 değeri,
  0.1.10'da olduğu gibi bu makinenin sabit diskinde, 459 ila 506 ms idi.

### 0.1.11'de istekler

`tests/acceptance.rs` dosyasının benchmark'ı, dönüşümlü olarak 0.1.10'a karşı üç ve 0.1.11'e karşı
üç çalıştırma.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.10 medyan | 0.1.10 p95 | 0.1.11 medyan | 0.1.11 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.813 ila 7.016 | 7.727 ila 10.241 | 6.955 ila 7.148 | 8.153 ila 10.149 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 35.422 ila 35.751 | 51.149 ila 53.446 | 35.092 ila 35.971 | 50.187 ila 52.572 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.174 ila 0.194 | 0.233 ila 0.257 | 0.144 ila 0.165 | 0.181 ila 0.223 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.441 ila 6.659 | 7.567 ila 9.787 | 6.388 ila 6.506 | 7.433 ila 8.066 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.260 ila 8.370 | 10.478 ila 12.398 | 8.091 ila 8.170 | 10.952 ila 11.779 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.149 ila 10.582 | 15.641 ila 16.663 | 10.275 ila 10.316 | 14.278 ila 16.299 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.412 ila 37.202 | 42.812 ila 47.380 | 36.304 ila 36.663 | 43.179 ila 43.964 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.303 ila 25.844 | 26.812 ila 33.023 | 25.265 ila 25.507 | 27.747 ila 28.831 |
| `fib(27)` isteği, yorumlanmış | 30 | 32.361 ila 33.369 | 34.425 ila 45.572 | 33.471 ila 33.782 | 34.959 ila 36.104 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.602 ila 0.624 | 0.610 ila 0.631 | 0.608 ila 0.650 | 0.617 ila 0.661 |
| Adım sınırının durdurduğu istek | 10 | 497.417 ila 514.858 | 520.192 ila 544.723 | 499.488 ila 517.631 | 530.534 ila 546.586 |

- **Bu tablodaki istekler, `fib(27)` dışında, 0.1.10'daki kadar ya da daha kısa sürer.**
  Hazırlanmış 7 satırlık bir sayfanın bir isteği medyanda 0.174 ila 0.194 ms'ye karşılık 0.144 ila
  0.165 ms, 59 satırlık programın bir düzenlemesinden sonraki ilk istek de 8.26 ila 8.37 ms'ye
  karşılık 8.09 ila 8.17 ms sürdü. Medyanların aralıkları diğer her satırda örtüşür; örneğin 7
  satırlık programın düzenlenmesinden sonra 6.44 ila 6.66 ms'ye karşılık 6.39 ila 6.51 ms, 196
  satırlık programın düzenlenmesinden sonra 36.41 ila 37.20 ms'ye karşılık 36.30 ila 36.66 ms ve
  adım sınırında 497.4 ila 514.9 ms'ye karşılık 499.5 ila 517.6 ms.
- **`fib(27)` her çalıştırmada daha yüksekti,** 32.36 ila 33.37 ms'ye karşılık 33.47 ila 33.78 ms,
  yüzde 1.2 ila 3.4; en düşük değer en düşükle, en yüksek değer en yüksekle karşılaştırıldığında.
  Yan yana, yedişer turluk iki seride, her program aynı sayfayı kendine ait bir portta dönüşümlü
  olarak yanıtladı: iki seride de crates.io'dan kurulduğu hâliyle 0.1.10 ile her biri bir çalışma
  kopyasından `cargo install --path` ile derlenmiş 0.1.10 kodu ve 0.1.11 kodu; ikinci seride ayrıca
  her biri paketlenmiş bir crate'ten crates.io'nun derlediği şekilde derlenmiş 0.1.10 kodu ve 0.1.11
  kodu, birinci seride ise ölçülen çalışma kopyasının release derlemesi, 32.35 ms ile. Turların
  medyanları, birinci ve ikinci seride, kurulan 0.1.10 için 31.55 ve 31.38 ms idi; yani bu sürüm,
  burada kendi kodundan yapılan her derlemeden daha hızlıydı: çalışma kopyasından 32.26 ve 33.34 ms,
  paketlenmiş crate'ten 32.69 ms. 0.1.11 kodu çalışma kopyasından 32.43 ve 32.34 ms, paketlenmiş
  crate'ten 32.58 ms sürdü. Aynı şekilde derlendiğinde 0.1.11, 0.1.10 kadar hızlıdır; fark, açık
  işlerin tek bir yorumlayıcının iki derlemesi için anlattığı gibi, derlemeyi izler
  (`research/2026-12-04-side-by-side`).

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.10 medyan | 0.1.10 p95 | 0.1.11 medyan | 0.1.11 p95 | 0.1.11 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 67.016 ila 67.326 | 100.594 ila 129.209 | 66.996 ila 67.020 | 68.313 ila 100.326 | 111.753 ila 156.160 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.477 ila 0.507 | 0.841 ila 0.910 | 0.415 ila 0.420 | 0.553 ila 0.768 | 1.151 ila 1.274 |
| Depodan okunan liste | 300 | 0.385 ila 0.413 | 0.436 ila 0.469 | 0.388 ila 0.390 | 0.458 ila 0.666 | 0.716 ila 0.728 |

- **Saklama 0.1.10'daki kadar sürer, zaten saklanmış bir kayıt ise daha kısa sürer:** yeni bir kayıt
  için 67.02 ila 67.33 ms'ye karşılık 67.00 ila 67.02 ms, zaten saklanmış bir kayıt için 0.477 ila
  0.507 ms'ye karşılık 0.415 ila 0.420 ms ve liste için 0.385 ila 0.413 ms'ye karşılık 0.388 ila
  0.390 ms.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.10 medyan | 0.1.10 en düşük ve en yüksek | 0.1.11 medyan | 0.1.11 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 35.7 | 33.6 ila 1229.5 | 35.3 | 33.8 ila 49.2 |
| 0.2 saniye | 27.3 | 25.0 ila 40.1 | 27.1 | 25.4 ila 41.8 |
| 0.5 saniye | 26.8 | 26.3 ila 41.4 | 26.9 | 26.1 ila 42.4 |
| 1.0 saniye | 27.2 | 26.4 ila 40.0 | 27.2 | 26.4 ila 29.2 |

- **İlk istek her beklemeden sonra 0.1.10'daki kadar sürer:** beklemesiz medyanda 35.7 ms'ye
  karşılık 35.3 ms, bir beklemeden sonra ise 26.8 ila 27.3 ms'ye karşılık 26.9 ila 27.2 ms.

### 0.1.11'de sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.10 | İstek başına adım, 0.1.11 | 0.1.10 medyan | 0.1.11 medyan | 0.1.11 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.167 ila 0.210 | 0.144 ila 0.192 | 0.164 ila 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.215 ila 0.254 | 0.225 ila 0.265 | 0.329 ila 0.368 | 0.33 ila 0.34 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.332 ila 0.337 | 0.334 ila 0.372 | 0.385 ila 0.536 | 0.49 ila 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.382 ila 0.428 | 0.392 ila 0.395 | 0.467 ila 0.651 | 1.30 ila 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.375 ila 0.413 | 0.386 ila 0.420 | 0.571 ila 0.640 | 1.66 ila 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 ila 0.461 | 0.465 ila 0.531 | 0.506 ila 0.745 | 1.88 ila 1.89 |
| `system.rs` | 101 | 39,745 ila 39,863 | 39,745 ila 39,940 | 0.509 ila 0.539 | 0.503 ila 0.540 | 0.573 ila 0.604 | 1.24 ila 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 ila 0.874 | 0.842 ila 0.885 | 0.942 ila 1.026 | 4.30 ila 4.60 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.051 ila 1.095 | 1.073 ila 1.161 | 1.241 ila 1.302 | 5.39 ila 5.54 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.326 ila 3.349 | 3.406 ila 3.463 | 4.076 ila 4.617 | 24.56 ila 26.42 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.798 ila 9.088 | 9.004 ila 9.131 | 10.201 ila 10.552 | 76.63 ila 84.95 |

- **On bir programın dokuzu 0.1.10'daki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her biri
  öncekiyle aynı sayıda adım yürütür; `system.rs` kendi `HashMap` yapısını iki sürümde de rastgele
  baytlardan başlatır.
- **`numbers.rs` ve `math.rs` her çalıştırmada daha yüksekti,** aynı adımlarla: 0.454 ila 0.461
  ms'ye karşılık 0.465 ila 0.531 ms ve 3.33 ila 3.35 ms'ye karşılık 3.41 ila 3.46 ms. Yan yana,
  `fib(27)` için olduğu gibi, `math.rs` kurulan 0.1.10 ile 3.32 ila 3.50 ms, paketlenmiş bir
  crate'ten 0.1.10 koduyla 3.585 ila 3.635 ms ve aynı şekilde derlenmiş 0.1.11 koduyla 3.578 ila
  3.619 ms sürdü. Çalışma kopyasından derlendiğinde 0.1.11, turların medyanında 0.1.10'un yüzde 2.2
  üzerindeydi: 3.522 ms'ye karşılık 3.600 ms. `integers.rs` beş programın hepsiyle 9.05 ila 9.96
  ms, `numbers.rs` de 0.570 ila 0.761 ms sürdü; kodu izleyen bir sıra olmadan.

### 0.1.11'de aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister. Bu aşama
yalnızca yeni programı ölçer. 0.1.10'un sayıları onun bölümündekilerdir.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.289 ila 0.349 | 0.357 ila 0.373 | 0.695 ila 0.884 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.319 ila 0.380 | 0.347 ila 0.398 | 0.561 ila 0.626 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.343 ila 0.404 | 0.420 ila 0.446 | 0.581 ila 0.640 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.088 ila 0.110 | 0.102 ila 0.180 | 0.142 ila 0.251 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.555 ila 0.628 | 0.589 ila 0.722 | 1.083 ila 1.226 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.587 ila 0.699 | 0.612 ila 0.731 | 1.164 ila 1.209 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.615 ila 0.616 | 0.642 ila 0.647 | 1.217 ila 1.283 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.274 ila 0.299 | 0.552 ila 0.590 | 0.649 ila 0.685 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 7.041 ila 7.089 | 7.558 ila 7.928 | 10.224 ila 13.347 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.235 ila 7.515 | 7.908 ila 8.445 | 10.995 ila 30.355 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.414 ila 7.491 | 7.867 ila 8.527 | 11.268 ila 26.066 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.770 ila 6.845 | 7.733 ila 10.141 | 14.822 ila 71.092 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 36.902 ila 37.650 | 47.308 ila 47.772 | 55.716 ila 62.164 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.378 ila 37.854 | 45.135 ila 50.819 | 51.743 ila 59.869 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.665 ila 37.893 | 48.092 ila 50.864 | 53.788 ila 151.778 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.501 ila 37.010 | 42.773 ila 44.259 | 48.228 ila 63.559 |

- **Her yol 0.1.10 bölümündeki kadar sürer;** on altı satırın hepsinde medyanların aralıkları
  örtüşür. Üç çalıştırmanın ilki, tarayıcı ve HTTP API'si üzerinden büyük sayfa için daha yüksekti:
  0.552 ila 0.555 ve 0.584 ila 0.588 ms'ye karşılık 0.628 ve 0.699 ms; diğer iki çalıştırma 0.555
  ila 0.556 ve 0.587 ila 0.588 ms sürdü.

### 0.1.11'de ilk başlatma ve boyut

| Ölçüm | 0.1.10 | 0.1.11 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.40 ila 14.56 s | 14.34 ila 14.70 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | kurulduğu hâliyle 1,442,272 bayt | 1,487,232 bayt |
| temiz bir target dizininden `cargo build --release` | 7.21 s, 0.1.10 bölümünde | 7.75 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 792,072 bayt | 792,072 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 33.8 ila 35.7 MiB | 33.8 ila 35.8 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 33.8 ila 35.7 MiB | 33.8 ila 35.8 MiB |

İki sürümün ilk başlatmaları örtüşür. Hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde
3.1 daha büyük, kurulduğu hâliyle 0.1.10'dan 44,960 bayt fazla. 0.1.11 yürüyüşü, sondaki bir eğik
çizgi için her sistemin kurallarını ve üç çağrı ekler. Benchmark'ın 2,000 hazırlaması boyunca
sunucu iki sürümde de büyümedi.

### 0.1.11'de 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması; sürüm başına bir çalıştırma, saat 23:54'te.

| Okuma anı | 0.1.10, sunucu | 0.1.11, sunucu | 0.1.10, analiz süreci | 0.1.11, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 75.9 MiB | 75.9 MiB | 123.1 MiB | 124.8 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.0 MiB | 82.0 MiB | 129.2 MiB | 131.2 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.3 MiB | 82.3 MiB | 130.7 MiB | 134.6 MiB |

- **Sunucu 0.1.10'daki kadar bellek kaplar;** analiz süreci de, birer çalıştırmayla, 0.5 ila 3.9 MiB
  yukarıda yer alır. Onun kodu değişmedi ve 0.1.10'da da aynı şekilde 0.1.9'un 0.2 ila 4.3 MiB
  aşağısında yer almıştı.

## 0.1.10

2026-12-03 tarihinde 20:33 ile 21:05 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ila 0.1.9 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. Bir
isteğin izlediği yolda değişenler: `#[track_caller]` özniteliği yalnızca Miri için var olan bir
kütüphane fonksiyonu artık çağıranının konumunu almaz, analiz böyle bir özniteliğin satırını
toolchain'in kaynağından okur, standart hataya yapılan bir yazma panic hook'unun iki notuna karşı
denetlenir ve `/proc` bulunmayan yerde bir klasör `/.vol` üzerinden listelenir. `38ea394` aday
sürümünün saat 15:47'deki ilk ölçümü, hazırlanmış bir sayfanın her isteğini 0.1.9'dakinden daha
yavaş gösterdi; nedeni bulundu ve düzeltildi, o ölçümün hiçbir sayısı 0.1.10'un bir sayısı olarak
aktarılmaz (bkz. [değişiklik günlüğündeki](CHANGELOG.md) "Kütüphaneyi her istekte okuyan
hazırlanmış bir sayfa"). `664db9f` sürümünün saat 19:44'teki ikinci bir ölçümü kısmen meşgul bir
makinede çalıştı ve o da aktarılmaz.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,442,416 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.9, 1,422,912 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. Her çalıştırmadan önce `measure.py` son dakikanın yük ortalamasının 0.9'un altına inmesini bekledi ve beklemeyi yazdırdı: her biri eşiğe ulaşan 19 bekleme, en uzunu 175 s sonra. Benchmark'ın her çalıştırması sırasında diğer süreçler 0.04 ila 0.08 işlemci kullandı. `install` aşaması onları saymaz. Makinenin başka bir projesi bu zaman aralığı için ağır işini erteledi |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface`,
`pages` ve `install` aşamalarıyla, kodu yayımlanan kod olan `58ec278` commit'i üzerinde ölçüldü;
yalnızca yan yana karşılaştırmalar bunun dışındadır, onlar da nasıl ölçüldüklerini kendileri söyler.
Her tablo, üç çalıştırmanın en düşük ve en yüksek değerini verir; bir sütun aksini söylemedikçe
milisaniye cinsinden. Bunun istisnaları, çalıştırma başına tek değerle tek seferlik kurulumun
tablosu, satır başına 15 başlatmayla `pause` aşamasının tablosu, sürüm başına tek çalıştırmayla 24
sayfalık tablo ve yan yana karşılaştırmalardır. Hazırlanmış kütüphaneler, benchmark'ın her
çalıştırmasından önce sayfa önbelleğinden atıldı. `written`, `long` ve `endurance` aşamaları 0.1.10
için çalıştırılmadı: analiz süreçleri bellek tutacak bir biçimde değişmedi ve onlar için 0.1.8'in
`endurance` sayıları geçerlidir.

### 0.1.10'da Linux'ta sıfırdan bir kurulum

`install` aşaması, üç çalıştırma, 0.1.7 altında anlatıldığı gibi, `58ec278` üzerindeki çalışma
kopyasından. Her yanıtın durum kodu, sürümü, nasıl hazırlandığı ve gövdesi denetlendi ve her yanıt
ham bir dosyanın bir satırıdır.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.7 s | 0.7 s | 0.9 s |
| Toolchain, indirildi ve kuruldu | 19.8 s | 20.1 s | 19.3 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 7.3 s | 7.3 s | 7.5 s |
| Kurulu komutun boyutu | 1,446,824 bayt | 1,446,752 bayt | 1,446,672 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.41 s | 14.52 s | 14.48 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.41 s | 14.51 s | 14.47 s |
| Sonrasında önbellek klasörünün boyutu | 105,752,416 bayt | 105,752,225 bayt | 105,752,999 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 112.12 ms | 117.88 ms | 113.58 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 29.63 ila 30.33 | 31.03 ila 35.49 | 47.82 ila 49.06 | 50.38 ila 50.73 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.277 ila 0.281 | 0.355 ila 0.372 | 0.382 ila 0.504 | 0.485 ila 0.543 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.381 ila 6.510 | 9.541 ila 9.943 | 22.358 ila 22.874 | 23.610 ila 26.861 |
| Kaydetmenin kendisi | 200 | 0.168 ila 0.184 | 518.539 ila 580.035 | 0.080 ila 0.103 | 0.199 ila 0.249 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.596 ila 6.778 | 526.273 ila 591.186 | 22.476 ila 23.005 | 23.762 ila 30.038 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ila 6 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 91.2 ila 92.2 MiB | |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 151.8 ila 159.9 MiB | |

Sayılar ne söylüyor, aynı gün daha önce ölçülen 0.1.9 bölümüne kıyasla:

- **Tek seferlik kurulum bu makinede 42 ila 43 saniye sürer,** 0.1.9 için 42 ila 45 saniyeye
  karşılık: rustup için 0.7 ila 0.9 s, süresi ağa bağlı olan 1.5 GB boyutundaki toolchain için 19.3
  ila 20.1 s, derleme için 7.3 ila 7.5 s ve ilk başlatmada standart kütüphane için 14.4 ila 14.5 s.
- **İlk başlatmadan sonraki ilk istek 112 ila 118 ms sürer,** 106 ila 114 ms'ye karşılık. Sunucunun
  daha sonraki bir başlatılmasından sonra küçük sayfa için 29.6 ila 30.3 ms, modüllü sayfa için 47.8
  ila 49.1 ms sürer; 30.0 ila 30.4 ms ve 47.3 ila 48.4 ms'ye karşılık.
- **Değişmemiş bir istek küçük sayfa için 0.28 ms sürer,** 0.1.9'daki gibi; modüllü sayfa için 0.38
  ila 0.50 ms, 0.50 ila 0.51 ms'ye karşılık; istemci Python ile yazılmıştır.
- **Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren sayıldığında küçük sayfa
  için 6.4 ila 6.5 ms,** modüllü sayfa için 22.4 ila 22.9 ms sürer; 6.2 ila 6.4 ms ve 22.2 ila 22.4
  ms'ye karşılık. Kaydetmenin kendisi medyanda 0.08 ila 0.18 ms sürdü; küçük sayfa için p95 değeri,
  bu makinenin sabit diskinde, 519 ila 580 ms idi.

### 0.1.10'da istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.9 medyan | 0.1.9 p95 | 0.1.10 medyan | 0.1.10 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.960 ila 7.213 | 7.852 ila 10.219 | 6.800 ila 7.063 | 9.275 ila 11.147 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 35.529 ila 37.348 | 52.228 ila 53.038 | 35.333 ila 36.837 | 49.262 ila 52.554 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.142 ila 0.209 | 0.172 ila 0.259 | 0.162 ila 0.193 | 0.217 ila 0.233 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.437 ila 6.446 | 7.921 ila 9.300 | 6.357 ila 6.569 | 7.310 ila 9.037 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.065 ila 8.241 | 9.232 ila 11.698 | 8.035 ila 8.326 | 9.562 ila 10.991 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.257 ila 10.353 | 13.813 ila 15.121 | 10.293 ila 10.367 | 11.446 ila 13.330 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.374 ila 36.770 | 43.304 ila 45.542 | 36.543 ila 37.051 | 44.031 ila 44.913 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.252 ila 25.509 | 27.313 ila 33.047 | 25.327 ila 25.588 | 26.751 ila 31.748 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.312 ila 33.483 | 34.510 ila 35.196 | 33.777 ila 34.277 | 35.416 ila 35.482 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.579 ila 0.606 | 0.589 ila 0.611 | 0.570 ila 0.609 | 0.578 ila 0.615 |
| Adım sınırının durdurduğu istek | 10 | 509.183 ila 532.577 | 539.932 ila 562.619 | 521.000 ila 523.128 | 527.237 ila 555.438 |

- **Bu tablodaki her istek, `fib(27)` dışında, 0.1.9'daki kadar sürer.** Medyanların aralıkları
  diğer her satırda örtüşür; örneğin 7 satırlık programın düzenlenmesinden sonra 6.44 ila 6.45
  ms'ye karşılık 6.36 ila 6.57 ms, 196 satırlık programın düzenlenmesinden sonra 36.37 ila 36.77
  ms'ye karşılık 36.54 ila 37.05 ms ve adım sınırında 509.2 ila 532.6 ms'ye karşılık 521.0 ila 523.1
  ms.
- **`fib(27)` her çalıştırmada daha yüksekti,** 33.31 ila 33.48 ms'ye karşılık 33.78 ila 34.28 ms,
  yüzde 1.4 ila 2.4; en düşük değer en düşükle, en yüksek değer en yüksekle karşılaştırıldığında.
  Yan yana, 0.1.9'un kodu 0.1.10 gibi ve 0.1.10'un üç commit'i aynı şekilde derlenmiş olarak,
  `fib(27)` 0.1.9'un koduyla 31.7 ila 32.9 ms, 0.1.10'un yorumlayıcının döngüsünde yaptığı her
  değişikliği içeren `eebaa8f` ile 31.8 ila 32.6 ms, ondan önceki commit ile 32.4 ila 33.4 ms ve
  `eebaa8f` commit'inden yalnızca çeviride ayrılan yayının koduyla 32.2 ila 32.9 ms sürdü
  (`research/2026-12-03-library-sources` içindeki `fib-side-by-side.txt`). Fark kodla değil,
  derlemeden derlemeye değişir; açık işler bunu tek bir yorumlayıcının iki derlemesi için anlatır.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.9 medyan | 0.1.9 p95 | 0.1.10 medyan | 0.1.10 p95 | 0.1.10 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 66.938 ila 67.314 | 78.388 ila 112.121 | 66.851 ila 67.054 | 68.163 ila 78.895 | 90.052 ila 145.831 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.486 ila 0.515 | 0.593 ila 0.851 | 0.478 ila 0.515 | 0.628 ila 0.944 | 1.341 ila 1.457 |
| Depodan okunan liste | 300 | 0.391 ila 0.430 | 0.440 ila 0.469 | 0.387 ila 0.396 | 0.404 ila 0.680 | 0.707 ila 0.742 |

- **Saklama 0.1.9'daki kadar sürer,** aynı zaman aralığında: yeni bir kayıt için 66.9 ila 67.3
  ms'ye karşılık 66.9 ila 67.1 ms, zaten saklanmış bir kayıt için 0.49 ila 0.52 ms'ye karşılık 0.48
  ila 0.52 ms ve liste için 0.39 ila 0.43 ms'ye karşılık 0.39 ila 0.40 ms.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.9 medyan | 0.1.9 en düşük ve en yüksek | 0.1.10 medyan | 0.1.10 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 37.2 | 33.4 ila 1133.8 | 35.5 | 34.0 ila 50.7 |
| 0.2 saniye | 26.8 | 26.0 ila 41.9 | 26.7 | 26.3 ila 36.6 |
| 0.5 saniye | 27.0 | 26.0 ila 28.2 | 26.9 | 25.8 ila 42.6 |
| 1.0 saniye | 27.1 | 26.2 ila 43.6 | 26.9 | 25.5 ila 39.1 |

- **İlk istek her beklemeden sonra 0.1.9'daki kadar ya da daha kısa sürer:** beklemesiz medyanda
  37.2 ms'ye karşılık 35.5 ms, bir beklemeden sonra ise 26.8 ila 27.1 ms'ye karşılık 26.7 ila 26.9
  ms.

### 0.1.10'da sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.9 | İstek başına adım, 0.1.10 | 0.1.9 medyan | 0.1.10 medyan | 0.1.10 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.162 ila 0.195 | 0.144 ila 0.187 | 0.164 ila 0.242 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.224 ila 0.264 | 0.222 ila 0.254 | 0.273 ila 0.333 | 0.34 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.333 ila 0.353 | 0.331 ila 0.346 | 0.546 ila 0.556 | 0.50 ila 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.384 ila 0.427 | 0.391 ila 0.434 | 0.472 ila 0.489 | 1.30 ila 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 ila 0.376 | 0.378 ila 0.428 | 0.613 ila 0.645 | 1.62 ila 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 ila 0.487 | 0.474 ila 0.513 | 0.544 ila 0.566 | 1.79 ila 1.94 |
| `system.rs` | 101 | 39,664 ila 39,775 | 39,862 ila 39,925 | 0.486 ila 0.497 | 0.503 ila 0.553 | 0.571 ila 0.580 | 1.24 ila 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 ila 0.870 | 0.867 ila 0.870 | 1.002 ila 1.049 | 4.30 ila 4.65 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.054 ila 1.104 | 1.066 ila 1.098 | 1.217 ila 1.255 | 5.19 ila 5.59 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.357 ila 3.376 | 3.390 ila 3.441 | 4.384 ila 4.641 | 24.92 ila 27.13 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.926 ila 8.957 | 8.992 ila 9.092 | 10.290 ila 10.469 | 82.66 ila 87.55 |

- **On bir programın yedisi 0.1.9'daki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her biri
  öncekiyle aynı sayıda adım yürütür.
- **`shapes.rs`, `math.rs` ve `integers.rs` her çalıştırmada daha yüksekti,** aynı adımlarla:
  0.370 ila 0.376 ms'ye karşılık 0.378 ila 0.428 ms, 3.36 ila 3.38 ms'ye karşılık 3.39 ila 3.44 ms
  ve 8.93 ila 8.96 ms'ye karşılık 8.99 ila 9.09 ms. `math.rs` ve `integers.rs` için bu, `fib(27)`
  için olduğu gibi sayıldığında yüzde 0.7 ila 1.9'dur; `fib(27)` ile aynı yönde ve orada anlatılan
  iki derleme arasındaki fark içinde. `shapes.rs` iki çalıştırmada 0.002 ila 0.008 ms, birinde 0.058
  ms daha yüksekti.
- **`system.rs` her çalıştırmada daha yüksekti,** 0.486 ila 0.497 ms'ye karşılık 0.503 ila 0.553
  ms. Onun `HashMap` yapısı iki sürümde de rastgele baytlardan başlar ve 0.1.10'un her
  çalıştırmasında 0.1.9'un çalıştırmalarındakinden 87 ila 261 adım daha fazla yürüttü.
- **`38ea394` aday sürümü bu programların dokuzu için 0.18 ila 0.69 ms daha uzun sürdü** ve nedeni
  düzeltildi. Yan yana, 35,693 adımlık `numbers.rs` sayfası:

| Program | Bir turun medyanı, en düşük | Bir turun medyanı, en yüksek |
| --- | ---: | ---: |
| `99000d0`, 0.1.9'un kodu | 0.568 | 0.718 |
| `6ee3bd3`, bir panic'in konumunun düzeltilmesi | 1.019 | 1.087 |
| `662a14a`, daha sonraki bir aday sürüm | 0.958 | 1.150 |
| `fa1d51d`, ilk düzeltme, bir dosyanın yerine göre | 0.555 | 0.736 |
| `9a3a1d5`, kökene göre düzeltme | 0.573 | 0.791 |

Her program sayfayı kendine ait bir portta sundu ve 20 isteklik ısınmadan sonra her birine turda
300 kez dönüşümlü olarak soruldu; beş ila yedi tur, diğer projelerin 11 ila 17 yük ortalaması
tuttuğu bir makinede. Nedeni `strace` gösterdi: `6ee3bd3` sürümünün her isteği kütüphanenin
1,057,755 baytlık 13 kaynağını açtı, düzeltmelerin her isteği ise hiçbirini açmadı
(`research/2026-12-03-library-sources`).

### 0.1.10'da aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister. Bu aşama
yalnızca yeni programı ölçer. 0.1.9'un sayıları onun bölümündekilerdir; aynı gün daha önce
ölçüldüler.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.296 ila 0.350 | 0.375 ila 0.388 | 0.864 ila 1.029 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.379 ila 0.381 | 0.395 ila 0.398 | 0.570 ila 0.620 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.402 ila 0.404 | 0.417 ila 0.421 | 0.551 ila 0.569 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.088 ila 0.104 | 0.111 ila 0.181 | 0.170 ila 0.252 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.552 ila 0.555 | 0.578 ila 0.603 | 1.139 ila 1.211 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.584 ila 0.588 | 0.613 ila 0.614 | 1.264 ila 1.326 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.613 ila 0.616 | 0.635 ila 0.644 | 1.164 ila 1.383 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.291 ila 0.300 | 0.305 ila 0.658 | 0.651 ila 0.749 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 7.050 ila 7.103 | 8.122 ila 8.545 | 10.003 ila 37.061 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.474 ila 7.529 | 8.094 ila 8.615 | 11.118 ila 42.154 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.472 ila 7.555 | 8.032 ila 8.728 | 10.941 ila 32.499 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.761 ila 6.789 | 7.785 ila 8.512 | 10.451 ila 60.013 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 37.182 ila 37.552 | 43.677 ila 45.712 | 50.127 ila 57.470 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.424 ila 37.761 | 43.896 ila 50.685 | 53.050 ila 298.873 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.461 ila 37.904 | 45.366 ila 48.624 | 52.483 ila 97.615 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.989 ila 37.061 | 42.944 ila 44.471 | 51.136 ila 149.608 |

- **Değişmemiş bir sayfa, biri dışında her yoldan 0.1.9 bölümündeki kadar sürer.** Medyanlar sekiz
  satırın yedisinde örtüşür; örneğin bir tarayıcının büyük sayfayı istediği biçimde 0.555 ila 0.626
  ms'ye karşılık 0.552 ila 0.555 ms. HTTP API'si küçük sayfa için 0.307 ila 0.325 ms'ye karşılık
  0.379 ila 0.381 ms sürdü; bu yine 0.1.8 bölümündeki değerdir.
- **Bir değişiklikten sonra sekiz satırın dördü daha yüksektir,** aralıklarının ortaları arasında
  0.2 ila 0.6 ms: tarayıcı üzerinden küçük sayfa, 6.78 ila 6.90 ms'ye karşılık 7.05 ila 7.10 ms, HTTP
  API'si üzerinden küçük sayfa, HTTP API'si üzerinden büyük sayfa, 36.67 ila 37.32 ms'ye karşılık
  37.42 ila 37.76 ms, ve standart girdi üzerinden MCP ile büyük sayfa. 0.1.9 bölümü sekiz saat önce
  ölçülmüştü. İki sürümü dönüşümlü olarak çalıştıran benchmark, 7 satırlık programın ve
  196 satırlık programın bir düzenlemesinden sonraki ilk isteği 0.1.9'daki kadar hızlı bulur.

### 0.1.10'da ilk başlatma ve boyut

| Ölçüm | 0.1.9 | 0.1.10 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.13 ila 14.83 s | 14.51 ila 14.76 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | kurulduğu hâliyle 1,422,912 bayt | 1,442,416 bayt |
| temiz bir target dizininden `cargo build --release` | 7.34 s, 0.1.9 bölümünde | 7.21 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 787,551 bayt | 792,072 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 33.9 ila 34.0 MiB | 33.8 ila 35.7 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 33.9 ila 34.0 MiB | 33.8 ila 35.7 MiB |

İki sürümün ilk başlatmaları örtüşür. Hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde
1.4 daha büyük, kurulduğu hâliyle 0.1.9'dan 19,504 bayt fazla. Çevrilmiş kütüphane fonksiyonları
dosyası 4,521 bayt daha büyük: içerdiği her kütüphane fonksiyonu için `track_caller` denetiminin
yanıtını tutar. Benchmark'ın 2,000 hazırlaması boyunca sunucu iki sürümde de büyümedi.

### 0.1.10'da 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması; sürüm başına bir çalıştırma, saat 21:00'de.

| Okuma anı | 0.1.9, sunucu | 0.1.10, sunucu | 0.1.9, analiz süreci | 0.1.10, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.7 MiB | 26.5 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 75.9 MiB | 124.9 MiB | 120.6 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.4 MiB | 82.0 MiB | 132.9 MiB | 130.3 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.7 MiB | 82.3 MiB | 135.0 MiB | 134.1 MiB |

- **Sunucu 0.1.9'daki kadar bellek kaplar, en fazla 0.4 MiB daha az;** analiz süreci de, birer
  çalıştırmayla, 0.2 ila 4.3 MiB aşağıda yer alır.

## 0.1.9

2026-12-03 tarihinde 12:32 ile 13:01 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ila 0.1.8 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. Bir
isteğin izlediği yolda değişenler: yorumlayıcı C kütüphanesinin dosyalar için daha fazla çağrısını
yanıtlar, bir isteğin dosyaları hangi tanımlayıcıların bir kilidi paylaştığını ve hangi
listelemelerin açık olduğunu bilir, bir kilit için yapılan bekleme de aralar vererek yeniden dener.
Hazırlama ve analiz süreçleri değişmedi. `703bb68` aday sürümünün öğle saatlerindeki ilk ölçümü
yorumlayıcıyı 0.1.8'den daha yavaş gösterdi; nedeni bulundu ve düzeltildi, o ölçümün hiçbir sayısı
0.1.9'un bir sayısı olarak aktarılmaz (bkz. "Bir hatanın yerleşimi yüzünden daha yavaş bir
talimat").

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,424,224 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.8, 1,366,816 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. Her çalıştırmadan önce `measure.py` son dakikanın yük ortalamasının 0.9'un altına inmesini bekledi ve beklemeyi yazdırdı: her biri eşiğe ulaşan 19 bekleme, en uzunu 55 s sonra. Diğer süreçleri sayan her çalıştırma sırasında bu süreçler 0.03 ila 0.17 işlemci kullandı; 0.1.8'in bir çalıştırmasında 0.17, diğer her çalıştırmada en fazla 0.05, bu yüzden hiçbir çalıştırma tekrarlanmadı. `install` aşaması onları saymaz. Makinenin başka bir projesi bu zaman aralığı için ağır işini ertelemeyi kabul etmişti |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface`,
`pages` ve `install` aşamalarıyla, kodu yalnızca program derlenirken çalışan bir denetim dışında
yayımlanan kod olan `1e71aea` commit'i üzerinde ölçüldü; yalnızca yan yana karşılaştırmalar bunun
dışındadır, onlar da nasıl ölçüldüklerini kendileri söyler. Her tablo, üç çalıştırmanın en düşük ve
en yüksek değerini verir; bir sütun aksini söylemedikçe milisaniye cinsinden. Bunun istisnaları,
çalıştırma başına tek değerle tek seferlik kurulumun tablosu, satır başına 15 başlatmayla `pause`
aşamasının tablosu, sürüm başına tek çalıştırmayla 24 sayfalık tablo ve yan yana
karşılaştırmalardır. Hazırlanmış kütüphaneler, benchmark'ın her çalıştırmasından önce sayfa
önbelleğinden atıldı. `written`, `long` ve `endurance` aşamaları 0.1.9 için çalıştırılmadı:
hazırlama ve analiz süreçleri değişmedi ve onlar için 0.1.8'in `endurance` sayıları geçerlidir.
`written` ve `long` 0.1.8 için de çalıştırılmamıştı.

### 0.1.9'da Linux'ta sıfırdan bir kurulum

`install` aşaması, üç çalıştırma, 0.1.7 altında anlatıldığı gibi, `1e71aea` üzerindeki çalışma
kopyasından. Her yanıtın durum kodu, sürümü, nasıl hazırlandığı ve gövdesi denetlendi ve her yanıt
ham bir dosyanın bir satırıdır.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.7 s | 0.7 s | 0.6 s |
| Toolchain, indirildi ve kuruldu | 22.3 s | 20.8 s | 19.7 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 7.2 s | 7.3 s | 7.4 s |
| Kurulu komutun boyutu | 1,428,488 bayt | 1,428,448 bayt | 1,428,496 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.42 s | 14.54 s | 14.47 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.41 s | 14.54 s | 14.46 s |
| Sonrasında önbellek klasörünün boyutu | 105,752,958 bayt | 105,752,708 bayt | 105,752,446 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 105.98 ms | 114.45 ms | 112.17 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 30.04 ila 30.37 | 31.90 ila 36.16 | 47.31 ila 48.42 | 48.94 ila 51.93 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.280 ila 0.292 | 0.350 ila 0.371 | 0.496 ila 0.506 | 0.527 ila 0.537 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.217 ila 6.377 | 9.406 ila 10.720 | 22.180 ila 22.419 | 23.364 ila 23.857 |
| Kaydetmenin kendisi | 200 | 0.156 ila 0.165 | 433.291 ila 570.521 | 0.079 ila 0.145 | 0.172 ila 0.193 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.414 ila 6.566 | 441.128 ila 579.393 | 22.297 ila 22.570 | 23.587 ila 24.018 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.2 ila 92.3 MiB | |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 158.2 ila 162.5 MiB | |

Sayılar ne söylüyor, iki gün önce ölçülen 0.1.8 bölümüne kıyasla:

- **Tek seferlik kurulum bu makinede 42 ila 45 saniye sürer,** 0.1.8 için 39 ila 43 saniyeye
  karşılık: rustup için 0.6 ila 0.7 s, süresi ağa bağlı olan 1.5 GB boyutundaki toolchain için 19.7
  ila 22.3 s, derleme için 7.2 ila 7.4 s ve ilk başlatmada standart kütüphane için 14.4 ila 14.5 s.
- **İlk başlatmadan sonraki ilk istek 106 ila 114 ms sürer,** 109 ila 123 ms'ye karşılık. Sunucunun
  daha sonraki bir başlatılmasından sonra küçük sayfa için 30.0 ila 30.4 ms, modüllü sayfa için 47.3
  ila 48.4 ms sürer; 29.3 ila 30.1 ms ve 47.1 ila 47.5 ms'ye karşılık.
- **Değişmemiş bir istek küçük sayfa için 0.28 ila 0.29 ms sürer,** 0.1.8'deki gibi; modüllü sayfa
  için 0.50 ila 0.51 ms, 0.39 ila 0.51 ms'ye karşılık; istemci Python ile yazılmıştır.
- **Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren sayıldığında küçük sayfa
  için 6.2 ila 6.4 ms,** modüllü sayfa için 22.2 ila 22.4 ms sürer; 5.9 ila 6.3 ms ve 22.2 ila 22.6
  ms'ye karşılık. Kaydetmenin kendisi medyanda 0.08 ila 0.17 ms sürdü; küçük sayfa için p95 değeri,
  bu makinenin sabit diskinde, 433 ila 571 ms idi.

### 0.1.9'da istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.8 medyan | 0.1.8 p95 | 0.1.9 medyan | 0.1.9 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.733 ila 6.820 | 7.171 ila 9.823 | 6.720 ila 7.008 | 7.478 ila 10.813 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.731 ila 35.226 | 45.202 ila 51.365 | 34.977 ila 35.375 | 37.480 ila 52.312 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.144 ila 0.199 | 0.177 ila 0.224 | 0.168 ila 0.193 | 0.217 ila 0.232 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.492 ila 6.614 | 7.810 ila 14.587 | 6.403 ila 6.520 | 7.413 ila 8.813 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.126 ila 8.218 | 9.123 ila 10.585 | 8.110 ila 8.163 | 10.133 ila 11.314 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.288 ila 10.417 | 11.717 ila 25.147 | 10.116 ila 10.334 | 15.307 ila 15.434 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.450 ila 36.778 | 43.663 ila 46.761 | 36.222 ila 36.738 | 42.871 ila 43.634 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.140 ila 25.334 | 27.044 ila 28.458 | 25.154 ila 25.351 | 26.744 ila 27.524 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.276 ila 33.848 | 34.539 ila 36.025 | 33.329 ila 33.600 | 34.284 ila 35.168 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.605 ila 0.661 | 0.608 ila 0.668 | 0.563 ila 0.625 | 0.577 ila 0.634 |
| Adım sınırının durdurduğu istek | 10 | 517.379 ila 520.444 | 527.925 ila 548.396 | 513.697 ila 521.112 | 523.942 ila 537.269 |

- **Bu tablodaki her istek 0.1.8'deki kadar sürer.** Medyanların aralıkları her satırda örtüşür;
  örneğin 7 satırlık programın düzenlenmesinden sonra 6.49 ila 6.61 ms'ye karşılık 6.40 ila 6.52 ms,
  `fib(27)` için 33.28 ila 33.85 ms'ye karşılık 33.33 ila 33.60 ms ve adım sınırında 517.4 ila 520.4
  ms'ye karşılık 513.7 ila 521.1 ms. Benchmark 0.1.9 için saniyede 190.1 ila 191.8 milyon, 0.1.8
  için 188.6 ila 192.0 milyon adım bildirdi.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.8 medyan | 0.1.8 p95 | 0.1.9 medyan | 0.1.9 p95 | 0.1.9 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 78.003 ila 78.123 | 78.977 ila 88.991 | 77.318 ila 78.038 | 78.912 ila 79.062 | 100.631 ila 133.786 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.472 ila 0.509 | 0.667 ila 0.907 | 0.476 ila 0.501 | 0.863 ila 0.902 | 1.122 ila 1.317 |
| Depodan okunan liste | 300 | 0.388 ila 0.408 | 0.406 ila 0.450 | 0.391 ila 0.408 | 0.417 ila 0.482 | 0.720 ila 0.767 |

- **Saklama 0.1.8'deki kadar sürer,** aynı zaman aralığında. Bir kaydın saklanması 2026-12-03
  tarihinde iki sürümde de 77 ila 78 ms sürdü; 0.1.8 bölümünde iki gün önce 56 ila 67 ms idi: bu
  süre, bu makinenin sabit diskindeki `sync_all` çağrısının süresidir.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.8 medyan | 0.1.8 en düşük ve en yüksek | 0.1.9 medyan | 0.1.9 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 40.9 | 33.9 ila 1109.5 | 35.9 | 33.8 ila 52.1 |
| 0.2 saniye | 26.6 | 25.3 ila 38.1 | 26.6 | 24.9 ila 42.3 |
| 0.5 saniye | 27.4 | 26.0 ila 42.8 | 27.2 | 25.8 ila 41.3 |
| 1.0 saniye | 27.0 | 26.4 ila 36.6 | 27.2 | 26.2 ila 27.8 |

### 0.1.9'da sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.8 | İstek başına adım, 0.1.9 | 0.1.8 medyan | 0.1.9 medyan | 0.1.9 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.164 ila 0.198 | 0.161 ila 0.166 | 0.189 ila 0.227 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.217 ila 0.231 | 0.222 ila 0.228 | 0.330 ila 0.336 | 0.31 ila 0.36 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.312 ila 0.343 | 0.317 ila 0.358 | 0.365 ila 0.539 | 0.49 ila 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.376 ila 0.384 | 0.380 ila 0.386 | 0.460 ila 0.624 | 1.27 ila 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 ila 0.377 | 0.375 ila 0.421 | 0.455 ila 0.631 | 1.58 ila 1.68 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 ila 0.462 | 0.462 ila 0.472 | 0.511 ila 0.663 | 1.78 ila 1.90 |
| `system.rs` | 101 | 39,664 ila 39,925 | 39,755 ila 39,937 | 0.484 ila 0.525 | 0.485 ila 0.531 | 0.553 ila 0.575 | 1.23 ila 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.817 ila 0.840 | 0.824 ila 0.864 | 0.966 ila 1.012 | 4.41 ila 4.59 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.036 ila 1.051 | 1.062 ila 1.105 | 1.178 ila 1.234 | 5.37 ila 5.66 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.235 ila 3.362 | 3.316 ila 3.433 | 3.992 ila 4.609 | 25.63 ila 26.47 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.719 ila 9.211 | 8.723 ila 9.092 | 10.052 ila 10.360 | 74.86 ila 86.94 |

- **On bir programın onu 0.1.8'deki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her biri
  öncekiyle aynı sayıda adım yürütür; yalnızca `system.rs` bunun dışındadır, çünkü onun `HashMap`
  yapısı iki sürümde de rastgele baytlardan başlar.
- **`collections.rs` her çalıştırmada daha yüksekti,** aynı adımlarla, 1.036 ila 1.051 ms'ye
  karşılık 1.062 ila 1.105 ms. Yan yana ölçüldüğünde iki sürüm aynı sürede çalıştı:
  `research/2026-12-03-fault/page.py` sayfayı 0.1.8 ve 0.1.9 ile üç portta sundu, 0.1.8'i iki kez,
  ve her birine turda 300 kez dönüşümlü olarak sordu; yedi tur, yaklaşık 1 yük ortalamasında.
  Turların medyanları 0.1.8'in iki sunucusu için 1.17 ila 1.35 ms ve 1.25 ila 1.32 ms, 0.1.9 için de
  1.16 ila 1.32 ms idi (oradaki `collections-1.txt`).

### Bir hatanın yerleşimi yüzünden daha yavaş bir talimat

`703bb68` aday sürümünün öğle saatlerindeki ilk ölçümü, her çalıştırmada, `fib(27)` için 0.1.8'in
33.3 ila 34.3 ms'sine karşılık 35.0 ila 35.5 ms, adım sınırı için de 508 ila 525 ms'ye karşılık 539
ila 545 ms buldu. Ardından `research/2026-12-03-fault/fib.py`, `fib(27)` sayfasını altı programla
altı portta yan yana sundu ve her birine, 20 isteklik ısınmadan sonra, turda 40 kez dönüşümlü olarak
sordu; yedi tur, 0.4 ila 1.1 yük ortalamasında (oradaki `fib-1.txt`). Turların medyanları, ms
cinsinden:

| Program | En düşük | En yüksek |
| --- | ---: | ---: |
| 0.1.8, crates.io'dan kurulduğu hâliyle | 31.476 | 32.044 |
| 0.1.8, kendi kaynağından `cargo install --path` ile derlenmiş | 31.435 | 32.303 |
| `703bb68`, aynı şekilde derlenmiş | 35.179 | 35.410 |
| `703bb68`, sistem çağrılarını yanıtlayan fonksiyonda `#[inline(never)]` ile | 35.102 | 35.485 |
| `703bb68`, `Fault::Waited(String)` ile (`Fault::Waited(String, u64)` yerine) | 31.438 | 31.840 |
| `1e71aea`, çalışma kopyasının release derlemesi | 31.528 | 32.172 |

`Fault`, yorumlayıcının her talimatının döndürebileceği hatadır ve her talimat bir hata alıp
almadığını denetler. `Waited(String, u64)` varyantıyla tip 32 baytlık boyutunu korudu, ama derleyici
hatanın türünü kendine ait 4 baytlık bir etiket yerine 8 baytlık bir alanın bir nişinde tuttu:
`research/2026-12-03-fault/layout.rs`, `i32` değerinin `Exit` varyantında iki alanla 8 numaralı
baytta, tek alanla 4 numaralı baytta durduğunu gösterir (oradaki `layout.txt`). Tek alanla talimat
0.1.8'deki kadar hızlıdır. `Fault::LAID_OUT` artık program derlenirken bu yerleşimi sabit tutar.

### 0.1.9'da aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister. Bu aşama
yalnızca yeni programı ölçer. 0.1.8'in sayıları onun bölümündekilerdir; iki gün önce ölçüldüler.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.281 ila 0.389 | 0.387 ila 0.418 | 0.856 ila 0.896 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.307 ila 0.325 | 0.334 ila 0.438 | 0.514 ila 0.539 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.339 ila 0.405 | 0.376 ila 0.454 | 0.550 ila 0.602 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.087 ila 0.110 | 0.095 ila 0.187 | 0.146 ila 0.274 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.555 ila 0.626 | 0.584 ila 0.656 | 0.992 ila 1.707 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.586 ila 0.670 | 0.613 ila 0.718 | 1.107 ila 1.391 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.611 ila 0.645 | 0.643 ila 0.731 | 1.111 ila 2.648 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.285 ila 0.296 | 0.296 ila 0.485 | 0.383 ila 0.571 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 6.779 ila 6.904 | 7.240 ila 8.821 | 14.269 ila 73.160 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.242 ila 7.386 | 7.830 ila 8.030 | 10.976 ila 56.541 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.187 ila 7.499 | 7.582 ila 8.356 | 9.359 ila 28.877 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.725 ila 6.761 | 7.705 ila 9.628 | 13.150 ila 38.608 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 36.832 ila 37.496 | 43.643 ila 45.363 | 51.184 ila 54.019 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 36.674 ila 37.315 | 44.156 ila 44.984 | 51.456 ila 56.933 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.289 ila 37.640 | 45.228 ila 49.579 | 51.434 ila 52.103 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.668 ila 36.741 | 42.043 ila 43.184 | 45.564 ila 55.410 |

- **Her yol 0.1.8 bölümündeki kadar ya da daha kısa sürer.** Medyanlar 16 satırın 14'ünde örtüşür;
  örneğin küçük sayfa için standart girdi üzerinden MCP ile 0.102 ila 0.107 ms'ye karşılık 0.087 ila
  0.110 ms, bir tarayıcının büyük sayfayı bir değişiklikten sonra istediği biçimde de 36.90 ila
  37.36 ms'ye karşılık 36.83 ila 37.50 ms. İki satır daha aşağıdadır: değişmemiş küçük sayfa için
  HTTP API'si, 0.379 ila 0.380 ms'ye karşılık 0.307 ila 0.325 ms, ve bir değişiklikten sonra küçük
  sayfa için tarayıcı, 6.98 ila 7.02 ms'ye karşılık 6.78 ila 6.90 ms.

### 0.1.9'da ilk başlatma ve boyut

| Ölçüm | 0.1.8 | 0.1.9 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.10 ila 14.60 s | 13.98 ila 14.73 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 1,366,728 bayt, kurulduğu hâliyle 1,366,816 bayt | 1,424,224 bayt |
| temiz bir target dizininden `cargo build --release` | 6.62 ila 13.08 s, 0.1.8 bölümünde | 7.34 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 787,551 bayt | 787,551 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 33.8 ila 33.9 MiB | 33.9 ila 35.7 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 33.8 ila 33.9 MiB | 33.9 ila 35.7 MiB |

İki sürümün ilk başlatmaları örtüşür; çiftler hâlinde 0.06 s daha uzun, 0.30 s daha kısa ve 0.13 s
daha uzun. Hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde 4.2 daha büyük, 0.1.8'in
kendi çalışma kopyasındaki derlemesinden 57,496 bayt fazla. Son kod, program derlenirken çalışan
bir denetim olan `Fault::LAID_OUT` ekler ve 1,424,248 bayt olarak derlenir, 24 bayt fazla.
Benchmark'ın 2,000 hazırlaması boyunca sunucu iki sürümde de büyümedi.

### 0.1.9'da 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması; sürüm başına bir çalıştırma, saat 12:55'te.

| Okuma anı | 0.1.8, sunucu | 0.1.9, sunucu | 0.1.8, analiz süreci | 0.1.9, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.9 MiB | 26.1 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 112.8 MiB | 123.9 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.4 MiB | 82.4 MiB | 127.5 MiB | 132.6 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.7 MiB | 82.7 MiB | 128.9 MiB | 133.2 MiB |

- **Sunucu tam olarak 0.1.8'deki kadar bellek kaplar.** Değişmeyen analiz süreci, birer
  çalıştırmayla, 0.8 MiB aşağıda ve 11.1 MiB'a kadar yukarıda yer alır; 0.1.8 bölümünde aynı program
  son üç satırda 116.9, 134.4 ve 135.2 MiB kaplamıştı.

## 0.1.8

2026-12-01 tarihinde 23:01 ile 23:58 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ila 0.1.7 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. Bir
isteğin izlediği yolda değişenler: sunucu bir adresi bulduğu dosyanın kanonik yoluyla karşılaştırır ve
macOS dışında, her parçanın büyük ve küçük harfleri birbiriyle değiştirilmiş adını sorar; bir bağlantı
üzerinden ya da başka bir yazılışla gelen bir istek, yolundaki klasörleri okur. Ayrıca bir isteğin
dosyaları, bir isteğin bir kilidi beklediğini söyleyebilmek için adresi ve sunucunun log'unu bilir.
Yorumlayıcı, hazırlama ve analiz süreçleri değişmedi.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,366,728 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.7, 1,359,928 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. Her çalıştırmadan önce `measure.py` son dakikanın yük ortalamasının 0.9'un altına inmesini bekledi ve beklemeyi yazdırdı: her biri eşiğe ulaşan 22 bekleme, en uzunu 105 s sonra. Diğer süreçleri sayan her çalıştırma sırasında bu süreçler 0.03 ila 0.06 işlemci kullandı, bu yüzden hiçbir çalıştırma tekrarlanmadı. `install` aşaması onları saymaz; bu aşamanın çalıştırmaları 0.87 ila 0.89 yük ortalamasında başladı. Makinenin başka bir projesi bu zaman aralığı için kendi işini erteledi |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface`,
`endurance`, `pages` ve `install` aşamalarıyla, kodu yayımlanan kod olan `39cb19e` commit'i üzerinde
ölçüldü; yalnızca "Bir adresin yazılışı, yan yana" başlığı altındaki karşılaştırma bunun dışındadır,
o da nasıl ölçüldüğünü kendisi söyler. Her tablo, üç çalıştırmanın en düşük ve en yüksek değerini
verir; bir sütun aksini söylemedikçe milisaniye cinsinden. Bunun istisnaları, çalıştırma başına tek
değerle tek seferlik kurulumun tablosu, satır başına 15 başlatmayla `pause` aşamasının tablosu, sürüm
başına tek çalıştırmayla 24 sayfalık tablo ve yan yana karşılaştırmalardır. Hazırlanmış kütüphaneler,
benchmark'ın ve `endurance` ölçümünün her çalıştırmasından önce sayfa önbelleğinden atıldı. `written`
ve `long` aşamaları 0.1.8 için çalıştırılmadı.

### 0.1.8'de Linux'ta sıfırdan bir kurulum

`install` aşaması, üç çalıştırma, 0.1.7 altında anlatıldığı gibi, `39cb19e` üzerindeki çalışma
kopyasından. Her yanıtın durum kodu, sürümü, nasıl hazırlandığı ve gövdesi denetlendi ve her yanıt
ham bir dosyanın bir satırıdır.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.6 s | 0.6 s | 0.6 s |
| Toolchain, indirildi ve kuruldu | 21.5 s | 17.7 s | 20.2 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 6.8 s | 6.6 s | 6.8 s |
| Kurulu komutun boyutu | 1,371,008 bayt | 1,370,992 bayt | 1,371,064 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.36 s | 14.46 s | 14.29 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.35 s | 14.45 s | 14.29 s |
| Sonrasında önbellek klasörünün boyutu | 105,749,054 bayt | 105,748,803 bayt | 105,749,222 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 122.66 ms | 109.12 ms | 111.34 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 29.30 ila 30.12 | 31.44 ila 41.79 | 47.05 ila 47.54 | 50.78 ila 54.33 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.282 ila 0.291 | 0.350 ila 0.383 | 0.387 ila 0.505 | 0.466 ila 0.541 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 5.903 ila 6.338 | 7.136 ila 10.132 | 22.206 ila 22.633 | 23.379 ila 30.779 |
| Kaydetmenin kendisi | 200 | 0.075 ila 0.176 | 0.138 ila 488.434 | 0.081 ila 0.165 | 0.183 ila 201.361 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.012 ila 6.560 | 7.554 ila 499.004 | 22.312 ila 22.839 | 23.594 ila 224.896 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.1 ila 92.2 MiB | |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 156.4 ila 161.7 MiB | |

Sayılar ne söylüyor:

- **Tek seferlik kurulum bu makinede 39 ila 43 saniye sürer,** 0.1.7 için 41 ila 44 saniyeye
  karşılık: rustup için 0.6 s, süresi ağa bağlı olan 1.5 GB boyutundaki toolchain için 18 ila 22 s,
  derleme için 6.6 ila 6.8 s ve ilk başlatmada standart kütüphane için 14.3 ila 14.5 s.
- **İlk başlatmadan sonraki ilk istek 109 ila 123 ms sürer,** 0.1.7 için 106 ila 111 ms'ye karşılık.
  Sunucunun daha sonraki bir başlatılmasından sonra küçük sayfa için 29.3 ila 30.1 ms, modüllü sayfa
  için 47.1 ila 47.5 ms sürer; 29.3 ila 29.7 ms ve 46.9 ila 47.2 ms'ye karşılık.
- **Değişmemiş bir istek küçük sayfa için 0.28 ila 0.29 ms,** modüllü sayfa için 0.39 ila 0.51 ms
  sürer; istemci Python ile yazılmıştır, 0.1.7'deki gibi.
- **Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren sayıldığında küçük sayfa
  için 5.9 ila 6.3 ms,** modüllü sayfa için 22.2 ila 22.6 ms sürer; p95 en fazla 10.1 ms ve 30.8
  ms'dir, 0.1.7'deki gibi. Kaydetmenin kendisi medyanda 0.08 ila 0.18 ms sürdü. Bu makinenin sabit
  diskinde 1,200 kaydetmenin 131'i 10 ms'den uzun sürdü, en uzunu 1,131 ms, 0.1.7'deki gibi.

### 0.1.8'de istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.7 medyan | 0.1.7 p95 | 0.1.8 medyan | 0.1.8 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.706 ila 6.938 | 7.486 ila 10.865 | 6.733 ila 6.852 | 8.451 ila 11.044 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.917 ila 35.418 | 48.471 ila 51.261 | 34.633 ila 35.809 | 50.753 ila 55.708 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.144 ila 0.209 | 0.189 ila 0.247 | 0.149 ila 0.199 | 0.191 ila 0.241 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.353 ila 6.434 | 7.455 ila 8.378 | 6.381 ila 6.568 | 7.809 ila 8.655 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.028 ila 8.234 | 8.968 ila 11.307 | 8.004 ila 8.263 | 8.951 ila 10.003 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.066 ila 10.480 | 11.876 ila 14.833 | 10.124 ila 10.283 | 11.685 ila 16.026 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.286 ila 36.561 | 42.338 ila 44.365 | 36.212 ila 36.876 | 44.562 ila 45.465 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 24.836 ila 25.427 | 26.618 ila 32.474 | 25.135 ila 25.191 | 26.426 ila 34.182 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.840 ila 34.278 | 35.483 ila 37.331 | 33.279 ila 34.172 | 34.670 ila 42.667 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.555 ila 0.606 | 0.567 ila 0.614 | 0.576 ila 0.634 | 0.590 ila 0.662 |
| Adım sınırının durdurduğu istek | 10 | 511.731 ila 525.237 | 524.219 ila 537.549 | 511.148 ila 514.921 | 526.856 ila 536.564 |

Sayılar ne söylüyor:

- **Bu tablodaki her istek 0.1.7'deki kadar sürer.** Medyanların aralıkları her satırda örtüşür;
  örneğin 7 satırlık programın düzenlenmesinden sonra 6.35 ila 6.43 ms'ye karşılık 6.38 ila 6.57 ms,
  196 satır için 36.29 ila 36.56 ms'ye karşılık 36.21 ila 36.88 ms ve yeniden kullanılan bir sürümde
  0.144 ila 0.209 ms'ye karşılık 0.149 ila 0.199 ms. Benchmark 0.1.8 için saniyede 187.1 ila 190.8
  milyon, 0.1.7 için 186.4 ila 191.9 milyon adım bildirdi.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.7 medyan | 0.1.7 p95 | 0.1.8 medyan | 0.1.8 p95 | 0.1.8 en yüksek |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 56.482 ila 66.943 | 67.926 ila 68.369 | 56.027 ila 66.803 | 68.303 ila 78.378 | 100.439 ila 235.154 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.489 ila 0.512 | 0.596 ila 0.858 | 0.500 ila 0.539 | 0.848 ila 0.941 | 1.199 ila 1.228 |
| Depodan okunan liste | 300 | 0.384 ila 0.404 | 0.442 ila 0.473 | 0.407 ila 0.436 | 0.452 ila 0.623 | 0.490 ila 0.766 |

- **Depoya ait bir satır her çalıştırmada daha yüksekti:** depodan okunan liste, 0.384 ila 0.404
  ms'ye karşılık 0.407 ila 0.436 ms. Yan yana ölçüldüğünde aynı sayfa iki sürümde de aynı sürede
  yanıt verdi (bkz. "Bir adresin yazılışı, yan yana"). Bir kaydın saklanması ve zaten saklanmış bir
  kayıt örtüşür.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.7 medyan | 0.1.7 en düşük ve en yüksek | 0.1.8 medyan | 0.1.8 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 36.4 | 33.4 ila 1037.6 | 34.3 | 33.3 ila 50.8 |
| 0.2 saniye | 27.1 | 26.0 ila 36.7 | 27.0 | 25.2 ila 42.8 |
| 0.5 saniye | 27.1 | 25.3 ila 28.4 | 27.3 | 26.0 ila 42.2 |
| 1.0 saniye | 26.9 | 25.3 ila 42.2 | 26.6 | 25.4 ila 43.9 |

### 0.1.8'de sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.7 | İstek başına adım, 0.1.8 | 0.1.7 medyan | 0.1.8 medyan | 0.1.8 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.141 ila 0.163 | 0.142 ila 0.180 | 0.164 ila 0.215 | 0.03 ila 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.225 ila 0.231 | 0.221 ila 0.229 | 0.248 ila 0.335 | 0.34 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.322 ila 0.332 | 0.310 ila 0.357 | 0.359 ila 0.554 | 0.49 ila 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 ila 0.387 | 0.366 ila 0.387 | 0.446 ila 0.628 | 1.29 ila 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 ila 0.381 | 0.371 ila 0.373 | 0.421 ila 0.617 | 1.67 ila 1.73 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.466 ila 0.469 | 0.463 ila 0.469 | 0.505 ila 0.532 | 1.82 ila 1.95 |
| `system.rs` | 101 | 39,743 ila 39,915 | 39,775 ila 39,848 | 0.499 ila 0.505 | 0.490 ila 0.530 | 0.531 ila 0.565 | 1.27 ila 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.849 ila 0.857 | 0.823 ila 0.864 | 0.904 ila 0.996 | 4.36 ila 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.069 ila 1.114 | 1.047 ila 1.086 | 1.075 ila 1.235 | 5.32 ila 5.64 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.405 ila 3.455 | 3.309 ila 3.335 | 3.695 ila 4.621 | 24.90 ila 26.75 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.996 ila 9.123 | 8.711 ila 8.862 | 9.784 ila 9.989 | 79.37 ila 82.53 |

- **On bir programın dokuzu 0.1.7'deki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her biri
  öncekiyle aynı sayıda adım yürütür; yalnızca `system.rs` bunun dışındadır, çünkü onun `HashMap`
  yapısı iki sürümde de rastgele baytlardan başlar.
- **İki program her çalıştırmada daha hızlı,** aralıkların sınırları karşılaştırıldığında: `math.rs`
  yüzde 2.1 ila 4.2, `integers.rs` yüzde 1.5 ila 4.5, aynı adımlarla. 0.1.8, onların yürüttüğü
  talimatların hiçbirini değiştirmedi; açık işler, tek bir yorumlayıcının iki derlemesinin birkaç
  yüzde farklılaştığını kaydediyor.

### Bir adresin yazılışı, yan yana

Yazılış denetiminin maliyeti kendine ait bir programla, `research/2026-12-01-spelling/cost.py` ile
ölçüldü: 0.1.7 ve 0.1.8 aynı klasörü iki portta yan yana sundu ve Python ile yazılmış bir istemci,
tablonun her adresini program başına 2,000 kez, dönüşümlü olarak, her seferinde yeni bir bağlantıda,
50 isteklik ısınmadan sonra istedi. Klasörde bir sayfa, bir dosya, dosyaya giden bir bağlantı, üç
klasör derinlikte bir sayfa, 1,000 dosyalık bir klasördeki bir sayfa, o klasöre giden bir bağlantı ve
saklama örneğinin listesi bulunur. İki çalıştırma, saat 23:58'de, ölçümün hemen ardından; öncesinde
yük ortalaması 1.63 ve 1.23 idi. Saat 18:25'teki ilk çalıştırmada saklama örneğinin listesi yoktu ve
o çalıştırma sayılmaz. Üçünün de istek başına bir satır olan ham çıktısı, ölçümün sonuçlarıyla
birlikte saklanır.

| Adres | Neye ulaştığı | 0.1.7 medyan, iki çalıştırma | 0.1.8 medyan, iki çalıştırma | 0.1.7 p95 | 0.1.8 p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| `/` | bir sayfa, `index.rs` | 0.230 ve 0.251 | 0.226 ve 0.253 | 0.282 ve 0.290 | 0.279 ve 0.286 |
| `/style.css` | bir dosya | 0.205 ve 0.230 | 0.205 ve 0.232 | 0.251 | 0.250 ve 0.254 |
| `/linked.css` | o dosyaya giden bir bağlantı | 0.208 ve 0.231 | 0.221 ve 0.246 | 0.246 ve 0.253 | 0.267 ve 0.273 |
| `/deep/er/still/page` | üç klasör derinlikte bir sayfa | 0.262 ve 0.283 | 0.268 ve 0.293 | 0.303 ve 0.306 | 0.315 |
| `/big/page` | 1,000 dosyalık bir klasördeki bir sayfa | 0.249 ve 0.266 | 0.250 ve 0.272 | 0.289 ve 0.292 | 0.293 ve 0.297 |
| `/via/page` | o klasöre giden bir bağlantı üzerinden aynı sayfa | 0.256 ve 0.273 | 0.583 ve 0.595 | 0.298 | 0.625 ve 0.637 |
| `/vorgaenge` | saklama örneğinin listesi | 0.375 ve 0.388 | 0.370 ve 0.389 | 0.418 ve 0.423 | 0.420 ve 0.428 |

- **Bir sayfa ya da bir dosya en fazla 0.010 ms daha fazla tutar,** bazı çalıştırmalarda daha az:
  medyanlar 0.1.7'ninkilerin 0.005 ms altı ile 0.010 ms üstü arasındadır; en fazlası, klasörlerinin
  her biri için adın öteki yazılışı sorulan, üç klasör derinlikteki sayfadadır.
- **Bir bağlantı üzerinden bir dosya 0.013 ila 0.014 ms daha uzun sürer,** çünkü kanonik yol adresten
  farklıdır ve sunucu bağlantının klasörünü okur.
- **1,000 dosyalık bir klasöre giden bir bağlantı üzerinden bir sayfa 0.32 ila 0.33 ms daha uzun
  sürer,** çünkü o klasör yolda okunur. Aynı klasördeki bir sayfa, bağlantı olmadan adreslendiğinde
  eskisi kadar tutar.
- **Saklama örneğinin listesi 0.1.7'deki kadar sürer,** 0.375 ve 0.388 ms'ye karşılık 0.370 ve 0.389
  ms. Benchmark'taki fark sürümden değil, çalıştırmalardan gelir.

### 0.1.8'de aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister. Bu aşama
yalnızca yeni programı ölçer. 0.1.7'nin sayıları onun bölümündekilerdir; aynı gün saat 15:41'de
ölçüldüler.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.280 ila 0.348 | 0.351 ila 0.379 | 0.758 ila 0.850 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.379 ila 0.380 | 0.395 ila 0.396 | 0.588 ila 0.688 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.402 ila 0.403 | 0.418 ila 0.420 | 0.569 ila 0.577 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.102 ila 0.107 | 0.108 ila 0.174 | 0.138 ila 0.260 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.551 ila 0.555 | 0.584 ila 0.598 | 1.144 ila 1.231 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.585 ila 0.587 | 0.610 ila 0.617 | 1.151 ila 1.287 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.614 ila 0.618 | 0.640 ila 0.656 | 1.154 ila 1.350 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.288 ila 0.298 | 0.306 ila 0.541 | 0.339 ila 0.662 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 6.980 ila 7.017 | 7.611 ila 7.941 | 10.614 ila 49.060 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.362 ila 7.401 | 7.832 ila 8.299 | 11.370 ila 33.875 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.399 ila 7.432 | 7.849 ila 8.111 | 11.156 ila 37.705 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.606 ila 6.760 | 8.352 ila 8.938 | 10.282 ila 30.944 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 36.896 ila 37.355 | 42.847 ila 44.418 | 52.761 ila 59.341 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.197 ila 37.488 | 45.631 ila 47.079 | 51.200 ila 52.049 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.316 ila 37.412 | 48.004 ila 50.639 | 54.648 ila 56.465 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.554 ila 36.796 | 42.362 ila 43.520 | 53.773 ila 54.971 |

- **Tarayıcı, HTTP API'si ve HTTP üzerinden MCP yoluyla her çağrı 0.1.7'deki kadar sürer.** Medyanlar
  örtüşür ya da en fazla 0.006 ms ayrı durur; örneğin bir tarayıcının küçük sayfayı istediği biçimde
  0.278 ila 0.346 ms'ye karşılık 0.280 ila 0.348 ms, büyük sayfanın bir değişiklikten sonraki ilk
  isteği için de 37.03 ila 37.21 ms'ye karşılık 36.90 ila 37.36 ms.
- **Standart girdi üzerinden MCP, değişmemiş bir sayfa için her çalıştırmada daha yüksekti:** küçük
  sayfa için 0.085 ila 0.089 ms'ye karşılık 0.102 ila 0.107 ms, büyük sayfa için 0.265 ila 0.286
  ms'ye karşılık 0.288 ila 0.298 ms. Bir değişiklikten sonraki ilk istek örtüşür. Yan yana
  ölçüldüğünde 0.1.7 ve 0.1.8 aynı sürede çalıştı: `research/2026-12-01-spelling/stdio.py` ikisini de
  aynı iki sayfa üzerinde `rusterpret mcp` ile başlattı ve `run` aracını program ve sayfa başına 2,000
  kez, dönüşümlü olarak 200'lük on turda, iki kez çağırdı; saat 00:40'ta, makinenin başka bir projesi
  kendi kodunu derlerken, 2.6 ila 2.9 yük ortalamasında.

| Çalıştırma | Sayfa | 0.1.7 medyan | 0.1.8 medyan | 0.1.7 p95 | 0.1.8 p95 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | `/small` | 0.092 | 0.091 | 0.166 | 0.169 |
| 1 | `/large` | 0.293 | 0.286 | 0.493 | 0.482 |
| 2 | `/small` | 0.100 | 0.102 | 0.107 | 0.109 |
| 2 | `/large` | 0.295 | 0.296 | 0.303 | 0.304 |

İki programın medyanları, iki yönde de en fazla 0.007 ms ayrı durur. Aşamadaki fark sürümden değil,
iki ölçüm arasındaki saatlerden gelir.

### 0.1.8'de ilk başlatma ve boyut

| Ölçüm | 0.1.7 | 0.1.8 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.37 ila 14.60 s | 14.60 ila 14.80 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 1,359,824 bayt, kurulduğu hâliyle 1,359,928 bayt | 1,366,728 bayt |
| temiz bir target dizininden `cargo build --release` | 6.58 s | `starts` aşamasında 13.08 s, sonrasında iki kez 6.87 ve 6.62 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 787,551 bayt | 787,551 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 33.8 ila 35.7 MiB | 33.8 ila 35.6 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 33.8 ila 35.7 MiB | 33.8 ila 35.6 MiB |

İlk başlatma her çiftte 0.0 ila 0.4 s daha uzun sürer ve hazırlanmış kütüphane aynıdır.
Çalıştırılabilir dosya yüzde 0.5 daha büyük, 0.1.7'nin kendi çalışma kopyasındaki derlemesinden 6,904
bayt fazla. `starts` aşamasındaki derleme 13.08 s sürdü; saat 23:58'de boş bir target dizininden iki
kez daha derlendiğinde, 0.1.7'deki gibi, 6.87 ve 6.62 s sürdü. İlkinin neden daha uzun sürdüğü
incelenmedi. Benchmark'ın 2,000 hazırlaması boyunca sunucu iki sürümde de büyümedi. 0.1.7'nin
derleme süresi, kendi bölümü için ölçülendir.

### 0.1.8'de dört istemciyle ve meşgul bir makinede hazırlamalar

0.1.0 bölümündeki gibi, yok sayılan `endurance` testi, üç çalıştırma; her çalıştırmadan önce
kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında işlemci başına bir sürecin, yani 32
sürecin sonsuz bir döngü çalıştırdığı anlamına gelir. 0.1.7'nin sayıları onun bölümündekilerdir; aynı
gün 15:44 ile 16:11 arasında ölçüldüler.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 77.668 ila 81.435 | 89.670 ila 97.306 | 104.053 ila 105.512 | 862.546 ila 1042.920 |
| Hazırlama, bir istemci, sakin makine | 300 | 33.882 ila 34.646 | 36.384 ila 36.460 | 43.052 ila 45.210 | 50.354 ila 56.867 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 30.668 ila 31.205 | 36.174 ila 36.430 | 42.858 ila 45.111 | 53.272 ila 54.665 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 61.111 ila 74.844 | 103.816 ila 103.891 | 113.859 ila 116.029 | 123.369 ila 137.866 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 49.704 ila 55.574 | 102.715 ila 102.915 | 114.684 ila 115.151 | 130.272 ila 136.015 |

- **Hazırlamalar 0.1.7'deki kadar ya da yüzde 1.7'ye kadar daha uzun sürer:** sakin bir makinede bir
  istemciyle 36.2 ila 36.3 ms'ye karşılık 36.4 ila 36.5 ms, dört istemciyle 36.0 ila 36.3 ms'ye
  karşılık 36.2 ila 36.4 ms, meşgul bir makinede bir istemciyle de 102.1 ila 103.2 ms'ye karşılık
  103.8 ila 103.9 ms. Bunlar dönüşümlü olarak değil, sekiz saat arayla ölçüldü ve hazırlama
  değişmedi.
- **Yeni bir analiz süreci bu programın ilk hazırlaması için 90 ila 97 ms'ye ihtiyaç duyar,** 94 ila
  98 ms'ye karşılık.

### 0.1.8'de 25,005 hazırlama boyunca bellek

`endurance` ölçümünün aynı üç çalıştırması, her sürecin yerleşik boyutunu ve
`/proc/<pid>/smaps_rollup` içinden anonim belleğini okudu: bir istemciyle tek bir sayfanın 5,001
hazırlaması, sonra dört istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 ila 27.8 | 1 | 30.4 | 58.2 | 12.7 |
| 1 | 1 | 31.7 ila 31.8 | 1 | 98.6 ila 98.8 | 130.3 ila 130.5 | 37.4 ila 37.6 |
| 1,001 | 1 | 32.3 ila 32.4 | 1 | 119.9 ila 120.6 | 152.3 ila 152.9 | 59.0 ila 59.7 |
| 3,001 | 1 | 32.6 ila 32.7 | 1 | 115.8 ila 121.1 | 148.5 ila 153.7 | 55.2 ila 60.5 |
| 5,001 | 1 | 32.6 ila 32.7 | 1 | 119.7 ila 121.2 | 152.3 ila 153.8 | 59.1 ila 60.5 |
| 4 | 4 | 41.0 ila 42.9 | 4 | 98.3 ila 98.9 | 435.5 ila 437.9 | 137.5 ila 139.3 |
| 4,004 | 4 | 44.9 ila 45.4 | 4 | 116.8 ila 139.1 | 540.0 ila 579.3 | 240.5 ila 280.3 |
| 12,004 | 4 | 45.1 ila 45.4 | 4 | 119.9 ila 139.1 | 548.7 ila 580.7 | 249.2 ila 281.6 |
| 20,004 | 4 | 45.1 ila 46.0 | 4 | 120.0 ila 139.4 | 555.8 ila 572.9 | 256.1 ila 273.6 |

- **Bellek 0.1.7'dekiyle aynıdır.** Bütün süreçlerin birlikte kapladığı belleğin aralıkları ilk iki
  satır dışında her satırda örtüşür; o iki satır 0.1 ila 0.4 MiB daha düşüktür. 4,004 hazırlamadan
  itibaren dört analiz sürecinin her biri, 0.1.7'deki gibi çalıştırmadan çalıştırmaya değişerek 116.8
  ile 139.4 MiB arasındadır.

### 0.1.8'de 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması; sürüm başına bir çalıştırma, saat 23:51'de, `endurance`
ölçümünün hemen ardından.

| Okuma anı | 0.1.7, sunucu | 0.1.8, sunucu | 0.1.7, analiz süreci | 0.1.8, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.2 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 124.1 MiB | 116.9 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.4 MiB | 82.4 MiB | 131.1 MiB | 134.4 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.7 MiB | 82.7 MiB | 131.7 MiB | 135.2 MiB |

- **Sunucu tam olarak 0.1.7'deki kadar bellek kaplar.** Değişmeyen analiz süreci 7.2 MiB aşağıda ve
  3.5 MiB yukarıda yer alır; 0.1.7'nin bölümünde aynı program 124.8, 132.1 ve 133.1 MiB kaplamıştı.

### Bir Mac'te 0.1.7

"Rusterpret Debugger" ajanı tarafından 2026-12-01 tarihinde 17:07 ile 17:57 arasında `measure.py`
ile, kodu 0.1.7'nin kodu olan `9396fd0` aday sürümü üzerinde ölçüldü: önce çalışma kopyasından
`install` aşaması, sonra `v0.1.6` etiketinden derlenen `rusterpret` 0.1.6'ya karşı `benchmarks`,
`starts` ve `pause` aşamaları. Mac kullanılmaktaydı; bu yüzden bu sayılar Linux makinesiyle bir
karşılaştırma değildir ve benchmark'ın 0.1.6 ile karşılaştırması yoktur (aşağıya bakın).

| Ortam | Değer |
| --- | --- |
| Makine | Apple M5 Max'li MacBook, 18 mantıksal işlemci, 64 GiB bellek, şebeke elektriğinde |
| Sistem | macOS 27.0.1 (26A434), `aarch64-apple-darwin`, büyük harfi küçük harften ayırt etmeyen APFS |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5, rustup 1.29.3 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,238,528 baytlık çalıştırılabilir dosya, temiz bir target klasöründen 5.17 s'de derlendi |
| Yük | paylaşılan. 49 okumada (17:09 ile 17:57 arasında dakikada bir) son dakikanın yük ortalaması 2.83 ila 7.29 idi. Her çalıştırmadan önce `measure.py` 0.9'un altında bir yük için bekledi, önce 5 dakika, eşiğe ulaşmayan bir beklemeden sonra 1 dakika, ve yine de ölçtü. Benchmark'ın saklanan üç çalıştırması sırasında diğer süreçler ortalama 1.12, 1.32 ve 3.08 işlemci kullandı |
| Sayfa önbelleği | macOS özel haklar olmadan bir dosyayı ondan atamaz; bu yüzden hazırlanmış kütüphaneler onun içinde kaldı |

`install` aşaması, üç çalıştırma, 0.1.7 altında Linux için anlatıldığı gibi, aynı iki sayfayla.
13,299 yanıtın her biri denetlendi ve durum kodu 200 idi.

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 5.1 s | 4.4 s | 5.2 s |
| Toolchain, indirildi ve kuruldu | 114.9 s | 110.5 s | 96.6 s |
| Toolchain'in boyutu | 1,120,459,555 bayt | 1,120,459,555 bayt | 1,120,459,555 bayt |
| `cargo install` | 9.0 s | 6.9 s | 9.4 s |
| Kurulu komutun boyutu | 1,238,528 bayt | 1,238,528 bayt | 1,238,528 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 7.69 s | 7.72 s | 8.31 s |
| Bunun içinde standart kütüphanenin hazırlanması | 7.46 s | 7.48 s | 8.04 s |
| Sonrasında önbellek klasörünün boyutu | 99,568,908 bayt | 99,568,796 bayt | 99,569,070 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 146.93 ms | 147.42 ms | 152.29 ms |

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 25.24 ila 27.38 | 26.24 ila 28.29 | 32.34 ila 35.97 | 33.09 ila 39.56 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.137 ila 0.147 | 0.198 ila 0.201 | 0.189 ila 0.195 | 0.233 ila 0.256 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 2.393 ila 3.321 | 2.614 ila 4.176 | 10.631 ila 12.167 | 11.371 ila 13.023 |
| Kaydetmenin kendisi | 200 | 0.068 ila 0.135 | 0.090 ila 0.216 | 0.158 ila 0.188 | 0.177 ila 0.228 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 2.470 ila 3.471 | 2.687 ila 4.332 | 10.799 ila 12.375 | 11.536 ila 13.242 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 17 ila 19 ms | 18 ila 20 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 34.0 MiB | |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 93.6 ila 95.7 MiB | |

0.1.7'nin benchmark'ı, üç çalıştırma. 0.1.6'ya karşı yapılan dokuz çalıştırmanın her biri
`system.rs` dosyasında sona erdi, çünkü 0.1.6 onu macOS'te 501 ile yanıtlar (bkz. 0.1.8'in
değişiklik günlüğü); bu yüzden 0.1.6 sütunu yoktur. İlk satır, ajanın bir sarmalayıcısının
(wrapper), runner'ının kullanabildiği aralıktan `lsof` ile boş bir port seçmek için ihtiyaç duyduğu
süreyi içerir ve tek başına Rusterpret'ın başlatılması değildir.

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar, portun seçimiyle birlikte | 20 | 44.539 ila 45.406 | 47.392 ila 49.110 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 25.356 ila 25.684 | 25.861 ila 26.979 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.089 | 0.105 ila 0.108 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 2.280 ila 2.310 | 2.585 ila 2.686 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 3.031 ila 3.137 | 3.299 ila 3.596 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 3.329 ila 3.437 | 3.624 ila 3.971 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 14.608 ila 15.046 | 15.608 ila 16.316 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 9.982 ila 10.461 | 10.704 ila 14.481 |
| `fib(27)` isteği, yorumlanmış | 30 | 17.402 ila 17.477 | 17.946 ila 18.070 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.262 | 0.272 ila 0.283 |
| Adım sınırının durdurduğu istek | 10 | 271.083 ila 274.630 | 272.984 ila 279.399 |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 8.804 ila 8.964 | 9.757 ila 9.909 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.329 ila 0.373 | 0.801 ila 0.888 |
| Depodan okunan liste | 300 | 0.204 ila 0.243 | 0.269 ila 0.280 |

| Program | Satır | İstek başına adım | Medyan | p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 485 | 0.089 ila 0.091 | 0.101 ila 0.103 | 0.00 |
| `waiting.rs` | 49 | 5,018 | 0.107 ila 0.113 | 0.120 ila 0.123 | 0.12 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,995 | 0.155 ila 0.164 | 0.169 ila 0.185 | 0.25 ila 0.29 |
| `abstractions.rs` | 196 | 25,710 | 0.194 ila 0.196 | 0.205 ila 0.211 | 0.54 ila 0.58 |
| `shapes.rs` | 169 | 26,563 | 0.182 ila 0.186 | 0.192 ila 0.199 | 0.75 ila 0.79 |
| `numbers.rs` | 72 | 35,731 | 0.217 ila 0.221 | 0.228 ila 0.243 | 0.75 ila 0.79 |
| `system.rs` | 101 | 40,003 ila 40,163 | 0.282 ila 0.290 | 0.304 ila 0.307 | 0.54 ila 0.58 |
| `details.rs` | 212 | 83,540 | 0.430 ila 0.436 | 0.456 ila 0.466 | 2.00 |
| `collections.rs` | 127 | 131,076 | 0.527 ila 0.531 | 0.557 ila 0.565 | 2.33 ila 2.46 |
| `math.rs` | 189 | 392,586 | 1.256 ila 1.271 | 1.331 ila 1.336 | 10.88 ila 11.04 |
| `integers.rs` | 214 | 1,148,999 | 3.391 ila 3.435 | 3.475 ila 3.535 | 28.67 ila 30.62 |

Mac'teki native süreler, oradaki saatin çözünürlüğü olan yaklaşık 0.042 µs'lik kademelerle gelir; bu
yüzden en küçük sayfada 0.00 görünür.

Boş bir önbellek klasörüyle ilk başlatma, program başına dönüşümlü olarak üçer kez: 0.1.6 için 7.65,
7.72 ve 7.94 s, 0.1.7 için 7.47, 7.74 ve 8.00 s; her birinde önbellek klasöründe 98,683,170 bayt.

Sayılar ne söylüyor:

- **Tek seferlik kurulum 120 ila 137 saniye sürdü:** rustup 4.4 ila 5.2 s, süresi ağa bağlı olan 1.1
  GB boyutundaki toolchain 97 ila 115 s, `cargo install` 6.9 ila 9.4 s ve ilk başlatmada standart
  kütüphane 7.5 ila 8.0 s. Ondan sonraki ilk istek 147 ila 152 ms sürdü.
- **Kurulu komutla çalışmak:** sunucu başlatıldıktan sonra ilk istek küçük sayfa için 25.2 ila 27.4
  ms, modüllü sayfa için 32.3 ila 36.0 ms sürdü. Değişmemiş bir istek, Python ile yazılmış
  istemciyle 0.14 ila 0.15 ms ve 0.19 ila 0.20 ms, Rust ile yazılmış benchmark'ta ise 0.089 ms
  sürdü. Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren sayıldığında 2.4 ila
  3.3 ms ve 10.6 ila 12.2 ms sürdü; p95 en fazla 4.2 ms ve 13.0 ms'dir.
- **Yorumlayıcı `fib(27)` çağrısını 17.4 ila 17.5 ms'de çalıştırdı,** native 0.262 ms'nin 66 katı,
  saniyede yaklaşık 366 milyon adımla.
- **Mac'te ölçülmeyenler:** `endurance`, `pages`, `long` ve `interface` aşamaları ve daha eski bir
  sürümle karşılaştırma.

## 0.1.7

2026-12-01 tarihinde 15:22 ile 16:18 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ila 0.1.6 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. 0.1.7,
macOS standart kütüphanesinin yaptığı çağrıları yanıtlar ve sıfırdan bir kurulumu ölçer (bkz.
[`CHANGELOG.md`](CHANGELOG.md)). Linux'ta bir isteğin izlediği yolda değişenler: her istek, hangi
platform için yorumladığını sürecin sakladığı bir değerden okur; sistemin bir hatası, hedef host
olduğunda hiçbir şeyi değiştirmeyen bir çeviriden geçer; `Instant` de isteğe ait bir saati okur. Yeni
"Linux'ta sıfırdan bir kurulum" tablosu, bir geliştiricinin Rusterpret'ı kurma ve onunla çalışma
yolunu, rustup'tan bir değişiklikten sonraki ilk isteğe kadar ölçer. Bu bölümde hiçbir şey bir Mac'te
ölçülmedi.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,359,824 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.6, 1,343,264 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. `measure.py`, son dakikanın yük ortalaması 0.9'un üzerinde olmadığında bir çalıştırmayı başlatır. Diğer süreçleri sayan her çalıştırma sırasında bu süreçler 0.02 ila 0.04 işlemci kullandı, bu yüzden hiçbir çalıştırma tekrarlanmadı. `install` aşaması onları saymaz; bu aşamanın çalıştırmaları 0.85 ila 0.90 yük ortalamasında başladı. Ölçüm bir kez, saat 15:37'de, `benchmarks` ve `pause` aşamalarından sonra `measure.py` içindeki bir hata yüzünden durdu (bkz. değişiklik günlüğü). Kalan aşamalar 15:38'den itibaren aynı program üzerinde çalıştı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface`,
`endurance`, `pages` ve `install` aşamalarıyla, yayımlanan kod üzerinde ölçüldü; yalnızca "Bir
satıra yeniden bakıldı" başlığı altındaki karşılaştırma bunun dışındadır, o da nasıl ölçüldüğünü
kendisi söyler. Her tablo, üç çalıştırmanın en düşük ve en yüksek değerini verir; bir sütun aksini
söylemedikçe milisaniye cinsinden. Bunun istisnaları, çalıştırma başına tek değerle tek seferlik
kurulumun tablosu, satır başına 15 başlatmayla `pause` aşamasının tablosu, sürüm başına tek
çalıştırmayla 24 sayfalık tablo ve tur başına tek değerle yeniden bakılan satırın tablosudur.
Hazırlanmış kütüphaneler, benchmark'ın ve `endurance` ölçümünün her çalıştırmasından önce sayfa
önbelleğinden atıldı. `written` ve `long` aşamaları 0.1.7 için çalıştırılmadı.

### Linux'ta sıfırdan bir kurulum

`install` aşaması, üç çalıştırma. Her çalıştırma boş bir ev klasöründen başlar: önce
https://sh.rustup.rs adresinden rustup'ın resmî kurulum aracı, sonra README'nin adlandırdığı üç
bileşenle toolchain, sonra yayımlanan kodun çalışma kopyasından boş bir `CARGO_HOME` ve boş bir
target klasörüne `cargo install` ile kurulması. Her adımın ve sunucunun ortamı, oturumdan rustup,
cargo, Rust ya da Rusterpret'a ait hiçbir değişken içermez. Ardından deponun iki sayfası kendine ait
bir klasörden sunulur: 8 satırlık `examples/calculator.rs` `/calculator` adresinde, iki dosyada 101
satır olan `examples/vorgaenge` sayfası ve modülü de `/vorgaenge?status=offen` adresinde. Her istek,
Python ile yazılmış bir istemciden yeni bir bağlantı açar ve yanıtın son baytına kadar ölçülür. Her
yanıtın durum kodu, sürümü, nasıl hazırlandığı ve gövdesi denetlendi ve her yanıt ham bir dosyanın
bir satırıdır.

Tek seferlik kurulum, çalıştırma başına bir değer:

| Adım | Çalıştırma 1 | Çalıştırma 2 | Çalıştırma 3 |
| --- | ---: | ---: | ---: |
| rustup, indirildi ve kuruldu | 0.7 s | 0.7 s | 0.7 s |
| Toolchain, indirildi ve kuruldu | 22.0 s | 19.2 s | 21.1 s |
| Toolchain'in boyutu | 1,527,084,112 bayt | 1,527,084,112 bayt | 1,527,084,112 bayt |
| `cargo install` | 6.7 s | 6.6 s | 6.6 s |
| Kurulu komutun boyutu | 1,364,200 bayt | 1,364,168 bayt | 1,364,168 bayt |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar | 14.20 s | 14.32 s | 14.47 s |
| Bunun içinde standart kütüphanenin hazırlanması | 14.20 s | 14.32 s | 14.46 s |
| Sonrasında önbellek klasörünün boyutu | 105,749,227 bayt | 105,748,665 bayt | 105,748,947 bayt |
| İlk başlatmadan sonraki ilk istek, `/calculator` | 109.87 ms | 105.85 ms | 111.20 ms |

İki sayfayla çalışma, çalıştırma ve sayfa başına: sunucunun hazırlanmış kütüphaneyle 15 kez
başlatılması, her birinin ardından bir istek; sonra tek bir sunucuda 2,000 değişmemiş istek ve 200
değişiklik, her biri yeni bir değer: başka bir sayıyla `let x = 8;` ve modülde açık ile tamamlanmış
arasında değiştirilen A-103.

| Ölçüm | Çalıştırma başına örnek sayısı | `/calculator` medyan | `/calculator` p95 | `/vorgaenge` medyan | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunucunun bir başlatılmasından sonraki ilk istek | 15 | 29.30 ila 29.71 | 30.82 ila 33.00 | 46.89 ila 47.16 | 50.37 ila 57.58 |
| Hazırlanmış sayfanın değişmemiş isteği | 2000 | 0.272 ila 0.289 | 0.345 ila 0.362 | 0.370 ila 0.500 | 0.417 ila 0.527 |
| Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren | 200 | 6.028 ila 6.168 | 7.782 ila 9.289 | 21.994 ila 22.728 | 23.220 ila 29.330 |
| Kaydetmenin kendisi | 200 | 0.080 ila 0.155 | 62.059 ila 275.191 | 0.078 ila 0.145 | 0.159 ila 79.169 |
| Kaydetmenin öncesinden yanıta kadar | 200 | 6.132 ila 6.351 | 69.034 ila 283.352 | 22.116 ila 22.883 | 23.339 ila 102.564 |

| Ölçüm | Çalıştırma başına örnek sayısı | Medyan | p95 |
| --- | ---: | ---: | ---: |
| Sunucunun hazırlanmış kütüphaneyle başlatılması, adres yazdırılana kadar | 30 | 5 ms | 8 ila 9 ms |
| Çalıştırmadan sonra sunucunun yerleşik belleği | 1 | 92.1 ila 92.2 MiB | |
| Çalıştırmadan sonra sunucunun analiz süreçlerinin yerleşik belleği | 1 | 157.9 ila 159.4 MiB | |

Sayılar ne söylüyor:

- **Tek seferlik kurulum bu makinede 41 ila 44 saniye sürer:** rustup için 0.7 s, süresi ağa bağlı
  olan 1.5 GB boyutundaki toolchain için 19 ila 22 s, derleme için 6.6 ila 6.7 s ve ilk başlatmada
  standart kütüphane için 14.2 ila 14.5 s. İlk başlatmanın en fazla 0.01 s dışında tamamı standart
  kütüphanenin hazırlanmasıdır.
- **İlk başlatmadan sonraki ilk istek 106 ila 111 ms sürer.** Yeni bir önbellek klasörünün ilk analiz
  süreci, başlarken kullandığı kütüphane fonksiyonlarını çevirir ve önbellek klasörüne yazar; daha
  sonraki bir süreç onları oradan okur. Sunucunun daha sonraki bir başlatılmasından sonra ilk istek
  küçük sayfa için 29.3 ila 29.7 ms, modüllü sayfa için 46.9 ila 47.2 ms sürer.
- **Değişmemiş bir istek küçük sayfa için 0.27 ila 0.29 ms,** modüllü sayfa için 0.37 ila 0.50 ms
  sürer; p95 en fazla 0.53 ms'dir. Python ile yazılmış istemci süre ekler: Rust ile yazılmış
  benchmark, 7 satırlık bir sayfa için 0.15 ila 0.20 ms'ye ihtiyaç duyar.
- **Bir değişiklikten sonraki ilk istek, kaydetmenin bitişinden itibaren sayıldığında küçük sayfa
  için 6.0 ila 6.2 ms,** modüllü sayfa için 22.0 ila 22.7 ms sürer; p95 en fazla 9.3 ms ve 29.3
  ms'dir. Kaydetmenin kendisi medyanda 0.08 ila 0.16 ms sürdü. 1,200 kaydetmenin 91'i 10 ms'den uzun
  sürdü, en uzunu 946 ms. Bir kaydetme, istemcinin Rusterpret'a sormadan önce dosyayı bu sabit diske
  yazmasıdır; bu yüzden bunlar Rusterpret'ın süresinde değil, son satırın p95 değerinde yer alır.
  Bazı kaydetmelerin neden bu kadar uzun beklediği incelenmedi.

### 0.1.7'de istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.6 medyan | 0.1.6 p95 | 0.1.7 medyan | 0.1.7 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.799 ila 7.384 | 7.851 ila 9.763 | 6.774 ila 6.846 | 8.004 ila 10.904 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.841 ila 36.287 | 49.800 ila 51.375 | 34.747 ila 35.657 | 42.199 ila 53.308 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.142 ila 0.160 | 0.174 ila 0.205 | 0.161 ila 0.204 | 0.188 ila 0.270 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.355 ila 6.600 | 7.428 ila 8.942 | 6.376 ila 6.590 | 8.365 ila 9.906 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.126 ila 8.215 | 9.433 ila 11.670 | 8.098 ila 8.281 | 8.708 ila 11.029 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.272 ila 10.469 | 15.160 ila 16.180 | 10.260 ila 10.402 | 10.791 ila 14.834 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.592 ila 36.628 | 43.626 ila 45.963 | 36.146 ila 36.656 | 43.079 ila 43.867 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.320 ila 25.401 | 26.859 ila 27.142 | 25.343 ila 25.588 | 26.935 ila 29.456 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.460 ila 33.858 | 34.892 ila 36.451 | 33.704 ila 33.898 | 34.388 ila 35.778 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.601 ila 0.619 | 0.606 ila 0.633 | 0.571 ila 0.601 | 0.581 ila 0.631 |
| Adım sınırının durdurduğu istek | 10 | 511.384 ila 518.749 | 521.450 ila 525.299 | 497.066 ila 516.023 | 529.805 ila 549.955 |
| Bir kaydı saklayan form (`examples/ablage`) | 300 | 55.997 ila 57.613 | 67.824 ila 68.331 | 56.031 ila 56.123 | 67.723 ila 68.240 |
| Zaten saklanmış bir kayıt için form | 300 | 0.486 ila 0.525 | 0.639 ila 0.894 | 0.486 ila 0.528 | 0.603 ila 0.895 |
| Depodan okunan liste | 300 | 0.386 ila 0.403 | 0.423 ila 0.450 | 0.400 ila 0.449 | 0.427 ila 0.479 |

Sayılar ne söylüyor:

- **Düzenlemeden sonraki bir istek 0.1.6'daki kadar sürer:** 7 satırlık program için 6.36 ila 6.60
  ms'ye karşılık 6.38 ila 6.59 ms, 196 satır için 36.59 ila 36.63 ms'ye karşılık 36.15 ila 36.66 ms,
  modüllü sayfa için de 25.32 ila 25.40 ms'ye karşılık 25.34 ila 25.59 ms. Aralıklar örtüşür.
- **`fib(27)`, adım sınırı, başlatma ve saklama 0.1.6'daki kadar sürer.** Aralıklar örtüşür.
  Benchmark 0.1.7 için saniyede 188.7 ila 189.5 milyon, 0.1.6 için 188.6 ila 190.8 milyon adım
  bildirdi.
- **Yeniden kullanılan bir sürümde istek her çalıştırmada daha yüksekti,** 0.142 ila 0.160 ms'ye
  karşılık 0.161 ila 0.204 ms. Aşağıdaki tablodaki aynı 7 satırlık sayfa, aynı çalıştırmalarda daha
  sonra istendiğinde 0.163 ila 0.174 ms'ye karşılık 0.152 ila 0.189 ms'dedir ve yan yana bir
  karşılaştırma hiçbir fark göstermez (aşağıya bakın).
- **Bir kaydın saklanması iki sürümde de medyanda 56.0 ila 57.6 ms sürdü,** bir gün önce 0.1.6 için
  ölçülen 66.4 ila 67.1 ms'ye karşılık. İki sürüm aynı biçimde değişti; dolayısıyla bu satırı sürüm
  değil, disk belirler.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.6 medyan | 0.1.6 en düşük ve en yüksek | 0.1.7 medyan | 0.1.7 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 35.5 | 33.4 ila 963.9 | 35.0 | 33.5 ila 43.9 |
| 0.2 saniye | 27.2 | 25.6 ila 31.5 | 26.8 | 25.5 ila 28.3 |
| 0.5 saniye | 27.6 | 26.6 ila 42.0 | 27.0 | 25.8 ila 40.5 |
| 1.0 saniye | 27.4 | 25.9 ila 42.4 | 27.0 | 25.6 ila 28.6 |

### 0.1.7'de sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.6 | İstek başına adım, 0.1.7 | 0.1.6 medyan | 0.1.7 medyan | 0.1.7 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.163 ila 0.174 | 0.152 ila 0.189 | 0.193 ila 0.236 | 0.03 ila 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.193 ila 0.231 | 0.219 ila 0.259 | 0.246 ila 0.359 | 0.32 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.319 ila 0.335 | 0.314 ila 0.361 | 0.457 ila 0.532 | 0.50 ila 0.54 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.415 ila 0.428 | 0.376 ila 0.414 | 0.430 ila 0.492 | 1.27 ila 1.29 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.372 ila 0.381 | 0.367 ila 0.400 | 0.413 ila 0.464 | 1.59 ila 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.463 ila 0.498 | 0.455 ila 0.486 | 0.499 ila 0.571 | 1.80 ila 1.91 |
| `system.rs` | 101 | 39,834 ila 39,915 | 39,755 ila 39,862 | 0.491 ila 0.529 | 0.508 ila 0.532 | 0.556 ila 0.587 | 1.24 ila 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 ila 0.901 | 0.844 ila 0.874 | 0.906 ila 1.011 | 4.34 ila 4.42 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.049 ila 1.127 | 1.044 ila 1.080 | 1.175 ila 1.247 | 5.20 ila 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.456 ila 3.512 | 3.320 ila 3.380 | 3.786 ila 4.560 | 25.29 ila 26.09 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.985 ila 9.021 | 8.839 ila 8.950 | 10.029 ila 10.385 | 77.74 ila 83.91 |

- **On bir programın sekizi 0.1.6'daki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her biri
  öncekiyle aynı sayıda adım yürütür; yalnızca `system.rs` bunun dışındadır, çünkü onun `HashMap`
  yapısı iki sürümde de rastgele baytlardan başlar.
- **Üç program her çalıştırmada daha hızlı,** aralıkların sınırları karşılaştırıldığında: `math.rs`
  yüzde 2.2 ila 5.5, `integers.rs` yüzde 0.4 ila 2.0 ve `abstractions.rs` yüzde 0.2 ila 12.1, aynı
  adımlarla: 0.1.7, onların yürüttüğü talimatların hiçbirini değiştirmedi. Açık işler, tek bir
  yorumlayıcının iki derlemesinin yüzde 1 ila 3, tek tek çalıştırmaların ise daha fazla
  farklılaştığını kaydediyor. Bu daha fazla incelenmedi.

### Bir satıra yeniden bakıldı

Yeniden kullanılan bir sürümde istek, benchmark'ın her çalıştırmasında daha yüksekti. Ölçümden
sonra, saat 16:24'te, Python ile yazılmış küçük bir istemci (oturumun klasöründeki `ab_probe.py`,
depoda değil) 0.1.6 ve 0.1.7'yi aynı 7 satırlık sayfayla yan yana başlattı ve onları dönüşümlü
olarak sorguladı: program başına 5,000 isteklik dört tur, her istek yeni bir bağlantıda. Ham çıktı
sonuçlarla birlikte saklanır.

| Tur | 0.1.6 medyan | 0.1.6 p95 | 0.1.7 medyan | 0.1.7 p95 |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.157 | 0.202 | 0.169 | 0.206 |
| 2 | 0.154 | 0.211 | 0.179 | 0.235 |
| 3 | 0.182 | 0.232 | 0.178 | 0.227 |
| 4 | 0.192 | 0.226 | 0.179 | 0.225 |

0.1.7 ilk iki turda daha yavaş, son iki turda daha hızlıydı. Aynı programın iki turu arasındaki
farktan daha büyük bir fark görülmez.

### Aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister. Bu aşama
yalnızca yeni programı ölçer. 0.1.6'nın sayıları onun bölümündekilerdir; bir gün önce ölçüldüler.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.278 ila 0.346 | 0.307 ila 0.383 | 0.813 ila 0.866 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.374 ila 0.377 | 0.391 | 0.513 ila 0.591 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.400 ila 0.402 | 0.417 ila 0.420 | 0.569 ila 0.641 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.085 ila 0.089 | 0.095 ila 0.107 | 0.134 ila 0.166 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.548 ila 0.551 | 0.570 ila 0.599 | 0.998 ila 1.108 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.582 ila 0.585 | 0.609 ila 0.616 | 1.170 ila 1.276 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.612 ila 0.614 | 0.643 ila 0.649 | 0.993 ila 1.324 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.265 ila 0.286 | 0.274 ila 0.589 | 0.335 ila 0.692 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 6.919 ila 7.012 | 7.458 ila 7.912 | 10.333 ila 33.665 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.370 ila 7.377 | 7.797 ila 8.296 | 10.993 ila 11.216 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.396 ila 7.443 | 7.977 ila 8.269 | 22.361 ila 41.685 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.617 ila 6.717 | 7.537 ila 8.279 | 9.776 ila 15.173 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 37.029 ila 37.207 | 43.208 ila 44.909 | 51.707 ila 55.368 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.268 ila 37.578 | 44.492 ila 50.647 | 51.400 ila 53.681 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.418 ila 37.460 | 46.951 ila 50.271 | 52.153 ila 54.541 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.614 ila 36.906 | 42.760 ila 43.468 | 47.968 ila 50.301 |

- **Her yol 0.1.6'daki kadar sürer.** Bir değişiklikten sonraki ilk isteğin medyanları, her yoldan
  ve iki sayfa için de 0.1.6'nınkilerle örtüşür ya da en fazla 0.1 ms ayrı durur; örneğin bir
  tarayıcının küçük sayfayı istediği biçimde 7.02 ila 7.10 ms'ye karşılık 6.92 ila 7.01 ms, büyük
  sayfa için de 36.97 ila 37.53 ms'ye karşılık 37.03 ila 37.21 ms. Değişmemiş bir çağrının
  medyanları örtüşür ya da en fazla 0.002 ms ayrı durur. Bunlar dönüşümlü olarak değil, bir gün
  arayla ölçüldü.

### 0.1.7'de ilk başlatma ve boyut

| Ölçüm | 0.1.6 | 0.1.7 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.48 ila 14.72 s | 14.57 ila 14.74 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 1,338,992 bayt, kurulduğu hâliyle 1,343,264 bayt | 1,359,824 bayt |
| temiz bir target dizininden `cargo build --release` | 6.46 s | 6.58 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 787,551 bayt | 787,551 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 32.9 ila 33.8 MiB | 33.8 ila 33.9 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 32.9 ila 33.8 MiB | 33.8 ila 33.9 MiB |

İlk başlatma eskisi kadar sürer ve hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde 1.6,
yani 20,832 bayt daha büyük. Benchmark'ın 2,000 hazırlaması boyunca sunucu iki sürümde de büyümedi.
0.1.6'nın derleme süresi, kendi bölümü için ölçülendir.

### Dört istemciyle ve meşgul bir makinede hazırlamalar

0.1.0 bölümündeki gibi, yok sayılan `endurance` testi: 196 satırlık bir programı (`abstractions.rs`)
tekrar tekrar düzenler ve ister; böylece her istek bir hazırlamadır. Üç kez çalıştı; her
çalıştırmadan önce kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında işlemci başına
bir sürecin, yani 32 sürecin sonsuz bir döngü çalıştırdığı anlamına gelir. 0.1.6'nın sayıları onun
bölümündekilerdir; bir gün önce ölçüldüler.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 78.037 ila 81.070 | 93.647 ila 98.362 | 102.719 ila 108.819 | 893.007 ila 913.645 |
| Hazırlama, bir istemci, sakin makine | 300 | 32.806 ila 34.423 | 36.170 ila 36.271 | 42.679 ila 43.479 | 50.024 ila 51.309 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 30.527 ila 30.611 | 35.996 ila 36.254 | 42.079 ila 42.322 | 51.742 ila 56.056 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 56.016 ila 75.208 | 102.132 ila 103.190 | 113.818 ila 113.947 | 124.071 ila 130.847 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 52.991 ila 67.873 | 102.259 ila 103.029 | 114.864 ila 116.040 | 128.966 ila 136.941 |

- **Hazırlamalar 0.1.6'daki kadar ya da biraz daha kısa sürer:** sakin bir makinede bir istemciyle
  36.4 ila 36.6 ms'ye karşılık 36.2 ila 36.3 ms, dört istemciyle 36.2 ms'ye karşılık 36.0 ila 36.3
  ms, meşgul bir makinede bir istemciyle de 103.8 ila 104.5 ms'ye karşılık 102.1 ila 103.2 ms. Bunlar
  dönüşümlü olarak değil, bir gün arayla ölçüldü.
- **Yeni bir analiz süreci bu programın ilk hazırlaması için 94 ila 98 ms'ye ihtiyaç duyar,** önceki
  88 ila 98 ms'ye karşılık.

### 0.1.7'de 25,005 hazırlama boyunca bellek

`endurance` ölçümünün aynı üç çalıştırması, her sürecin yerleşik boyutunu ve
`/proc/<pid>/smaps_rollup` içinden anonim belleğini okudu: bir istemciyle tek bir sayfanın 5,001
hazırlaması, sonra dört istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 ila 28.0 | 1 | 30.5 | 58.3 ila 58.4 | 12.7 |
| 1 | 1 | 31.7 ila 31.8 | 1 | 98.8 ila 99.0 | 130.6 ila 130.7 | 37.5 ila 37.6 |
| 1,001 | 1 | 32.4 ila 32.5 | 1 | 120.1 ila 120.7 | 152.5 ila 153.1 | 59.1 ila 59.8 |
| 3,001 | 1 | 32.7 ila 32.8 | 1 | 120.4 ila 120.8 | 153.1 ila 153.5 | 59.7 ila 60.1 |
| 5,001 | 1 | 32.7 ila 32.8 | 1 | 120.3 ila 120.8 | 153.1 ila 153.5 | 59.6 ila 60.1 |
| 4 | 4 | 42.9 ila 43.0 | 4 | 97.4 ila 99.3 | 436.0 ila 438.8 | 139.5 ila 139.7 |
| 4,004 | 4 | 45.3 ila 45.8 | 4 | 118.2 ila 139.0 | 538.8 ila 560.9 | 241.2 ila 261.1 |
| 12,004 | 4 | 45.3 ila 45.9 | 4 | 118.3 ila 139.4 | 564.6 ila 569.4 | 265.1 ila 269.3 |
| 20,004 | 4 | 45.5 ila 46.2 | 4 | 116.3 ila 139.6 | 551.6 ila 572.1 | 253.7 ila 271.9 |

- **Sunucu 0.1.6'daki kadar bellek kaplar:** bir istemciyle 5,001 hazırlamadan sonra 32.6 MiB'a
  karşılık 32.7 ila 32.8 MiB, dört istemciyle de 45.2 ila 46.0 MiB'a karşılık 45.3 ila 46.2 MiB.
- **Dört istemciyle bütün süreçler birlikte 536 ila 593 MiB'a karşılık 533 ila 572 MiB yer kaplar;**
  bu aralıklar 4,004 hazırlamadan itibaren her okumayı kapsar, tablonun göstermediği 8,004 ve 16,004
  hazırlamadan sonraki okumalar da buna dahildir. Aynı okumalarda tek bir analiz süreci 112 ila 140
  MiB'a karşılık 116 ila 140 MiB yer kapladı.

### 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması; sürüm başına bir çalıştırma, saat 16:11'de, `endurance`
ölçümünün hemen ardından.

| Okuma anı | 0.1.6, sunucu | 0.1.7, sunucu | 0.1.6, analiz süreci | 0.1.7, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.2 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 125.9 MiB | 124.8 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.4 MiB | 82.4 MiB | 132.3 MiB | 132.1 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.7 MiB | 82.7 MiB | 132.6 MiB | 133.1 MiB |

- **24 sayfa 0.1.6'daki kadar bellek kaplar:** sunucu tam olarak aynı kadar, analiz süreci her iki
  yönde de 1.1 MiB içinde.

## 0.1.6

2026-11-30 tarihinde 19:57 ile 21:01 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ila 0.1.5 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. 0.1.6 bir
sayfanın verileri dosyalarda saklamasını sağlar (bkz. [`CHANGELOG.md`](CHANGELOG.md)). Bir isteğin
izlediği yolda değişenler: yorumlayıcı, kütüphanenin dosyalar için yaptığı çağrıları yanıtlar; her
istek, bir sayfa bir dosya açana kadar boş kalan bir açık dosyalar tablosu alır; bir hazırlamayı
beklemiş olan bir istek de o hazırlamanın oluşturulduğu dosyaları denetler. Önceki tabloların
sayfalarından hiçbiri dosya açmaz. Yeni "Bir kaydın saklanması" tablosu, dosya açan sayfaları ölçer.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Ölçülen klasörlerin diski | WDC WD30EFRX, dönen 3 TB'lık bir sabit disk, ext4 (`noatime`) ile |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,338,992 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.5, 1,321,192 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. `measure.py`, son dakikanın yük ortalaması 0.9'un üzerinde olmadığında bir çalıştırmayı başlatır. Her çalıştırma sırasında diğer süreçler 0.02 ila 0.07 işlemci kullandı, bu yüzden hiçbir çalıştırma tekrarlanmadı. Ölçümün daha önceki iki başlatılışı, kod değiştirildiği için elle durduruldu (bkz. değişiklik günlüğü): 19:39'daki ilk çalıştırmasından önce, 19:43'teki ise benchmark'ın beş çalıştırmasından sonra. Onlardan hiçbir şey bu bölümde yer almaz |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface`,
`endurance` ve `pages` aşamalarıyla, yayımlanan kod üzerinde ölçüldü; yalnızca "Bir kaydın
saklanması" tablosunun native sütunu ile "İki satıra yeniden bakıldı" başlığı altındaki
karşılaştırma bunun dışındadır, ikisi de nasıl ölçüldüğünü kendisi söyler. Her tablo, üç çalıştırmanın en düşük ve en yüksek değerini verir; bir sütun aksini
söylemedikçe milisaniye cinsinden. Bunun istisnaları, satır başına 15 başlatmayla `pause` aşamasının
tablosu ve sürüm başına tek çalıştırmayla 24 sayfalık tablodur. Hazırlanmış kütüphaneler,
benchmark'ın ve `endurance` ölçümünün her çalıştırmasından önce sayfa önbelleğinden atıldı. `written`
ve `long` aşamaları 0.1.6 için çalıştırılmadı: sayfa önbelleğinin durumu 0.1.1 bölümünde, 100,000
hazırlama boyunca bellek ise 0.1.0 bölümündedir.

### 0.1.6'da istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.5 medyan | 0.1.5 p95 | 0.1.6 medyan | 0.1.6 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.788 ila 6.929 | 7.527 ila 8.521 | 7.244 ila 7.394 | 10.119 ila 10.764 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.870 ila 36.194 | 50.800 ila 52.333 | 34.694 ila 42.349 | 52.793 ila 56.168 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.183 ila 0.200 | 0.223 ila 0.251 | 0.185 ila 0.198 | 0.231 ila 0.251 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.429 ila 6.535 | 9.234 ila 9.963 | 6.372 ila 6.613 | 7.447 ila 8.932 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.038 ila 8.232 | 11.190 ila 12.150 | 8.034 ila 8.221 | 10.916 ila 11.388 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.255 ila 10.388 | 10.927 ila 16.214 | 10.274 ila 10.416 | 15.485 ila 15.627 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.291 ila 36.837 | 44.062 ila 46.018 | 36.646 ila 37.181 | 43.787 ila 49.558 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.532 ila 25.897 | 27.691 ila 34.233 | 25.204 ila 25.606 | 27.435 ila 34.948 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.498 ila 34.496 | 35.551 ila 52.767 | 32.705 ila 33.863 | 34.954 ila 35.812 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.520 ila 0.554 | 0.526 ila 0.555 | 0.519 ila 0.539 | 0.528 ila 0.543 |
| Adım sınırının durdurduğu istek | 10 | 517.698 ila 529.204 | 531.618 ila 545.230 | 501.927 ila 519.015 | 526.720 ila 543.577 |

Sayılar ne söylüyor:

- **Düzenlemeden sonraki bir istek 0.1.5'teki kadar sürer:** 7 satırlık program için 6.43 ila 6.54
  ms'ye karşılık 6.37 ila 6.61 ms, 196 satır için 36.29 ila 36.84 ms'ye karşılık 36.65 ila 37.18 ms,
  modüllü sayfa için de 25.53 ila 25.90 ms'ye karşılık 25.20 ila 25.61 ms. Aralıklar örtüşür.
- **`fib(27)` ve adım sınırı 0.1.5'teki kadar sürer:** `fib(27)` 33.50 ila 34.50 ms'ye karşılık
  32.71 ila 33.86 ms sürer, adım sınırına ise 517.7 ila 529.2 ms'ye karşılık 501.9 ila 519.0 ms
  sonra ulaşılır. Aralıklar örtüşür. Benchmark 0.1.6 için saniyede 188.8 ila 195.5 milyon, 0.1.5
  için 185.3 ila 190.8 milyon adım bildirdi.
- **Süreç başlangıcı benchmark'ta yaklaşık 0.46 ms daha yüksek;** her çalıştırmada, 6.79 ila 6.93
  ms'ye karşılık 7.24 ila 7.39 ms. Sonradan yalnızca başlatmaları karşılaştıran bir ölçüm hiçbir
  fark göstermez (aşağıya bakın).
- **Yeni bir sürecin ilk isteğinin** en düşük medyanı aynıdır: 34.87 ms'ye karşılık 34.69 ms.
  0.1.6'nın bir çalıştırmasının medyanı 42.35 ms idi; o çalıştırmanın 20 örneği, yeni bir sürecin
  ilk isteğinin her sürümde yaptığı gibi, 34.6 ile 900.5 ms arasına yayıldı.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.5 medyan | 0.1.5 en düşük ve en yüksek | 0.1.6 medyan | 0.1.6 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 35.6 | 34.4 ila 898.1 | 34.5 | 33.7 ila 52.3 |
| 0.2 saniye | 26.7 | 25.7 ila 36.2 | 27.8 | 26.5 ila 42.1 |
| 0.5 saniye | 27.3 | 26.4 ila 38.5 | 27.5 | 26.2 ila 33.8 |
| 1.0 saniye | 27.1 | 25.8 ila 27.9 | 27.4 | 26.2 ila 43.7 |

### Bir kaydın saklanması

Benchmark'ın üç yeni satırı, iki dosyasıyla `examples/ablage` üzerinde. İlk satırın her örneğinden
önce test saklanmış listeyi siler; böylece her form kaydını yeniden saklar. İkinci satır aynı kaydı
bir kez daha gönderir; kayıt listede bulunur ve hiçbir şey saklanmaz. Üçüncü satır listeyi ister.
0.1.5 saklama yapamaz, bu yüzden benchmark onun için bu satırları dışarıda bırakır; native sütun ise
kendine ait bir programdan gelir: aynı `speicher.rs`, `rustc -C opt-level=3` ile derlendi ve
ölçümden sonra, 21:00 ile 21:01 arasında, aynı diskteki bir klasörde satır başına 300 kez, üç
çalıştırmada çağrıldı. Bu program `speicher.rs` dosyasının fonksiyonlarını HTTP olmadan çağırır ve
hiçbir sayfa oluşturmaz.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek | Native medyan |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bir kaydı saklayan form: kilit, yeni dosya, `sync_all`, `rename`, klasörün `sync_all` çağrısı | 300 | 43.913 ila 55.485 | 66.403 ila 67.111 | 78.138 ila 78.344 | 79.481 ila 122.846 | 67.057 ila 67.092 |
| Zaten saklanmış bir kayıt için form: kilit ve okuma | 300 | 0.442 ila 0.446 | 0.466 ila 0.501 | 0.800 ila 0.893 | 1.056 ila 1.294 | 0.029 |
| Depodan okunan liste | 300 | 0.362 ila 0.379 | 0.401 ila 0.427 | 0.429 ila 0.470 | 0.717 ila 0.794 | 0.012 ila 0.013 |

Sayılar ne söylüyor:

- **Bir kaydın saklanması diskin ihtiyaç duyduğu kadar sürer:** HTTP üzerinden, yorumlanarak 66.4
  ila 67.1 ms; aynı fonksiyon native Rust'ta, HTTP olmadan 67.1 ms sürer. İki `sync_all` çağrısı
  dönen bir sabit diski bekler. Hareketli parçası olmayan bir diskte bu satır çok daha kısa olurdu;
  bu ölçülmedi.
- **Kaydı zaten saklanmış olan bir form** 0.47 ila 0.50 ms, liste ise 0.40 ila 0.43 ms sürer.
  Hazırlanmış en küçük sayfanın bir isteği yukarıdaki tabloda 0.19 ila 0.20 ms sürer; dolayısıyla
  depoyu okumak ve sayfayı oluşturmak yorumlanarak yaklaşık 0.2 ila 0.3 ms sürer. Native program
  yalnızca `speicher.rs` çağrıları için 0.01 ila 0.03 ms'ye ihtiyaç duyar.

### 0.1.6'da sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.5 | İstek başına adım, 0.1.6 | 0.1.5 medyan | 0.1.6 medyan | 0.1.6 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.141 ila 0.167 | 0.157 ila 0.172 | 0.188 ila 0.238 | 0.03 ila 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.248 ila 0.263 | 0.209 ila 0.256 | 0.273 ila 0.347 | 0.33 ila 0.34 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.316 ila 0.361 | 0.324 ila 0.358 | 0.509 ila 0.541 | 0.50 ila 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.370 ila 0.418 | 0.376 ila 0.384 | 0.436 ila 0.634 | 1.29 ila 1.31 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.363 ila 0.395 | 0.369 ila 0.372 | 0.406 ila 0.625 | 1.54 ila 1.57 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 ila 0.492 | 0.459 ila 0.503 | 0.570 ila 0.745 | 1.75 ila 1.89 |
| `system.rs` | 101 | 39,745 ila 39,852 | 39,745 ila 39,808 | 0.472 ila 0.481 | 0.485 ila 0.487 | 0.557 ila 0.569 | 1.23 ila 1.26 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.792 ila 0.841 | 0.830 ila 0.834 | 0.981 ila 0.994 | 4.51 ila 4.66 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.012 ila 1.057 | 1.027 ila 1.036 | 1.141 ila 1.208 | 5.16 ila 5.30 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.142 ila 3.193 | 3.325 ila 3.364 | 4.463 ila 4.665 | 24.47 ila 25.88 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.546 ila 8.611 | 8.704 ila 8.847 | 9.803 ila 10.253 | 77.48 ila 83.74 |

- **On bir programın sekizi 0.1.5'teki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her biri
  öncekiyle aynı sayıda adım yürütür.
- **Üç program her çalıştırmada daha yavaş,** aralıkların sınırları karşılaştırıldığında: `math.rs`
  yüzde 4.1 ila 7.1, 3.142 ila 3.193 ms'ye karşılık 3.325 ila 3.364 ms; `integers.rs` yüzde 1.1 ila
  3.5, 8.546 ila 8.611 ms'ye karşılık 8.704 ila 8.847 ms; `system.rs` da yüzde 0.8 ila 3.2, 0.472
  ila 0.481 ms'ye karşılık 0.485 ila 0.487 ms. Hiçbiri dosya açmaz. `math.rs` ve `integers.rs`
  öncekiyle aynı adımları yürütür. `system.rs`, hash'leri rastgele baytlardan başlayan bir `HashMap`
  doldurur, bu yüzden adım sayısı iki sürümde de istekten isteğe değişir. `math.rs` yeniden ölçüldü,
  aşağıya bakın.

### İki satıra yeniden bakıldı

Benchmark'ın dört satırı her çalıştırmada daha yüksek çıktı: süreç başlangıcı, `math.rs`,
`integers.rs` ve `system.rs`. Ölçümden sonra bunların ikisi, üç program arasında farkı en büyük olan
`math.rs` ve başlatma, Python ile yazılmış küçük bir istemciyle (oturumun klasöründeki
`tools/ab.py`, depoda değil) bir kez daha ölçüldü: 20:58 ile 21:00 arasında, yük ortalaması 0.4 ile
1.0 arasındayken, hemen art arda üç seri yapıldı; her seride yan yana çalışan ve dönüşümlü olarak
sorulan dört sunucu vardı:

- crates.io'dan `cargo install` ile kurulduğu hâliyle 0.1.5 (bu komut onu bu makinede derledi),
- bir çalışma kopyasında `cargo build --release` ile derlenen 0.1.5 kaynağı (`e74bcb5`),
- yukarıda ölçülen 0.1.6,
- ve 0.1.6'nın bir denemesi: dosyalarla ilgili kod, yorumlayıcının kütüphane çağrılarını yanıtlayan
  fonksiyonundan dışarı taşınmıştır; `math.rs` bu fonksiyonu her matematik fonksiyonu için çağırır.

Seri başına: sunucu başına `x=39` ile 2,000 `math.rs` isteği ve program başına, tek dosya olarak
`doubled.rs` ile, her biri adres yazdırılana kadar süren 30 başlatma.

| Program | `math.rs` medyanı, üç seri | Başlatmanın medyanı, üç seri |
| --- | ---: | ---: |
| kurulduğu hâliyle 0.1.5 | 3.149 ila 3.210 | 6.340 ila 6.478 |
| 0.1.5, aynı kaynak bir çalışma kopyasında derlendi | 3.274 ila 3.322 | 6.451 ila 6.535 |
| 0.1.6 | 3.360 ila 3.414 | 6.366 ila 6.516 |
| dosyalarla ilgili kodu dışarı taşınmış 0.1.6 | 3.437 ila 3.462 | 6.373 ila 6.494 |

- **`math.rs` farkının yaklaşık yarısı derlemeden, diğer yarısı koddan gelir:** bir çalışma
  kopyasında derlenen aynı 0.1.5 kaynağı her seride kurulu programdan yüzde 2.6 ila 4.0 daha
  yavaştır, 0.1.6 ise o derlemenin yüzde 1.5 ila 4.3 üzerindedir. İki aralık örtüşür. Açık işler,
  0.1.1'den beri tek bir yorumlayıcının iki derlemesinin yüzde 1 ila 3 farklılaştığını kaydediyor;
  burada fark yüzde 4.0'a kadar çıkıyor.
- **Dosyalarla ilgili kodu dışarı taşımak onu yavaşlattı,** üç serinin hepsinde; dolayısıyla neden
  o fonksiyonun boyutu değildir. Deneme benimsenmedi.
- **Programlar yan yana başlatıldığında başlatma 0.1.5'teki kadar sürer:** 6.34 ila 6.48 ms'ye
  karşılık 6.37 ila 6.52 ms. Benchmark'ın 0.46 ms'si burada görülmedi. İki ölçüm birbirinden
  farklıdır: benchmark her başlatmadan önce bir klasör oluşturup kaynağı yazar, testlerinin
  ayarladığı değişkenleri ayarlar ve her programı art arda 20 kez başlatır; her başlatma, bir önceki
  süreç analiz süreciyle birlikte durdurulduktan hemen sonra gelir. Benchmark'taki fark
  açıklanmadı.

### Aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister. Bu aşama
yalnızca yeni programı ölçer. 0.1.5'in sayıları onun bölümündekilerdir; aynı gün saat 17:21'de, üç
saat önce ölçüldüler.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.289 ila 0.343 | 0.324 ila 0.364 | 0.779 ila 0.858 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.357 ila 0.375 | 0.391 ila 0.411 | 0.614 ila 0.642 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.398 ila 0.400 | 0.414 ila 0.420 | 0.545 ila 0.647 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.085 ila 0.102 | 0.101 ila 0.196 | 0.119 ila 0.251 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.546 ila 0.548 | 0.571 ila 0.586 | 1.143 ila 1.294 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.580 ila 0.581 | 0.609 ila 0.618 | 1.194 ila 1.375 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.608 ila 0.610 | 0.633 ila 0.639 | 1.107 ila 1.341 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.285 ila 0.290 | 0.295 ila 0.536 | 0.651 ila 0.819 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 7.024 ila 7.099 | 7.680 ila 7.978 | 10.372 ila 10.723 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.403 ila 7.438 | 8.170 ila 8.792 | 11.203 ila 11.805 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.471 ila 7.480 | 8.329 ila 8.617 | 32.258 ila 52.983 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.683 ila 6.848 | 8.297 ila 9.556 | 13.621 ila 23.558 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 36.966 ila 37.533 | 45.044 ila 51.834 | 55.171 ila 58.143 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.430 ila 37.723 | 44.240 ila 51.249 | 53.369 ila 57.219 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.556 ila 37.960 | 48.657 ila 50.882 | 55.975 ila 59.147 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.609 ila 37.120 | 43.746 ila 48.803 | 54.784 ila 57.396 |

- **Bir değişiklikten sonraki ilk istek her yoldan 0.1.5'teki kadar sürer.** Medyanlar, her yoldan
  ve iki sayfa için de 0.1.5'inkilerle örtüşür; örneğin bir tarayıcının küçük sayfayı istediği
  biçimde 7.04 ila 7.14 ms'ye karşılık 7.02 ila 7.10 ms, büyük sayfa için de 37.29 ila 37.62 ms'ye
  karşılık 36.97 ila 37.53 ms.
- **Küçük sayfanın değişmemiş bir çağrısı, arayüzün üç yolundan 0.1.5'in sayılarından daha
  düşük:** HTTP API'si üzerinden 0.381 ila 0.395 ms'ye karşılık 0.357 ila 0.375 ms, HTTP üzerinden
  MCP ile 0.403 ila 0.414 ms'ye karşılık 0.398 ila 0.400 ms, standart girdi üzerinden MCP ile de
  0.106 ila 0.108 ms'ye karşılık 0.085 ila 0.102 ms. Bunlar dönüşümlü olarak değil, üç saat arayla
  ölçüldü.

### 0.1.6'da ilk başlatma ve boyut

| Ölçüm | 0.1.5 | 0.1.6 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.47 ila 14.53 s | 14.44 ila 14.74 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 1,321,072 bayt, kurulduğu hâliyle 1,321,192 bayt | 1,338,992 bayt |
| temiz bir target dizininden `cargo build --release` | 6.37 s | 6.46 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 787,551 bayt | 787,551 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 35.6 ila 35.7 MiB | 33.8 ila 33.9 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 35.6 ila 35.7 MiB | 33.8 ila 33.9 MiB |

İlk başlatma eskisi kadar sürer ve hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde 1.4
daha büyük. Benchmark'ın 2,000 hazırlaması boyunca sunucu iki sürümde de büyümedi. Benchmark'ta
0.1.6'nın sunucusu her çalıştırmada 0.1.5'inkinden 1.7 ila 1.9 MiB daha az bellek kapladı;
`endurance` ölçümünde ikisi de aynı belleği kapladı. Bu incelenmedi. 0.1.5'in derleme süresi, kendi
bölümü için ölçülendir.

### Dört istemciyle ve meşgul bir makinede hazırlamalar

0.1.0 bölümündeki gibi, yok sayılan `endurance` testi: 196 satırlık bir programı (`abstractions.rs`)
tekrar tekrar düzenler ve ister; böylece her istek bir hazırlamadır. Üç kez çalıştı; her
çalıştırmadan önce kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında işlemci başına
bir sürecin, yani 32 sürecin sonsuz bir döngü çalıştırdığı anlamına gelir. 0.1.5'in sayıları onun
bölümündekilerdir; aynı gün 17:24 ile 17:51 arasında, üç saat önce ölçüldüler.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 79.660 ila 82.142 | 88.279 ila 98.064 | 104.151 ila 106.984 | 917.468 ila 945.028 |
| Hazırlama, bir istemci, sakin makine | 300 | 33.951 ila 34.413 | 36.399 ila 36.627 | 45.470 ila 46.942 | 51.248 ila 62.753 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 30.675 ila 30.936 | 36.163 ila 36.218 | 43.242 ila 43.925 | 52.692 ila 55.007 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 55.298 ila 62.847 | 103.820 ila 104.499 | 114.820 ila 116.015 | 122.017 ila 130.709 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 52.688 ila 60.481 | 102.656 ila 103.409 | 115.111 ila 116.840 | 129.839 ila 133.812 |

- **Sakin bir makinede hazırlamalar 0.1.5'teki kadar sürer:** bir istemciyle 36.3 ila 36.6 ms'ye
  karşılık 36.4 ila 36.6 ms, dört istemciyle de 36.1 ila 36.2 ms'ye karşılık 36.2 ms.
- **Meşgul bir makinede bir istemci 0.7 ila 2.4 ms daha yüksek;** aralıkların sınırları
  karşılaştırıldığında, 102.1 ila 103.1 ms'ye karşılık 103.8 ila 104.5 ms. Dört istemciyle aralıklar
  örtüşür: 102.2 ila 102.9 ms'ye karşılık 102.7 ila 103.4 ms. İki sürüm üç saat arayla, makinede 32
  sonsuz döngü varken ölçüldü ve bu daha fazla incelenmedi.
- **Yeni bir analiz süreci bu programın ilk hazırlaması için 88 ila 98 ms'ye ihtiyaç duyar,** önceki
  84 ila 98 ms'ye karşılık.

### 0.1.6'da 25,005 hazırlama boyunca bellek

`endurance` ölçümünün aynı üç çalıştırması, her sürecin yerleşik boyutunu ve
`/proc/<pid>/smaps_rollup` içinden anonim belleğini okudu: bir istemciyle tek bir sayfanın 5,001
hazırlaması, sonra dört istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.8 ila 27.9 | 1 | 30.4 ila 30.5 | 58.2 ila 58.3 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.8 ila 99.1 | 130.5 ila 130.8 | 37.5 ila 37.7 |
| 1,001 | 1 | 32.3 | 1 | 120.3 ila 120.8 | 152.6 ila 153.0 | 59.3 ila 59.7 |
| 3,001 | 1 | 32.6 | 1 | 120.5 ila 120.8 | 153.1 ila 153.3 | 59.7 ila 60.0 |
| 5,001 | 1 | 32.6 | 1 | 120.5 ila 121.0 | 153.1 ila 153.5 | 59.7 ila 60.2 |
| 4 | 4 | 42.8 ila 43.0 | 4 | 98.7 ila 99.2 | 438.1 ila 438.8 | 139.7 ila 140.0 |
| 4,004 | 4 | 45.2 ila 45.3 | 4 | 111.8 ila 139.0 | 536.3 ila 572.9 | 236.5 ila 272.9 |
| 12,004 | 4 | 45.3 ila 45.4 | 4 | 121.1 ila 139.6 | 568.2 ila 578.8 | 268.2 ila 278.6 |
| 20,004 | 4 | 45.3 ila 46.0 | 4 | 121.5 ila 139.8 | 568.8 ila 587.4 | 268.8 ila 287.1 |

- **Sunucu 0.1.5'teki kadar bellek kaplar:** bir istemciyle 5,001 hazırlamadan sonra 32.6 ila 32.7
  MiB'a karşılık 32.6 MiB, dört istemciyle de 45.1 ila 45.5 MiB'a karşılık 45.2 ila 46.0 MiB.
- **Dört istemciyle bütün süreçler birlikte 527 ila 598 MiB'a karşılık 536 ila 593 MiB yer kaplar;**
  bu aralıklar 4,004 hazırlamadan itibaren her okumayı kapsar, tablonun göstermediği 8,004 ve 16,004
  hazırlamadan sonraki okumalar da buna dahildir. Aynı okumalarda tek bir analiz süreci 107 ila 140
  MiB'a karşılık 112 ila 140 MiB yer kapladı.

### 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması; sürüm başına bir çalıştırma, saat 20:47'de, `endurance`
ölçümünün hemen ardından.

| Okuma anı | 0.1.5, sunucu | 0.1.6, sunucu | 0.1.5, analiz süreci | 0.1.6, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.5 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.0 MiB | 76.0 MiB | 119.7 MiB | 123.1 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.4 MiB | 82.4 MiB | 132.6 MiB | 130.0 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.7 MiB | 82.7 MiB | 133.5 MiB | 130.3 MiB |

- **24 sayfa, sunucuda 0.1.5'teki kadar bellek kaplar.** Analiz süreci, her sayfanın ilk
  hazırlamasından sonra 3.4 MiB daha büyük, düzenlemelerden sonra ise 2.6 ila 3.2 MiB daha küçüktü.
  0.1.5 bölümü için yapılan çalıştırmada, çalışma kopyasında derlenen 0.1.5 ilk hazırlamalardan
  sonra 124.8 MiB kaplıyordu; dolayısıyla 0.1.5'in iki çalıştırması orada 5 MiB farklılaşır.

## 0.1.5

2026-11-30 tarihinde 16:55 ile 17:51 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ila 0.1.4 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. 0.1.5 bir
sayfanın bir forma yanıt vermesini sağlar (bkz. [`CHANGELOG.md`](CHANGELOG.md)). Form olmayan bir
isteğin izlediği yolda değişenler: sunucu sayfayı seçmeden önce metodu okur, analiz süreci bir sayfayı
hazırlarken ikinci bir giriş noktası olan `post` fonksiyonunu arar, yorumlayıcı da çağıracağı giriş
noktasını programda bulmak yerine hazır olarak alır. Burada ölçülen sayfaların hiçbiri `pub fn post`
içermez; bu yüzden bu sayılar, değişikliğin var olan sayfalara neye mal olduğunu gösterir.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,321,072 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.4, 1,291,176 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | tek bir aksama dışında sakin. `measure.py`, son dakikanın yük ortalaması 0.9'un üzerinde olmadığında bir çalıştırmayı başlatır ve diğer süreçlerin çok işlemci süresi kullandığı bir benchmark çalıştırmasını tekrarlar. Saat 17:00'de aynı makinede başka bir oturumun bir denetimi yaklaşık bir dakika çalıştı: 0.1.5 benchmark'ının ilk çalıştırması ile 0.1.4'ün ikinci çalıştırması tekrarlandı ve 0.1.5'in tutulan ilk çalıştırmasında diğer süreçler 0.19 işlemci kullandı. Diğer bütün çalıştırmalarda diğer süreçler 0.04 ila 0.09 işlemci kullandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface`,
`endurance` ve `pages` aşamalarıyla, yayımlanan kod üzerinde ölçüldü; bunun dışında kalan tek şey,
ilk tablonun altındaki, nasıl ölçüldüğünü kendisi söyleyen doğrudan karşılaştırmadır. Her tablo, üç
çalıştırmanın en düşük ve en yüksek değerini verir; bir sütun aksini söylemedikçe milisaniye
cinsinden. Bunun istisnaları, satır başına 15 başlatmayla `pause` aşamasının tablosu ve sürüm başına
tek çalıştırmayla 24 sayfalık tablodur. Hazırlanmış kütüphaneler, benchmark'ın ve `endurance`
ölçümünün her çalıştırmasından önce sayfa önbelleğinden atıldı. `written` ve `long` aşamaları 0.1.5
için çalıştırılmadı: sayfa önbelleğinin durumu 0.1.1 bölümünde, 100,000 hazırlama boyunca bellek ise
0.1.0 bölümündedir.

### 0.1.5'te istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.4 medyan | 0.1.4 p95 | 0.1.5 medyan | 0.1.5 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.627 ila 6.718 | 7.619 ila 10.982 | 6.663 ila 7.174 | 8.848 ila 11.072 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.822 ila 36.073 | 51.711 ila 52.613 | 34.977 ila 36.702 | 48.356 ila 52.414 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.141 ila 0.182 | 0.171 ila 0.222 | 0.165 ila 0.203 | 0.206 ila 0.260 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.333 ila 6.553 | 7.271 ila 9.852 | 6.341 ila 6.537 | 7.165 ila 9.387 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 8.009 ila 8.216 | 9.142 ila 12.083 | 8.072 ila 8.253 | 8.861 ila 10.970 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.224 ila 10.301 | 15.030 ila 15.730 | 10.208 ila 10.309 | 11.485 ila 13.720 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 36.486 ila 36.694 | 43.281 ila 45.304 | 36.346 ila 36.858 | 43.529 ila 44.003 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 25.299 ila 25.680 | 27.443 ila 38.900 | 25.381 ila 25.594 | 27.402 ila 33.158 |
| `fib(27)` isteği, yorumlanmış | 30 | 34.670 ila 35.070 | 35.970 ila 38.366 | 34.866 ila 36.683 | 36.243 ila 58.171 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.574 ila 0.596 | 0.586 ila 0.601 | 0.578 ila 0.601 | 0.587 ila 0.612 |
| Adım sınırının durdurduğu istek | 10 | 525.530 ila 531.504 | 537.357 ila 548.200 | 530.292 ila 555.426 | 536.948 ila 569.071 |

Sayılar ne söylüyor:

- **Düzenlemeden sonraki bir istek 0.1.4'teki kadar sürer:** 7 satırlık program için 6.33 ila 6.55
  ms'ye karşılık 6.34 ila 6.54 ms, 196 satır için 36.49 ila 36.69 ms'ye karşılık 36.35 ila 36.86 ms,
  modüllü sayfa için de 25.30 ila 25.68 ms'ye karşılık 25.38 ila 25.59 ms.
- **0.1.5'in bir çalıştırması, yalnızca hesap yapan her satırda daha yavaştı.** İkinci çalıştırma
  `fib(27)` için 36.68 ms, adım sınırına kadar 555.4 ms sürdü ve benchmark saniyede 174.2 milyon
  adım bildirdi; 0.1.5'in diğer iki çalıştırması ise 183.3 ve 182.9 milyon, 0.1.4'ün çalıştırmaları
  182.0 ila 184.3 milyon adım bildirmişti. O çalıştırma sırasında diğer süreçler 0.04 işlemci
  kullandı. Serinin hemen ardından, iki program yan yana başlatılıp dönüşümlü olarak sorularak iki
  kez 40 tur yapılan doğrudan bir karşılaştırma, ikisi için de aynı `fib(27)` süresini verdi:
  medyanlar 0.1.4 için 34.62 ve 34.40 ms'ye karşılık 0.1.5 için 34.51 ve 34.52 ms idi. Yorumlayıcı
  0.1.5'te, kendisine verilen giriş noktası dışında değişmedi. `CONTRIBUTING.md` içindeki açık
  işler, 0.1.1'den beri tek bir derlemenin ayrı çalıştırmalarının iki derleme arasındakinden daha
  fazla farklılaştığını kaydediyor.
- **7 satırlık programın değişmemiş bir isteği** 0.141 ila 0.182 ms'ye karşılık 0.165 ila 0.203 ms
  sürer. Aralıklar örtüşür. Doğrudan karşılaştırmada, Python'dan her istek için yeni bir bağlantıyla
  ölçülen medyanlar 0.422 ve 0.403 ms'ye karşılık 0.419 ve 0.413 ms idi.
- **Yeni bir sürecin ilk isteği** 34.82 ila 36.07 ms'ye karşılık 34.98 ila 36.70 ms sürer.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.4 medyan | 0.1.4 en düşük ve en yüksek | 0.1.5 medyan | 0.1.5 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 35.1 | 33.3 ila 1053.1 | 34.0 | 33.0 ila 49.3 |
| 0.2 saniye | 26.6 | 25.2 ila 30.4 | 26.3 | 25.3 ila 40.3 |
| 0.5 saniye | 26.6 | 25.2 ila 29.4 | 27.4 | 25.2 ila 40.8 |
| 1.0 saniye | 26.6 | 25.3 ila 42.5 | 26.6 | 25.0 ila 41.4 |

### 0.1.5'te sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.4 | İstek başına adım, 0.1.5 | 0.1.4 medyan | 0.1.5 medyan | 0.1.5 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.158 ila 0.177 | 0.140 ila 0.164 | 0.158 ila 0.224 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.228 ila 0.248 | 0.210 ila 0.255 | 0.265 ila 0.335 | 0.32 ila 0.34 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.314 ila 0.329 | 0.324 ila 0.330 | 0.467 ila 0.538 | 0.50 ila 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.369 ila 0.378 | 0.373 ila 0.402 | 0.416 ila 0.614 | 1.27 ila 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.366 ila 0.368 | 0.346 ila 0.373 | 0.423 ila 0.609 | 1.62 ila 1.64 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.448 ila 0.452 | 0.444 ila 0.458 | 0.483 ila 0.677 | 1.82 ila 1.93 |
| `system.rs` | 101 | 39,664 ila 39,824 | 39,755 ila 39,834 | 0.479 ila 0.563 | 0.478 ila 0.552 | 0.533 ila 0.591 | 1.25 ila 1.30 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.795 ila 0.826 | 0.817 ila 0.845 | 0.920 ila 1.013 | 4.45 ila 4.62 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.017 ila 1.026 | 1.023 ila 1.067 | 1.131 ila 1.213 | 5.25 ila 5.58 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.194 ila 3.248 | 3.168 ila 3.365 | 3.727 ila 4.521 | 26.30 ila 26.57 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.628 ila 9.224 | 8.402 ila 9.015 | 9.644 ila 10.387 | 83.25 ila 86.48 |

- **On bir program 0.1.4'teki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her program aynı
  sayıda adım yürütür. Tek istisna `system.rs` programıdır: hash'leri rastgele baytlardan başlayan
  bir `HashMap` doldurur, bu yüzden adım sayısı iki sürümde de istekten isteğe değişir.

### Aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister. Bu aşama
yalnızca yeni programı ölçer. 0.1.4'ün sayıları onun bölümündekilerdir; aynı gün saat 13:06'da,
yaklaşık dört saat önce ölçüldüler.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.296 ila 0.349 | 0.368 ila 0.377 | 0.761 ila 0.874 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.381 ila 0.395 | 0.399 ila 0.412 | 0.564 ila 0.770 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.403 ila 0.414 | 0.420 ila 0.433 | 0.552 ila 0.793 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.106 ila 0.108 | 0.112 ila 0.194 | 0.147 ila 0.269 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.548 ila 0.552 | 0.575 ila 0.606 | 1.143 ila 1.232 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.580 | 0.609 ila 0.613 | 1.214 ila 1.309 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.607 ila 0.611 | 0.634 ila 0.638 | 1.158 ila 1.241 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.282 ila 0.293 | 0.505 ila 0.538 | 0.617 ila 0.875 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 7.043 ila 7.141 | 7.816 ila 11.679 | 10.368 ila 131.280 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.355 ila 7.504 | 7.794 ila 8.823 | 11.015 ila 37.963 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.427 ila 7.471 | 7.917 ila 8.622 | 10.321 ila 23.509 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.681 ila 6.779 | 7.644 ila 10.121 | 10.591 ila 72.578 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 37.292 ila 37.622 | 42.958 ila 47.450 | 53.757 ila 62.141 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.425 ila 37.795 | 48.193 ila 50.585 | 55.525 ila 57.381 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.712 ila 37.957 | 44.717 ila 51.950 | 52.327 ila 70.860 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.197 ila 37.158 | 42.413 ila 45.246 | 53.580 ila 167.931 |

Sayılar ne söylüyor:

- **Küçük sayfanın bir değişikliği her yoldan 0.1.4'teki kadar sürer;** örneğin bir tarayıcının
  istediği biçimde 7.00 ila 7.06 ms'ye karşılık 7.04 ila 7.14 ms.
- **Büyük sayfanın bir değişikliği bir tarayıcının istediği biçimde, HTTP API'si üzerinden ve HTTP
  üzerinden MCP ile 0.2 ila 0.5 ms daha yüksek;** aralıkların sınırları karşılaştırıldığında: bir
  tarayıcının istediği biçimde 37.09 ila 37.17 ms'ye karşılık 37.29 ila 37.62 ms, HTTP üzerinden
  MCP ile de 37.38 ila 37.59 ms'ye karşılık 37.71 ila 37.96 ms. Standart girdi üzerinden MCP ile
  aralıklar örtüşür. İki sürümü dönüşümlü olarak ölçen benchmark, aynı program için hiçbir fark
  göstermez: 36.49 ila 36.69 ms'ye karşılık 36.35 ila 36.86 ms.
- **Küçük sayfanın değişmemiş bir çağrısı, arayüzün üç yolundan 0.002 ila 0.017 ms daha yüksek;**
  aralıkların sınırları karşılaştırıldığında: HTTP API'si üzerinden 0.377 ila 0.378 ms'ye karşılık
  0.381 ila 0.395 ms, HTTP üzerinden MCP ile 0.401 ila 0.403 ms'ye karşılık 0.403 ila 0.414 ms,
  standart girdi üzerinden MCP ile de 0.089 ila 0.106 ms'ye karşılık 0.106 ila 0.108 ms. Bir
  tarayıcının istediği biçimde küçük sayfa 0.291 ila 0.351 ms'ye karşılık 0.296 ila 0.349 ms sürer;
  büyük sayfa ise her yoldan 0.1.4'teki değerin en fazla 0.004 ms uzağındadır.

### 0.1.5'te ilk başlatma ve boyut

| Ölçüm | 0.1.4 | 0.1.5 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.67 ila 14.75 s | 14.53 ila 14.75 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 1,291,024 bayt, kurulduğu hâliyle 1,291,176 bayt | 1,321,072 bayt |
| temiz bir target dizininden `cargo build --release` | 6.12 s | 6.37 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 787,551 bayt | 787,551 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 33.8 ila 35.6 MiB | 35.7 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 33.8 ila 35.6 MiB | 35.7 MiB |

İlk başlatma eskisi kadar sürer ve hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde 2
daha büyük. Benchmark'ın 2,000 hazırlaması boyunca sunucu iki sürümde de büyümedi. 0.1.4'ün derleme
süresi, kendi bölümü için ölçülendir.

### Dört istemciyle ve meşgul bir makinede hazırlamalar

0.1.0 bölümündeki gibi, yok sayılan `endurance` testi: 196 satırlık bir programı (`abstractions.rs`)
tekrar tekrar düzenler ve ister; böylece her istek bir hazırlamadır. Üç kez çalıştı; her
çalıştırmadan önce kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında işlemci başına
bir sürecin, yani 32 sürecin sonsuz bir döngü çalıştırdığı anlamına gelir. 0.1.4'ün sayıları onun
bölümündekilerdir; aynı gün saat 13:09'da, yaklaşık dört saat önce ölçüldüler.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 78.228 ila 79.187 | 84.133 ila 97.614 | 99.558 ila 106.117 | 877.120 ila 903.681 |
| Hazırlama, bir istemci, sakin makine | 300 | 34.263 ila 34.810 | 36.335 ila 36.586 | 43.585 ila 46.641 | 51.424 ila 60.888 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 30.489 ila 30.987 | 36.125 ila 36.202 | 42.672 ila 45.058 | 53.816 ila 56.697 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 61.260 ila 77.515 | 102.069 ila 103.122 | 113.808 ila 116.065 | 127.613 ila 132.931 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 51.918 ila 64.012 | 102.221 ila 102.870 | 114.054 ila 117.254 | 127.160 ila 135.650 |

Sayılar ne söylüyor:

- **Hazırlamalar 0.1.4'teki kadar sürer:** bir istemciyle 36.2 ms'ye karşılık 36.3 ila 36.6 ms, dört
  istemciyle eskisi gibi 36.1 ila 36.2 ms, meşgul bir makinede ise 102 ila 104 ms'ye karşılık 102 ila
  103 ms.
- **Yeni bir analiz süreci bu programın ilk hazırlaması için 84 ila 98 ms'ye ihtiyaç duyar,** önceki
  85 ila 94 ms'ye karşılık.

### 0.1.5'te 25,005 hazırlama boyunca bellek

`endurance` ölçümünün aynı üç çalıştırması, her sürecin yerleşik boyutunu ve
`/proc/<pid>/smaps_rollup` içinden anonim belleğini okudu: bir istemciyle tek bir sayfanın 5,001
hazırlaması, sonra dört istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 | 1 | 30.3 ila 30.5 | 58.2 ila 58.4 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.7 ila 98.9 | 130.4 ila 130.7 | 37.5 ila 37.8 |
| 1,001 | 1 | 32.3 ila 32.4 | 1 | 120.0 ila 120.2 | 152.4 ila 152.6 | 59.2 ila 59.3 |
| 3,001 | 1 | 32.6 ila 32.7 | 1 | 120.1 ila 120.5 | 152.8 ila 153.2 | 59.6 ila 59.9 |
| 5,001 | 1 | 32.6 ila 32.7 | 1 | 120.1 ila 120.5 | 152.8 ila 153.2 | 59.5 ila 59.9 |
| 4 | 4 | 42.1 ila 42.9 | 4 | 98.8 ila 99.2 | 438.0 ila 438.5 | 139.1 ila 139.9 |
| 4,004 | 4 | 45.1 ila 45.3 | 4 | 106.7 ila 139.2 | 526.9 ila 560.7 | 227.1 ila 260.9 |
| 12,004 | 4 | 45.1 ila 45.5 | 4 | 119.4 ila 139.6 | 559.7 ila 582.0 | 259.9 ila 282.1 |
| 20,004 | 4 | 45.1 ila 45.5 | 4 | 124.4 ila 139.7 | 564.2 ila 592.7 | 264.3 ila 292.7 |

Sayılar ne söylüyor:

- **Sunucu 0.1.4'teki kadar bellek kaplar:** bir istemciyle 5,001 hazırlamadan sonra 32.6 MiB'a
  karşılık 32.6 ila 32.7 MiB, dört istemciyle de 45.2 ila 45.9 MiB'a karşılık 45.1 ila 45.5 MiB.
- **Dört istemciyle bütün süreçler birlikte 517 ila 574 MiB'a karşılık 527 ila 598 MiB yer kaplar;**
  bu aralıklar 4,004 hazırlamadan itibaren her okumayı kapsar, tablonun göstermediği 8,004 ve 16,004
  hazırlamadan sonraki okumalar da buna dahildir. Aralıklar örtüşür; 0.1.5 ise 24 MiB daha yükseğe
  çıkar. Aynı okumalarda tek bir analiz süreci 0.1.4'teki 112 ila 140 MiB'a karşılık 107 ila 140 MiB yer kapladı: en
  yüksek değer aynıdır, ama 0.1.5'te aynı okumada dört süreçten ona yakın olanların sayısı daha
  fazlaydı. Bu süreçlerin form içermeyen bir sayfa için kodu, `post` araması dışında değişmedi.

### 24 sayfayla bellek

0.1.4 bölümündeki gibi `pages` aşaması; sürüm başına bir çalıştırma, saat 17:51'de, `endurance`
ölçümünün hemen ardından.

| Okuma anı | 0.1.4, sunucu | 0.1.5, sunucu | 0.1.4, analiz süreci | 0.1.5, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.3 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.3 MiB | 76.0 MiB | 125.3 MiB | 124.8 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 82.6 MiB | 82.4 MiB | 132.4 MiB | 132.3 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 82.9 MiB | 82.7 MiB | 133.1 MiB | 133.3 MiB |

- **24 sayfa, sunucuda da analiz sürecinde de 0.1.4'teki kadar bellek kaplar.** 0.1.4'ün sunucusu,
  kendi bölümü için yapılan çalıştırmadakiyle en fazla 0.1 MiB farkla aynı belleği kapladı.

## 0.1.4

2026-11-30 tarihinde 12:50 ile 13:39 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ila 0.1.3 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. 0.1.4 bir
hazırlamanın izlediği yolu değiştirir (bkz. [`CHANGELOG.md`](CHANGELOG.md)): analiz süreci bir
sayfanın saklanan kütüphane fonksiyonlarını sunucuya bir kez, sonrasında ise yalnızca kendi
eklediklerini gönderir; bir sayfa da, fonksiyonlarını saklayan analiz süreci boştaysa her zaman ona
gider. Yorumlayıcı bir fonksiyonu artık bir değil iki listede arar.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,291,024 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.3, 1,254,872 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. `measure.py`, son dakikanın yük ortalaması 0.9'un üzerinde olmadığında bir çalıştırmayı başlatır. Diğer süreçler çalıştırmalar sırasında 0.02 ila 0.03 işlemci kullandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface`,
`endurance` ve `pages` aşamalarıyla, yayımlanan kod üzerinde ölçüldü; bunun dışında kalan tek şey,
ilk tablonun altındaki, nasıl ölçüldüğünü kendisi söyleyen ilk istek karşılaştırmasıdır. Her tablo,
üç çalıştırmanın en düşük ve en yüksek değerini verir; bir sütun aksini söylemedikçe milisaniye
cinsinden. Bunun istisnaları, satır başına 15 başlatmayla `pause` aşamasının tablosu ve sürüm başına
tek çalıştırmayla 24 sayfalık tablodur. Hazırlanmış kütüphaneler, benchmark'ın ve `endurance`
ölçümünün her çalıştırmasından önce
sayfa önbelleğinden atıldı. `written` ve `long` aşamaları 0.1.4 için çalıştırılmadı: sayfa
önbelleğinin durumu 0.1.1 bölümünde, 100,000 hazırlama boyunca bellek ise 0.1.0 bölümündedir.

### 0.1.4'te istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.3 medyan | 0.1.3 p95 | 0.1.4 medyan | 0.1.4 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.597 ila 6.706 | 7.174 ila 7.535 | 6.583 ila 6.926 | 7.812 ila 10.042 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.405 ila 35.239 | 48.870 ila 50.916 | 34.813 ila 36.151 | 50.482 ila 54.412 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.141 ila 0.178 | 0.177 ila 0.229 | 0.141 ila 0.189 | 0.176 ila 0.220 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 10.042 ila 10.171 | 11.168 ila 11.474 | 6.334 ila 6.566 | 7.323 ila 9.229 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 11.601 ila 11.997 | 12.385 ila 13.218 | 7.985 ila 8.222 | 9.234 ila 11.304 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.218 ila 10.282 | 11.728 ila 14.100 | 10.147 ila 10.341 | 11.763 ila 13.386 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 40.894 ila 41.277 | 46.869 ila 47.417 | 36.134 ila 36.404 | 42.132 ila 42.520 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 28.875 ila 29.298 | 30.379 ila 31.236 | 25.089 ila 25.211 | 26.641 ila 26.966 |
| `fib(27)` isteği, yorumlanmış | 30 | 34.136 ila 34.728 | 35.615 ila 44.645 | 34.212 ila 34.974 | 35.418 ila 43.102 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.525 ila 0.567 | 0.537 ila 0.576 | 0.537 ila 0.545 | 0.547 ila 0.553 |
| Adım sınırının durdurduğu istek | 10 | 509.138 ila 528.476 | 529.812 ila 560.361 | 524.708 ila 526.547 | 537.160 ila 553.659 |

Sayılar ne söylüyor:

- **Düzenlemeden sonraki bir istek 3.4 ila 5.2 ms daha kısa sürer:** 7 satırlık program için 10.04
  ila 10.17 ms'ye karşılık 6.33 ila 6.57 ms, 59 satır için 11.60 ila 12.00 ms'ye karşılık 7.99 ila
  8.22 ms, 196 satır için 40.89 ila 41.28 ms'ye karşılık 36.13 ila 36.40 ms, modüllü sayfa için de
  28.88 ila 29.30 ms'ye karşılık 25.09 ila 25.21 ms. En küçük sayfa için bu, üçte bir daha az
  demektir. 0.1.3 bölümü, bir hazırlamanın taşıdığı saklanan her kütüphane fonksiyonu için yaklaşık
  0.004 ms ölçmüştü; bunların 973'ü 3.9 ms eder.
- **Tanılama mesajıyla verilen yanıt eskisi kadar sürer:** 10.22 ila 10.28 ms'ye karşılık 10.15 ila
  10.34 ms. Bu yanıtla hiçbir program gönderilmez.
- **Yorumlayıcı 0.1.3'teki kadar hızlıdır.** `fib(27)`, 34.14 ila 34.73 ms'ye karşılık 34.21 ila
  34.97 ms sürer; benchmark saniyede 183.9 ila 187.0 milyona karşılık 182.5 ila 186.8 milyon adım
  bildirir; adım sınırının durdurduğu bir istek de 509.1 ila 528.5 ms'ye karşılık 524.7 ila 526.5 ms
  sürer. Aralıklar örtüşür.
- **Yeni bir sürecin ilk isteği** bu tabloda 34.41 ila 35.24 ms'ye karşılık 34.81 ila 36.15 ms sürer.
  Onun ilk hazırlaması, eskisi gibi, saklanan her fonksiyonu gönderir. Ardından yapılan doğrudan bir
  karşılaştırma her programı dönüşümlü olarak 100'er kez başlattı ve bunu üç kez tekrarladı;
  `examples/calculator.rs` ile, istek de adres yazdırılır yazdırılmaz gönderilerek. Medyanlar 0.1.3
  için 34.30, 34.24 ve 34.16 ms'ye karşılık 0.1.4 için 34.19, 34.30 ve 34.18 ms idi. Hiçbir fark
  yok.
- **7 satırlık programın değişmemiş bir isteği** 0.141 ila 0.178 ms'ye karşılık 0.141 ila 0.189 ms
  sürer.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.3 medyan | 0.1.3 en düşük ve en yüksek | 0.1.4 medyan | 0.1.4 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 34.8 | 33.3 ila 833.3 | 35.5 | 34.0 ila 52.1 |
| 0.2 saniye | 26.5 | 25.4 ila 28.2 | 26.7 | 25.7 ila 40.5 |
| 0.5 saniye | 26.9 | 26.0 ila 41.8 | 26.8 | 26.1 ila 27.7 |
| 1.0 saniye | 27.3 | 26.2 ila 43.2 | 26.8 | 26.1 ila 28.7 |

### 0.1.4'te sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.3 | İstek başına adım, 0.1.4 | 0.1.3 medyan | 0.1.4 medyan | 0.1.4 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 447 | 447 | 0.142 ila 0.165 | 0.144 ila 0.180 | 0.169 ila 0.213 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.208 ila 0.229 | 0.213 ila 0.261 | 0.257 ila 0.319 | 0.32 ila 0.34 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,957 | 9,957 | 0.304 ila 0.316 | 0.301 ila 0.318 | 0.337 ila 0.530 | 0.49 ila 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 ila 0.383 | 0.372 ila 0.421 | 0.450 ila 0.627 | 1.25 ila 1.32 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.361 ila 0.369 | 0.368 ila 0.411 | 0.454 ila 0.601 | 1.56 ila 1.66 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 ila 0.511 | 0.451 ila 0.523 | 0.514 ila 0.564 | 1.78 ila 1.87 |
| `system.rs` | 101 | 39,692 ila 39,962 | 39,725 ila 40,045 | 0.475 ila 0.496 | 0.477 ila 0.509 | 0.528 ila 0.583 | 1.26 ila 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.813 ila 0.822 | 0.798 ila 0.849 | 0.905 ila 0.982 | 4.53 ila 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.020 ila 1.028 | 1.024 ila 1.049 | 1.149 ila 1.191 | 5.09 ila 5.48 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.234 ila 3.286 | 3.215 ila 3.284 | 4.266 ila 4.325 | 24.51 ila 26.19 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.580 ila 8.692 | 8.476 ila 8.990 | 9.849 ila 10.158 | 79.23 ila 87.20 |

- **On bir programın hepsi 0.1.3'teki kadar hızlı yanıt verir.** Aralıkları örtüşür ve her program
  aynı sayıda adım yürütür. Tek istisna `system.rs` programıdır: hash'leri rastgele baytlardan
  başlayan bir `HashMap` doldurur, bu yüzden adım sayısı iki sürümde de istekten isteğe değişir.

### Aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister. Bu aşama
yalnızca yeni programı ölçer. 0.1.3'ün sayıları onun bölümündekilerdir; bir önceki akşam, makinenin
aynı başlatılışından sonra ölçüldüler.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.291 ila 0.351 | 0.364 ila 0.394 | 0.730 ila 0.928 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.377 ila 0.378 | 0.393 ila 0.395 | 0.531 ila 0.576 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.401 ila 0.403 | 0.417 ila 0.421 | 0.558 ila 0.648 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.089 ila 0.106 | 0.095 ila 0.113 | 0.127 ila 0.176 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.549 ila 0.551 | 0.575 ila 0.584 | 1.037 ila 1.232 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.577 ila 0.578 | 0.602 ila 0.611 | 1.133 ila 1.177 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.608 ila 0.609 | 0.633 ila 0.637 | 1.092 ila 1.215 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.279 ila 0.292 | 0.291 ila 0.538 | 0.455 ila 0.656 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 7.002 ila 7.055 | 7.586 ila 8.468 | 10.313 ila 21.189 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 7.336 ila 7.388 | 7.780 ila 8.055 | 10.731 ila 11.196 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 7.431 ila 7.478 | 8.257 ila 8.829 | 10.562 ila 54.539 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 6.668 ila 6.693 | 7.252 ila 7.869 | 10.572 ila 35.866 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 37.091 ila 37.168 | 43.678 ila 46.200 | 54.388 ila 59.272 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 37.211 ila 37.574 | 45.026 ila 50.365 | 51.474 ila 54.849 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 37.380 ila 37.586 | 48.057 ila 49.165 | 51.682 ila 58.481 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 36.456 ila 37.022 | 42.107 ila 44.128 | 48.312 ila 57.870 |

Sayılar ne söylüyor:

- **Bir değişiklik her yoldan 3.0 ila 5.4 ms daha kısa sürer:** bir tarayıcının istediği biçimde
  küçük sayfa için 10.33 ila 10.71 ms'ye karşılık 7.00 ila 7.06 ms, büyük sayfa için 41.70 ila 41.98
  ms'ye karşılık 37.09 ila 37.17 ms. Farkın en küçüğü standart girdi üzerinden MCP ile küçük sayfada
  görülür, 3.0 ila 3.4 ms; en büyüğü aynı yoldan büyük sayfada, 5.4 ms'ye kadar.
- **Değişmemiş bir çağrı aşağı yukarı 0.1.3'teki kadar sürer:** HTTP API'si üzerinden küçük sayfa
  eskisi gibi 0.377 ila 0.378 ms. Büyük sayfada medyanlar dört yolun üçünde 0.002 ila 0.005 ms daha
  yüksek; örneğin HTTP API'si üzerinden 0.574 ila 0.576 ms'ye karşılık 0.577 ila 0.578 ms. İki sürüm
  iki farklı günde ölçüldü.

### 0.1.4'te ilk başlatma ve boyut

| Ölçüm | 0.1.3 | 0.1.4 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.51 ila 14.63 s | 14.16 ila 14.66 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 1,254,856 bayt, kurulduğu hâliyle 1,254,872 bayt | 1,291,024 bayt |
| temiz bir target dizininden `cargo build --release` | 5.84 s | 6.12 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 787,733 bayt | 787,551 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 36.0 ila 38.0 MiB | 33.9 ila 35.7 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 36.0 ila 38.0 MiB | 33.9 ila 35.7 MiB |

İlk başlatma eskisi kadar sürer. Çalıştırılabilir dosya yüzde 3 daha büyük; 0.1.3'ün derleme süresi,
kendi bölümü için ölçülendir. Benchmark'ta sunucu 2.1 ila 2.4 MiB daha az yer kaplar ve 2,000
hazırlama boyunca iki sürümde de büyümedi.

### Dört istemciyle ve meşgul bir makinede hazırlamalar

0.1.0 bölümündeki gibi, yok sayılan `endurance` testi: 196 satırlık bir programı (`abstractions.rs`)
tekrar tekrar düzenler ve ister; böylece her istek bir hazırlamadır. Üç kez çalıştı; her
çalıştırmadan önce kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında işlemci başına
bir sürecin, yani 32 sürecin sonsuz bir döngü çalıştırdığı anlamına gelir. 0.1.3'ün sayıları onun
bölümündekilerdir.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 78.198 ila 78.687 | 85.496 ila 94.477 | 103.671 ila 105.657 | 849.806 ila 914.037 |
| Hazırlama, bir istemci, sakin makine | 300 | 32.580 ila 34.827 | 36.206 ila 36.237 | 42.266 ila 43.177 | 50.059 ila 50.944 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 30.364 ila 31.093 | 36.098 ila 36.183 | 42.129 ila 42.994 | 53.530 ila 55.050 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 54.379 ila 67.119 | 102.102 ila 104.030 | 113.748 ila 114.840 | 124.003 ila 132.979 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 53.320 ila 54.439 | 102.048 ila 102.342 | 114.679 ila 115.688 | 131.573 ila 137.088 |

Sayılar ne söylüyor:

- **Hazırlamalar 0.1.3'tekinden yüzde 9 ila 14 daha kısa sürer:** bir istemciyle 40.8 ila 41.5 ms'ye
  karşılık 36.2 ms, dört istemciyle 41.8 ila 42.0 ms'ye karşılık 36.1 ila 36.2 ms, meşgul bir
  makinede ise 114 ila 116 ms'ye karşılık 102 ila 104 ms.
- **Yeni bir analiz süreci bu programın ilk hazırlaması için 85 ila 94 ms'ye ihtiyaç duyar,** önceki
  87 ila 97 ms'ye karşılık.
- **Meşgul bir makinedeki en yavaş hazırlama 137 ms, hepsinin en yavaşı 0.91 saniye sürdü.** Bu
  sonuncusu, bir çalıştırmanın ilk hazırlamasıdır; o sırada kütüphane sayfa önbelleğinde değildir ve
  diskten okunur.

### 0.1.4'te 25,005 hazırlama boyunca bellek

`endurance` ölçümünün aynı üç çalıştırması, her sürecin yerleşik boyutunu ve
`/proc/<pid>/smaps_rollup` içinden anonim belleğini okudu: bir istemciyle tek bir sayfanın 5,001
hazırlaması, sonra dört istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 ila 27.8 | 1 | 30.5 | 58.2 ila 58.3 | 12.7 |
| 1 | 1 | 31.6 ila 31.7 | 1 | 98.7 ila 98.8 | 130.4 ila 130.5 | 37.4 ila 37.5 |
| 1,001 | 1 | 32.2 ila 32.3 | 1 | 120.0 ila 120.9 | 152.3 ila 153.2 | 59.0 ila 59.9 |
| 3,001 | 1 | 32.6 | 1 | 120.1 ila 121.0 | 152.7 ila 153.6 | 59.3 ila 60.2 |
| 5,001 | 1 | 32.6 | 1 | 120.1 ila 121.0 | 152.7 ila 153.6 | 59.4 ila 60.2 |
| 4 | 4 | 42.8 ila 42.9 | 4 | 98.4 ila 99.0 | 437.7 ila 438.7 | 139.1 ila 139.9 |
| 4,004 | 4 | 45.2 ila 45.3 | 4 | 112.4 ila 137.8 | 516.5 ila 544.0 | 216.4 ila 244.3 |
| 12,004 | 4 | 45.2 ila 45.9 | 4 | 112.6 ila 135.6 | 535.6 ila 554.0 | 235.5 ila 253.8 |
| 20,004 | 4 | 45.2 ila 45.9 | 4 | 116.0 ila 139.2 | 544.9 ila 563.4 | 245.1 ila 263.1 |

Sayılar ne söylüyor:

- **İlk istekten önce sunucu ve analiz süreci birlikte 58 MiB yer kaplar,** 0.1.3'teki gibi.
- **Bir istemciyle sunucu 5,001 hazırlamadan sonra 36.0 MiB'a karşılık 32.6 MiB yer kaplar;** analiz
  süreci ise 121 ila 124 MiB'a karşılık 120 ila 121 MiB.
- **Dört istemciyle sunucu 45 ila 46 MiB yer kaplar; 0.1.3'te bu 51 ila 57 MiB idi.** Bütün süreçler
  birlikte 616 ila 674 MiB'a karşılık 517 ila 574 MiB yer kaplar. 0.1.3 bölümündeki gibi bu aralıklar
  4,004 hazırlamadan itibaren her okumayı kapsar; tablonun göstermediği 8,004 ve 16,004 hazırlamadan
  sonraki okumalar da buna dahildir. Sunucu artık bir sayfanın saklanan fonksiyonlarını her
  hazırlamada yeniden okumuyor.

### 24 sayfayla bellek

0.1.0 bölümündeki gibi `pages` aşaması: test programlarının dokuzundan oluşturulmuş 24 sayfalık bir
klasör; her sayfa bir kez istendi, sonra iki kez düzenlendi ve her sayfadan sonra analiz sürecinin ve
sunucunun anonim belleği okundu. Sürüm başına bir çalıştırma, saat 13:38'de.

| Okuma anı | 0.1.3, sunucu | 0.1.4, sunucu | 0.1.3, analiz süreci | 0.1.4, analiz süreci |
| --- | ---: | ---: | ---: | ---: |
| ilk sayfadan sonra | 7.1 MiB | 7.1 MiB | 26.8 MiB | 26.8 MiB |
| 24 sayfa, her birinin ilk hazırlamasından sonra | 76.2 MiB | 76.3 MiB | 125.7 MiB | 114.7 MiB |
| her sayfanın ilk düzenlenmesinden sonra | 84.0 MiB | 82.6 MiB | 132.9 MiB | 133.7 MiB |
| her sayfanın ikinci düzenlenmesinden sonra | 85.5 MiB | 82.9 MiB | 133.6 MiB | 134.4 MiB |

- **24 sayfa sunucuda eskisi kadar bellek kaplar,** her biri için yaklaşık 3 MiB. Her sayfanın ilk
  hazırlaması hâlâ saklanan bütün fonksiyonları gönderir ve sunucu bunların bir kopyasını her sayfa
  için tutar, çünkü analiz süreci her sayfanın fonksiyonlarını ayrı tutar. Sonraki düzenlemeler daha
  az ekler: her sayfanın iki düzenlemesi boyunca 9.3 MiB'a karşılık 6.6 MiB.
- **Tek bir kopyayı bir analiz sürecinin sayfaları arasında paylaştırmak** sayfa başına 3 MiB'ı aşağı
  çekerdi. Bu, açık işlerin arasındadır.

## 0.1.3

2026-11-29 tarihinde 20:04 ile 20:59 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ile 0.1.2 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. 0.1.3
yorumlayıcıyı düzeltir (bkz. [`CHANGELOG.md`](CHANGELOG.md)). Bir isteğin yolu üzerinde değişenler:
yorumlayıcı `run` öncesinde, kütüphanenin runtime'ının ana thread'i not etmek için çağırdığını,
`run` sonrasında da onun temizliğini çağırır; ikisi birlikte 439 adımdır. Bir fonksiyon, çerçevesi
kendi değerleri için hizalanmış olarak çağrılır ve bir işaretçi üzerinden yapılan bir çağrı
argümanlarının sayısını karşılaştırır. Bir sayfanın hazırlanmasında değişenler: her doğrudan çağrı,
çağırdığı fonksiyonla karşılaştırılır ve 924 yerine 973 çevrilmiş kütüphane fonksiyonu saklanır,
çünkü bir sayfanın çevresinde çalışan fonksiyonlar bunların arasındadır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,254,856 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.2, 1,213,952 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. `measure.py`, son dakikanın yük ortalaması 0.9'un üzerinde olmadığında bir çalıştırmayı başlatır. Diğer süreçler çalıştırmalar sırasında 0.02 ila 0.05 işlemci kullandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface` ve
`endurance` aşamalarıyla, yayımlanan kod üzerinde ölçüldü; bunun dışında kalanlar, ilk tablonun
altındaki, nasıl ölçüldüğünü kendisi söyleyen, saklanan kütüphane fonksiyonlarının tek karşılaştırması
ve sondaki ilk seridir. Her tablo, üç çalıştırmanın en düşük ve en yüksek değerini verir; bir sütun
aksini söylemedikçe milisaniye cinsinden. Hazırlanmış kütüphaneler, benchmark'ın ve `endurance`
ölçümünün her çalıştırmasından önce sayfa önbelleğinden atıldı. `written`, `pages` ve `long`
aşamaları 0.1.3 için çalıştırılmadı: sayfa önbelleğinin durumu 0.1.1 bölümünde, 24 sayfayla ve
100,000 hazırlama boyunca bellek ise 0.1.0 bölümündedir.

### 0.1.3'te istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.2 medyan | 0.1.2 p95 | 0.1.3 medyan | 0.1.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.599 ila 6.740 | 7.265 ila 7.744 | 6.589 ila 6.656 | 7.124 ila 10.048 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 33.520 ila 34.345 | 49.916 ila 50.994 | 34.589 ila 34.883 | 51.127 ila 51.900 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.144 ila 0.161 | 0.185 ila 0.212 | 0.155 ila 0.177 | 0.187 ila 0.228 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 9.681 ila 9.886 | 10.325 ila 17.139 | 9.975 ila 10.071 | 10.898 ila 11.370 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 11.317 ila 11.620 | 12.517 ila 19.381 | 11.708 ila 11.991 | 12.633 ila 13.255 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.249 ila 10.332 | 14.295 ila 17.875 | 10.288 ila 10.387 | 11.726 ila 15.085 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 40.398 ila 40.799 | 45.177 ila 47.377 | 41.153 ila 41.209 | 46.390 ila 47.120 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 28.528 ila 28.762 | 30.205 ila 30.719 | 29.049 ila 29.600 | 30.460 ila 31.862 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.358 ila 33.444 | 34.673 ila 48.406 | 33.186 ila 33.834 | 35.062 ila 41.851 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.524 ila 0.565 | 0.544 ila 0.578 | 0.501 ila 0.571 | 0.512 ila 0.578 |
| Adım sınırının durdurduğu istek | 10 | 511.849 ila 515.973 | 520.269 ila 532.361 | 519.938 ila 525.301 | 525.236 ila 539.782 |

Sayılar ne söylüyor:

- **Yorumlayıcı 0.1.2'deki kadar hızlıdır.** `fib(27)`, 33.36 ila 33.44 ms'ye karşılık 33.19 ila
  33.83 ms sürer; benchmark da 0.1.3 için saniyede 188.7 ila 192.6 milyon, 0.1.2 için 191.0 ila
  191.4 milyon adım bildirir.
- **Düzenlemeden sonraki bir istek 0.1 ila 1.1 ms daha uzun sürer:** 7 satırlık program için 9.68 ila
  9.89 ms'ye karşılık 9.98 ila 10.07 ms, 59 satır için 11.32 ila 11.62 ms'ye karşılık 11.71 ila
  11.99 ms, 196 satır için 40.40 ila 40.80 ms'ye karşılık 41.15 ila 41.21 ms, modüllü sayfa için de
  28.53 ila 28.76 ms'ye karşılık 29.05 ila 29.60 ms. Yalnızca tanılama mesajıyla verilen yanıt
  eskisi kadar sürer: 10.25 ila 10.33 ms'ye karşılık 10.29 ila 10.39 ms.
- **Nedeni, saklanan kütüphane fonksiyonlarının sayısıdır.** Hazırlanmış bir sayfa her hazırlamada
  bunların hepsini analiz sürecinden sunucuya taşır ve 0.1.2 baştan 924 fonksiyon saklarken 0.1.3
  baştan 973 fonksiyon saklar: bir sayfanın çevresinde çalışan fonksiyonlar 49 fazladır. Onları
  önbellek klasöründe tutan dosya 716,455 bayta karşılık 787,733 bayttır. Seriden sonra yapılan
  doğrudan bir karşılaştırma bunu doğruladı: küçük bir istemci, bir sunucunun tek sayfası olan 7
  satırlık programı değer başına 300 kez, art arda üç değer için, sürüm başına iki kez düzenledi;
  öncesinde kütüphane dosyaları baştan sona okunmuştu. Sonra sayfa bir kez 196 satırlık programla
  değiştirildi; bu, analiz sürecinin 242 fonksiyon daha saklamasına yol açar. Ardından 7 satırlık
  program yeniden düzenlendi. 0.1.2'de bir hazırlama öncesinde 8.8 ila 9.2 ms, sonrasında 9.8 ila
  10.0 ms sürdü; 0.1.3'te öncesinde 8.9 ila 9.5 ms, sonrasında 10.1 ila 10.6 ms. Bu, iki sürümde de
  242 fonksiyon için 0.7 ila 1.2 ms, yani her biri için yaklaşık 0.004 ms, 0.1.3'ün eklediği 49
  fonksiyon için de 0.2 ms eder. Bu, küçük sayfaların ne kadar daha uzun sürdüğünü açıklar. 196
  satırlık program ve modüllü sayfa 0.3 ila 1.1 ms daha uzun sürer; 0.2 ms'yi aşan kısım için bir
  neden saptanmadı. Saklanan fonksiyonları her seferinde değil bir kez göndermek artık açık işlerin
  ilk maddesidir.
- **Yeni bir sürecin ilk isteği 0.2 ila 1.4 ms daha uzun sürer,** aynı nedenle: 33.52 ila 34.35
  ms'ye karşılık 34.59 ila 34.88 ms.
- **Adım sınırının durdurduğu bir istek 512 ila 516 ms'ye karşılık 520 ila 525 ms sürer.** Bu, aynı
  100,000,000 adım için yüzde 1 ila 3 daha fazladır; `fib(27)` ise hiçbir fark göstermez. Nedeni
  saptanmadı.
- **7 satırlık programın değişmemiş bir isteği** 0.144 ila 0.161 ms'ye karşılık 0.155 ila 0.177 ms
  sürer. Aralıklar örtüşür. Aşağıdaki dört yol tablosu aynısını daha az saçılımla ölçer.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.2 medyan | 0.1.2 en düşük ve en yüksek | 0.1.3 medyan | 0.1.3 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 33.8 | 33.0 ila 943.7 | 34.6 | 33.6 ila 46.6 |
| 0.2 saniye | 26.2 | 24.4 ila 39.6 | 26.0 | 25.3 ila 28.5 |
| 0.5 saniye | 26.6 | 25.6 ila 40.7 | 27.8 | 26.0 ila 43.0 |
| 1.0 saniye | 26.3 | 25.4 ila 41.7 | 27.0 | 25.0 ila 42.2 |

- **Bir beklemeden sonra ilk istek 26.2 ila 26.6 ms'ye karşılık 26.0 ila 27.8 ms sürer;** bu, 0.2 ms
  daha az ile 1.2 ms daha fazla arasındadır.

### 0.1.3'te sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.2 | İstek başına adım, 0.1.3 | 0.1.2 medyan | 0.1.3 medyan | 0.1.3 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 8 | 447 | 0.136 ila 0.140 | 0.149 ila 0.191 | 0.185 ila 0.228 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,980 | 0.222 ila 0.245 | 0.213 ila 0.223 | 0.317 ila 0.329 | 0.32 ila 0.34 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,518 | 9,957 | 0.308 ila 0.322 | 0.303 ila 0.322 | 0.354 ila 0.458 | 0.50 ila 0.52 |
| `abstractions.rs` | 196 | 25,233 | 25,672 | 0.359 ila 0.408 | 0.372 ila 0.377 | 0.612 ila 0.621 | 1.31 ila 1.38 |
| `shapes.rs` | 169 | 26,086 | 26,525 | 0.359 ila 0.392 | 0.348 ila 0.395 | 0.400 ila 0.562 | 1.66 ila 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,693 | 0.433 ila 0.480 | 0.480 ila 0.488 | 0.527 ila 0.593 | 1.80 ila 1.91 |
| `system.rs` | 101 | 39,225 ila 39,332 | 39,743 ila 39,862 | 0.466 ila 0.483 | 0.479 ila 0.481 | 0.514 ila 0.522 | 1.24 ila 1.30 |
| `details.rs` | 212 | 82,898 | 83,337 | 0.787 ila 0.800 | 0.782 ila 0.842 | 0.868 ila 0.986 | 4.28 ila 4.55 |
| `collections.rs` | 127 | 130,466 | 130,905 | 0.997 ila 1.040 | 1.011 ila 1.022 | 1.065 ila 1.170 | 5.13 ila 5.57 |
| `math.rs` | 189 | 392,109 | 392,548 | 3.243 ila 3.263 | 3.241 ila 3.255 | 3.440 ila 4.281 | 25.80 ila 26.07 |
| `integers.rs` | 214 | 1,148,522 | 1,148,961 | 8.464 ila 8.515 | 8.463 ila 8.587 | 9.511 ila 9.966 | 77.69 ila 88.63 |

Sayılar ne söylüyor:

- **Her program 439 adım daha fazla yürütür:** kütüphanenin `run` öncesindeki ve sonrasındaki
  adımları. En küçük sayfa için bu, 8 yerine 447 adım demektir.
- **En küçük sayfa 0.136 ila 0.140 ms'ye karşılık 0.149 ila 0.191 ms sürer.** Üç çalıştırması 0.149,
  0.191 ve 0.178 ms verdi. Sonraki tablo 439 adımın bedelini daha az saçılımla verir.
- **On bir programın onu 0.1.2'deki kadar hızlı yanıt verir.** Aralıkları örtüşür ya da `numbers.rs`
  aralıklarının yaptığı gibi birbirine değer.

### Aynı çağrı dört yoldan

0.1.2 bölümündeki gibi `interface` aşaması: iki sayfalık bir klasör üzerinde `--api` ile bir sunucu
ve `rusterpret mcp` ile bir sunucu; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır ve Python ile yazılmış bir istemci onları dört yoldan ister.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.298 ila 0.350 | 0.365 ila 0.402 | 0.649 ila 0.915 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.377 ila 0.378 | 0.392 ila 0.395 | 0.646 ila 0.746 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.403 ila 0.404 | 0.425 ila 0.436 | 0.575 ila 0.658 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.090 ila 0.109 | 0.096 ila 0.228 | 0.133 ila 0.274 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.546 ila 0.548 | 0.591 ila 0.596 | 0.945 ila 1.152 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.574 ila 0.576 | 0.596 ila 0.598 | 1.173 ila 1.217 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.603 ila 0.606 | 0.628 ila 0.634 | 1.066 ila 1.457 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.279 ila 0.293 | 0.300 ila 0.547 | 0.374 ila 0.639 |

Bir değişiklikten sonraki ilk istek:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 10.326 ila 10.708 | 11.998 ila 12.478 | 14.363 ila 20.668 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 10.659 ila 10.783 | 12.026 ila 13.408 | 23.635 ila 26.055 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 10.654 ila 10.708 | 11.752 ila 12.791 | 14.751 ila 16.103 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 9.691 ila 10.052 | 11.706 ila 12.649 | 24.510 ila 40.040 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 41.703 ila 41.979 | 48.130 ila 50.249 | 55.241 ila 59.428 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 41.830 ila 42.117 | 53.665 ila 54.784 | 58.252 ila 65.006 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 41.776 ila 41.931 | 48.416 ila 54.497 | 57.762 ila 64.813 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 40.736 ila 41.818 | 44.452 ila 46.685 | 53.456 ila 58.950 |

Sayılar ne söylüyor:

- **Değişmemiş bir çağrı, her yoldan, 0.1.2'dekinden 0.006 ila 0.021 ms daha uzun sürer.** HTTP
  API'si üzerinden küçük sayfa 0.370 ila 0.371 ms'ye karşılık 0.377 ila 0.378 ms, büyük sayfa ise
  0.558 ila 0.562 ms'ye karşılık 0.574 ila 0.576 ms sürer. Hiçbir bağlantının açılmadığı standart
  girdi üzerinden MCP ile küçük sayfa 0.084 ila 0.102 ms'ye karşılık 0.090 ila 0.109 ms sürer. Bu,
  her sayfanın çevresinde runtime'ın başlangıcının ve sonunun bedelidir: HTTP üzerinden bir çağrının
  yüzde 2'si, standart girdi üzerinden bir çağrının yüzde 7'si.
- **Bir değişiklik sekiz yolun yedisinden en fazla 0.8 ms daha uzun sürer,** benchmark'taki gibi: bir
  tarayıcının istediği biçimde küçük sayfa için 10.19 ila 10.25 ms'ye karşılık 10.33 ila 10.71 ms,
  büyük sayfa için 41.02 ila 41.18 ms'ye karşılık 41.70 ila 41.98 ms. Sekizincisi, yani standart
  girdi üzerinden MCP ile büyük sayfa, 0.5 ila 0.6 ms daha hızlı çıktı: 41.32 ila 42.32 ms'ye
  karşılık 40.74 ila 41.82 ms.

### 0.1.3'te ilk başlatma ve boyut

| Ölçüm | 0.1.2 | 0.1.3 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.54 ila 14.78 s | 13.70 ila 14.55 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 1,213,016 bayt, kurulduğu hâliyle 1,213,952 bayt | 1,254,856 bayt |
| temiz bir target dizininden `cargo build --release` | 5.59 s | 5.84 s |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | 716,455 bayt | 787,733 bayt |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 35.0 ila 36.7 MiB | 37.1 ila 37.9 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 35.1 ila 36.8 MiB | 36.8 ila 37.9 MiB |

İlk başlatma eskisi kadar sürer ve hazırlanmış kütüphane aynıdır. Çalıştırılabilir dosya yüzde 3
daha büyük. Benchmark'ta sunucu, 2,000 hazırlamadan önce 0.4 ila 2.9 MiB daha fazla yer kaplar ve bu
hazırlamalar boyunca büyümedi: üç çalıştırmada hazırlama başına 0.00, -0.18 ve -0.17 KiB; 0.1.2'de
ise 0.05 ila 0.06 KiB. 0.1.2'nin derleme süresi, kendi bölümü için ölçülendir.

### Dört istemciyle ve meşgul bir makinede hazırlamalar

0.1.0 bölümündeki gibi, yok sayılan `endurance` testi: 196 satırlık bir programı (`abstractions.rs`)
tekrar tekrar düzenler ve ister; böylece her istek bir hazırlamadır. Üç kez çalıştı; her
çalıştırmadan önce kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında işlemci başına
bir sürecin, yani 32 sürecin sonsuz bir döngü çalıştırdığı anlamına gelir.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 77.103 ila 79.250 | 86.863 ila 97.490 | 102.483 ila 103.660 | 900.037 ila 904.282 |
| Hazırlama, bir istemci, sakin makine | 300 | 38.445 ila 38.994 | 40.845 ila 41.540 | 45.941 ila 48.175 | 55.341 ila 67.197 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 35.337 ila 35.758 | 41.818 ila 42.002 | 49.718 ila 51.504 | 64.212 ila 69.248 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 67.838 ila 78.571 | 114.367 ila 116.118 | 136.716 ila 141.756 | 146.430 ila 157.942 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 56.908 ila 66.795 | 114.034 ila 115.048 | 139.234 ila 140.377 | 153.844 ila 160.994 |

Sayılar ne söylüyor:

- **Hazırlamalar 0.1.2'dekinden en fazla yüzde 2 daha uzun sürer:** bir istemciyle 40.8 ila 41.2
  ms'ye karşılık 40.8 ila 41.5 ms, dört istemciyle 41.3 ila 41.6 ms'ye karşılık 41.8 ila 42.0 ms,
  meşgul bir makinede ise 112 ila 114 ms'ye karşılık 114 ila 116 ms.
- **Yeni bir analiz süreci bu programın ilk hazırlaması için 87 ila 97 ms'ye ihtiyaç duyar,** önceki
  86 ila 94 ms'ye karşılık.
- **Meşgul bir makinedeki en yavaş hazırlama 161 ms, hepsinin en yavaşı 0.90 saniye sürdü.** Bu
  sonuncusu, bir çalıştırmanın ilk hazırlamasıdır; o sırada kütüphane sayfa önbelleğinde değildir ve
  diskten okunur.

### 0.1.3'te 25,005 hazırlama boyunca bellek

`endurance` ölçümünün aynı üç çalıştırması, her sürecin yerleşik boyutunu ve
`/proc/<pid>/smaps_rollup` içinden anonim belleğini okudu: bir istemciyle tek bir sayfanın 5,001
hazırlaması, sonra dört istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 | 1 | 30.4 ila 30.5 | 58.1 ila 58.2 | 12.7 |
| 1 | 1 | 31.6 ila 31.7 | 1 | 98.9 | 130.6 | 37.5 ila 37.7 |
| 1,001 | 1 | 35.6 ila 35.7 | 1 | 123.2 ila 124.1 | 158.8 ila 159.7 | 65.5 ila 66.4 |
| 3,001 | 1 | 36.0 | 1 | 123.0 ila 124.2 | 159.0 ila 160.2 | 65.6 ila 66.8 |
| 5,001 | 1 | 36.0 | 1 | 120.7 ila 124.2 | 156.7 ila 160.2 | 63.3 ila 66.9 |
| 4 | 4 | 42.2 ila 42.3 | 4 | 98.6 ila 99.1 | 437.1 ila 437.7 | 138.6 ila 138.9 |
| 4,004 | 4 | 53.4 ila 57.1 | 4 | 132.4 ila 155.2 | 621.4 ila 647.3 | 321.7 ila 347.4 |
| 12,004 | 4 | 52.7 ila 54.5 | 4 | 132.4 ila 155.9 | 623.1 ila 648.8 | 323.4 ila 348.8 |
| 20,004 | 4 | 55.0 ila 56.4 | 4 | 132.4 ila 155.9 | 635.4 ila 672.3 | 335.3 ila 372.3 |

Sayılar ne söylüyor:

- **İlk istekten önce sunucu ve analiz süreci birlikte 58 MiB yer kaplar,** 0.1.2'deki gibi.
- **Bir istemciyle sunucu 0.7 MiB daha büyük:** 34.9 ila 35.3 MiB'a karşılık 35.6 ila 36.0 MiB;
  analiz süreci ise eskisi gibi 120 ila 124 MiB yer kaplar.
- **Dört istemciyle sunucu 51 ila 57 MiB yer kaplar;** 0.1.2'de bu 45 ila 56 MiB idi. Bütün süreçler
  birlikte 574 ila 653 MiB'a karşılık 616 ila 674 MiB yer kaplar. İki aralık da 0.1.2'ninkilerle
  örtüşür ve onlardan 1 ve 22 MiB daha yukarıya ulaşır. Hazırlanmış bir sayfa 49 fonksiyon kadar
  daha büyüktür ve sunucu sayfa başına bir tane tutar.
- **0.1.3 için ölçülmeyenler:** 100,000 hazırlama boyunca ve 24 sayfayla bellek.

### İlk bir seri ve gösterdikleri

Benchmark daha önce bir kez, aynı günün 16:52 ile 17:04 saatleri arasında, kodun o zamanki hâli
üzerinde çalışmıştı: bir sayfanın çevresindeki runtime çağrılarıyla, ama sonraki düzeltmeler olmadan.
Bu sürümün iki bedelini erkenden gösterdi: değişmemiş 5,000 isteğin en düşüğü 0.127 ila 0.128 ms'ye
karşılık 0.132 ila 0.135 ms, 7 satırlık programın düzenlenmesinden sonraki bir istek ise 9.76 ila
9.78 ms'ye karşılık 9.99 ila 10.04 ms sürdü. Ondan sonra analiz süreci, bir sayfanın çevresindeki
fonksiyonları her hazırlamada değil bir kez arayacak şekilde değiştirildi. Yukarıdaki seri bunun
ikinci bedeli ortadan kaldırmadığını gösterir; ilk tablonun altındaki karşılaştırma da bu bedelin
nerede olduğunu gösterir.

## 0.1.2

2026-11-29 tarihinde 13:20 ile 14:09 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.1 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. 0.1.2, programlar
için arayüzü ekler: bir MCP sunucusu ve bir HTTP API'si (bkz. [`CHANGELOG.md`](CHANGELOG.md)).
Yorumlayıcı ve bir sayfanın hazırlanması 0.1.1'dekilerdir. Bir isteğin yolu üzerinde değişenler:
sunucu log'unun son 2,000 satırını saklar ve bir isteği iki adımda okur: önce başlık bölümünü,
arayüz için de gövdeyi.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 1,213,016 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.1, 934,376 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. `measure.py`, son dakikanın yük ortalaması 0.9'un üzerinde olmadığında bir çalıştırmayı başlatır. Bir an sonra, kütüphaneler sayfa önbelleğinden atıldıktan sonra okunduğunda, karşılaştırmanın altı çalıştırmasının başında 0.70 ila 0.87 idi. Diğer süreçler bu çalıştırmalar sırasında 0.03 ila 0.06, diğer çalıştırmalar sırasında 0.02 ila 0.03 işlemci kullandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `interface` ve
`endurance` aşamalarıyla, yayımlanan kod üzerinde ölçüldü. Her tablo, üç çalıştırmanın en düşük ve en
yüksek değerini verir; bir sütun aksini söylemedikçe milisaniye cinsinden. Hazırlanmış kütüphaneler,
benchmark'ın ve `endurance` ölçümünün her çalıştırmasından önce sayfa önbelleğinden atıldı. `written`
ve `pages` aşamaları 0.1.2 için çalıştırılmadı, `long` aşaması ise yalnızca 8,000 hazırlama boyunca,
bu bölümün sonundaki karşılaştırma için çalıştırıldı: sayfa önbelleğinin durumu 0.1.1 bölümünde,
24 sayfayla ve 100,000 hazırlama boyunca bellek ise 0.1.0 bölümündedir.

### 0.1.2'de istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.1 medyan | 0.1.1 p95 | 0.1.2 medyan | 0.1.2 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.490 ila 6.603 | 7.353 ila 9.541 | 6.507 ila 6.652 | 7.443 ila 10.816 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 33.544 ila 34.130 | 46.563 ila 50.830 | 33.736 ila 34.411 | 35.335 ila 51.355 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.131 ila 0.154 | 0.161 ila 0.198 | 0.139 ila 0.180 | 0.169 ila 0.234 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 9.787 ila 9.882 | 10.659 ila 19.618 | 9.433 ila 9.911 | 10.816 ila 11.837 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 11.501 ila 11.593 | 12.008 ila 27.747 | 11.367 ila 11.563 | 12.208 ila 13.136 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.186 ila 10.434 | 12.557 ila 16.141 | 10.294 ila 10.324 | 11.467 ila 13.922 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 40.689 ila 40.914 | 46.995 ila 47.408 | 40.195 ila 41.050 | 46.889 ila 48.271 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 28.471 ila 28.652 | 30.074 ila 30.931 | 28.762 ila 29.184 | 30.336 ila 30.854 |
| `fib(27)` isteği, yorumlanmış | 30 | 32.907 ila 33.402 | 34.541 ila 38.281 | 33.726 ila 33.853 | 34.700 ila 43.618 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.554 ila 0.601 | 0.564 ila 0.617 | 0.574 ila 0.597 | 0.582 ila 0.603 |
| Adım sınırının durdurduğu istek | 10 | 504.249 ila 519.016 | 520.237 ila 536.349 | 500.970 ila 513.433 | 520.437 ila 533.186 |

Sayılar ne söylüyor:

- **Bir istek 0.1.1'deki kadar sürer.** Yeni bir sürecin ilk isteği 33.5 ila 34.1 ms'ye karşılık
  33.7 ila 34.4 ms sürer; düzenlemeden sonraki bir istek 7 satırlık program için 9.8 ila 9.9 ms'ye
  karşılık 9.4 ila 9.9 ms, 196 satırlık program için 40.7 ila 40.9 ms'ye karşılık 40.2 ila 41.1 ms
  sürer. Adım sınırının durdurduğu bir istek 504 ila 519 ms'ye karşılık 501 ila 513 ms sürer. Bu
  aralıkların hepsi örtüşür.
- **İki satır 0.1.1'in aralığının üzerinde kalıyor.** Modüllü sayfa 28.47 ila 28.65 ms'ye karşılık
  28.76 ila 29.18 ms sürdü; bu, yüzde 0.4 ila 2.5 daha fazladır. `fib(27)` ise 32.91 ila 33.40 ms'ye
  karşılık 33.73 ila 33.85 ms sürdü; bu, yüzde 1 ila 3 daha fazladır. Yorumlayıcı aynı kaynak koddur
  ve bunun nedeni saptanmadı. Program yüzde 30 daha büyük; aynı kaynağın iki derlemesi de daha önce
  bu kadar farklı çıkmıştı (bkz. 0.1.1 bölümü). Bu sürümün, bu bölümün sonunda anlatılan ilk
  serisinde `fib(27)`, 33.1 ila 33.5 ms'ye karşılık 33.3 ila 33.8 ms sürmüştü.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır.

| İlk istekten önceki bekleme | 0.1.1 medyan | 0.1.1 en düşük ve en yüksek | 0.1.2 medyan | 0.1.2 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 33.4 | 32.3 ila 877.8 | 33.2 | 31.8 ila 49.5 |
| 0.2 saniye | 25.5 | 24.6 ila 39.9 | 25.2 | 24.8 ila 41.7 |
| 0.5 saniye | 25.5 | 24.8 ila 28.0 | 26.0 | 24.2 ila 39.2 |
| 1.0 saniye | 26.0 | 24.9 ila 26.8 | 25.8 | 24.8 ila 27.4 |

- **Bir beklemeden sonra ilk istek 0.1.1'deki kadar sürer,** 25.5 ila 26.0 ms'ye karşılık 25.2 ila
  26.0 ms.

### 0.1.2'de sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.1 | İstek başına adım, 0.1.2 | 0.1.1 medyan | 0.1.2 medyan | 0.1.2 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 8 | 8 | 0.129 ila 0.176 | 0.146 ila 0.162 | 0.189 ila 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.197 ila 0.201 | 0.209 ila 0.250 | 0.239 ila 0.310 | 0.32 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,518 | 9,518 | 0.288 ila 0.324 | 0.313 ila 0.315 | 0.488 ila 0.515 | 0.48 ila 0.53 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.361 ila 0.398 | 0.364 ila 0.401 | 0.441 ila 0.612 | 1.30 ila 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.342 ila 0.383 | 0.357 ila 0.384 | 0.436 ila 0.597 | 1.61 ila 1.68 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 ila 0.473 | 0.428 ila 0.447 | 0.481 ila 0.730 | 1.83 ila 1.89 |
| `system.rs` | 101 | 39,225 ila 39,488 | 39,338 ila 39,488 | 0.452 ila 0.500 | 0.464 ila 0.508 | 0.537 ila 0.542 | 1.28 ila 1.34 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.762 ila 0.812 | 0.772 ila 0.822 | 0.901 ila 0.943 | 4.40 ila 4.66 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.992 ila 1.021 | 0.994 ila 1.038 | 1.082 ila 1.129 | 5.22 ila 5.45 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.119 ila 3.141 | 3.168 ila 3.317 | 3.971 ila 4.345 | 24.29 ila 25.00 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.396 ila 8.831 | 8.402 ila 8.758 | 9.503 ila 9.885 | 77.20 ila 85.13 |

Sayılar ne söylüyor:

- **Her program 0.1.1'dekiyle aynı adımları yürütür.** `system.rs`, hash'leri rastgele baytlardan
  başlayan bir `HashMap` doldurur; bu yüzden adım sayısı iki sürümde de istekten isteğe değişir.
- **On bir programın dokuzu 0.1.1'deki kadar hızlı yanıt verir.** Aralıkları örtüşür.
- **İki program üzerinde kalıyor:** `waiting.rs`, 0.197 ila 0.201 ms'ye karşılık 0.209 ila 0.250 ms ile;
  `math.rs` ise 3.12 ila 3.14 ms'ye karşılık 3.17 ila 3.32 ms ile. Bu sürümün ilk serisinde başka dört
  program en fazla 0.065 ms üzerinde kalmış, bu ikisi kalmamıştı; demek ki bu büyüklükteki farklar
  sürümün bir özelliği değildir. Bir isteğin yolu gerçekten uzadı, çünkü log'un her satırı saklanıyor
  ve bir istek iki adımda okunuyor; ama bu çalıştırmaların gösterebileceği kadar değil.

### Aynı çağrı dört yoldan

`interface` aşaması, iki sayfalık bir klasör üzerinde bir sunucuyu `--api` ile, bir sunucuyu da
`rusterpret mcp` ile başlatır; sayfalar 8 satırlık `examples/calculator.rs` ve 196 satırlık
`abstractions.rs` dosyalarıdır. Her sayfayı dört yoldan ister: bir tarayıcının yaptığı gibi, HTTP
API'si üzerinden, HTTP üzerinden MCP ile ve standart girdi üzerinden MCP ile. İstemci Python ile,
`http.client` kullanılarak yazılmıştır. HTTP üzerinden her istek için yeni bir bağlantı açar, çünkü
Rusterpret her yanıttan sonra bağlantıyı kapatır. Standart girdi üzerinden bir satır yazar ve bir
satır okur. API'nin ve MCP'nin süreleri, JSON'un istemcide yazılmasını ve okunmasını içerir.

Değişmemiş bir sayfa:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: GET | `/small` | 8 | 2000 | 0.289 ila 0.343 | 0.357 ila 0.379 | 0.671 ila 0.803 |
| HTTP API'si: run | `/small` | 8 | 2000 | 0.370 ila 0.371 | 0.385 ila 0.387 | 0.558 ila 0.617 |
| HTTP üzerinden MCP: run | `/small` | 8 | 2000 | 0.397 ila 0.398 | 0.417 ila 0.425 | 0.569 ila 0.749 |
| Standart girdi üzerinden MCP: run | `/small` | 8 | 2000 | 0.084 ila 0.102 | 0.091 ila 0.197 | 0.124 ila 0.273 |
| Tarayıcı: GET | `/large` | 196 | 2000 | 0.535 | 0.558 ila 0.569 | 0.962 ila 1.131 |
| HTTP API'si: run | `/large` | 196 | 2000 | 0.558 ila 0.562 | 0.583 ila 0.587 | 1.075 ila 1.157 |
| HTTP üzerinden MCP: run | `/large` | 196 | 2000 | 0.590 ila 0.592 | 0.620 ila 0.623 | 1.126 ila 1.304 |
| Standart girdi üzerinden MCP: run | `/large` | 196 | 2000 | 0.258 ila 0.284 | 0.294 ila 0.518 | 0.344 ila 0.626 |

Bir değişiklikten sonraki ilk istek. Elle bu, "dosyayı kaydet, sonra iste" demektir. Arayüz üzerinden
ise iki çağrıdır, `write` ve `run`; süre de ikisinin toplam süresidir:

| Yol | Sayfa | Satır | Çalıştırma başına çağrı sayısı | Medyan | p95 | En yüksek |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Tarayıcı: kaydetme ve GET | `/small` | 8 | 200 | 10.192 ila 10.245 | 11.966 ila 12.975 | 14.444 ila 38.070 |
| HTTP API'si: write ve run | `/small` | 8 | 200 | 10.476 ila 10.527 | 11.823 ila 11.972 | 14.096 ila 29.398 |
| HTTP üzerinden MCP: write ve run | `/small` | 8 | 200 | 10.446 ila 10.665 | 11.491 ila 13.163 | 14.253 ila 157.888 |
| Standart girdi üzerinden MCP: write ve run | `/small` | 8 | 200 | 9.320 ila 9.489 | 11.538 ila 11.967 | 13.064 ila 50.224 |
| Tarayıcı: kaydetme ve GET | `/large` | 196 | 200 | 41.021 ila 41.177 | 46.993 ila 47.501 | 56.339 ila 59.198 |
| HTTP API'si: write ve run | `/large` | 196 | 200 | 41.251 ila 41.780 | 47.261 ila 49.043 | 56.042 ila 58.826 |
| HTTP üzerinden MCP: write ve run | `/large` | 196 | 200 | 41.282 ila 41.826 | 48.879 ila 52.078 | 55.709 ila 62.469 |
| Standart girdi üzerinden MCP: write ve run | `/large` | 196 | 200 | 41.323 ila 42.323 | 45.237 ila 46.222 | 55.628 ila 63.575 |

Sayılar ne söylüyor:

- **HTTP API'si üzerinden bir çağrı, bir tarayıcının isteğinden 0.02 ila 0.08 ms, HTTP üzerinden MCP
  ile 0.05 ila 0.11 ms daha uzun sürer.** Yanıt JSON'a sarılır; MCP için iki kez: yapılandırılmış
  içerik olarak ve metin olarak.
- **Standart girdi üzerinden MCP en hızlı yoldur:** küçük sayfa için 0.08 ila 0.10 ms, büyük sayfa
  için 0.26 ila 0.28 ms, çünkü hiçbir bağlantı açılmaz.
- **Bir değişikliğin bedeli her yoldan aşağı yukarı aynıdır.** Büyük sayfa için dört yolun dördü de
  41.0 ila 42.3 ms sürer. Küçük sayfa için HTTP üzerinden giden üç yol 10.2 ila 10.7 ms, standart
  girdi ise 9.3 ila 9.5 ms sürer; bu, 0.7 ila 1.3 ms daha azdır. Zamanı alan hazırlamadır ve bu, aynı
  hazırlamadır.
- **Bu süreler istemciyi de içerir; istemci burada Python'dur.** Benchmark'ın Rust ile yazılmış
  istemcisi, hazırlanmış küçük bir sayfaya yapılan bir istek için 0.14 ila 0.18 ms'ye ihtiyaç duyar
  (ilk tablo); buradaki istemci ise 0.29 ila 0.34 ms'ye.

### 0.1.2'de ilk başlatma ve boyut

| Ölçüm | 0.1.1 | 0.1.2 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 13.96 ila 14.81 s | 14.13 ila 14.63 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 934,160 bayt, kurulduğu hâliyle 934,376 bayt | 1,213,016 bayt |
| temiz bir target dizininden `cargo build --release` | 3.91 s | 5.59 s |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 34.3 ila 34.5 MiB | 35.1 ila 36.7 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 34.4 ila 34.6 MiB | 35.2 ila 36.8 MiB |

İlk başlatma eskisi kadar sürer. Çalıştırılabilir dosya yüzde 30 daha büyük ve derlenmesi 1.7 saniye
daha uzun sürüyor: arayüz, işlemlerin metin olarak açıklamaları ve şemalarıyla birlikte programın
yaklaşık 2,800 satırıdır. Benchmark'ta sunucu 0.6 ila 2.4 MiB daha fazla yer kaplar. 2,000 hazırlama
boyunca iki sürümde de hazırlama başına 0.05 ila 0.06 KiB büyüdü. 0.1.1'in derleme süresi, kendi
bölümü için ölçülendir.

### Dört istemciyle ve meşgul bir makinede hazırlamalar

0.1.0 bölümündeki gibi, yok sayılan `endurance` testi: 196 satırlık bir programı (`abstractions.rs`)
tekrar tekrar düzenler ve ister; böylece her istek bir hazırlamadır. 13:39 ile 14:09 arasında üç kez
çalıştı; her çalıştırmadan önce kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında
işlemci başına bir sürecin, yani 32 sürecin sonsuz bir döngü çalıştırdığı anlamına gelir.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 76.802 ila 78.192 | 85.659 ila 93.947 | 99.675 ila 104.302 | 882.123 ila 904.586 |
| Hazırlama, bir istemci, sakin makine | 300 | 38.533 ila 39.358 | 40.820 ila 41.156 | 46.663 ila 47.932 | 58.672 ila 63.471 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 34.539 ila 35.541 | 41.341 ila 41.625 | 50.103 ila 51.128 | 61.651 ila 67.826 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 70.262 ila 79.358 | 112.617 ila 114.330 | 134.920 ila 138.472 | 142.276 ila 147.643 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 60.421 ila 64.624 | 112.392 ila 113.780 | 136.225 ila 138.349 | 152.062 ila 155.881 |

Sayılar ne söylüyor:

- **Hazırlamalar 0.1.1'deki kadar sürer:** bir istemciyle 40.8 ila 41.6 ms'ye karşılık 40.8 ila
  41.2 ms, dört istemciyle 41.6 ila 41.8 ms'ye karşılık 41.3 ila 41.6 ms, meşgul bir makinede ise
  113 ila 116 ms'ye karşılık 112 ila 114 ms.
- **Yeni bir analiz süreci bu programın ilk hazırlaması için 86 ila 94 ms'ye ihtiyaç duyar,**
  0.1.1'deki gibi.
- **Meşgul bir makinedeki en yavaş hazırlama 156 ms, hepsinin en yavaşı 0.90 saniye sürdü.** Bu
  sonuncusu, bir çalıştırmanın ilk hazırlamasıdır; o sırada kütüphane sayfa önbelleğinde değildir ve
  diskten okunur. Bir analizin sınırı olan 30 saniye bunun 33 katıdır.

### 0.1.2'de 25,005 hazırlama boyunca bellek

`endurance` ölçümünün aynı üç çalıştırması, her sürecin yerleşik boyutunu ve
`/proc/<pid>/smaps_rollup` içinden anonim belleğini okudu: bir istemciyle tek bir sayfanın 5,001
hazırlaması, sonra dört istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 ila 27.8 | 1 | 30.0 ila 30.1 | 57.7 ila 57.9 | 12.4 |
| 1 | 1 | 31.3 ila 31.4 | 1 | 98.3 ila 98.4 | 129.7 | 36.8 ila 36.9 |
| 1,001 | 1 | 34.9 ila 35.0 | 1 | 123.0 ila 123.2 | 158.0 ila 158.2 | 64.8 ila 65.0 |
| 3,001 | 1 | 35.3 | 1 | 123.1 ila 123.3 | 158.5 ila 158.6 | 65.2 ila 65.4 |
| 5,001 | 1 | 35.3 | 1 | 123.2 ila 123.8 | 158.5 ila 159.0 | 65.3 ila 65.8 |
| 4 | 4 | 40.3 ila 41.1 | 4 | 98.0 ila 98.5 | 433.0 ila 434.8 | 135.2 ila 136.2 |
| 4,004 | 4 | 44.8 ila 55.1 | 4 | 131.1 ila 153.0 | 573.9 ila 630.2 | 274.5 ila 331.1 |
| 12,004 | 4 | 48.9 ila 52.6 | 4 | 131.7 ila 153.3 | 619.5 ila 641.5 | 319.6 ila 342.1 |
| 20,004 | 4 | 48.0 ila 54.3 | 4 | 132.9 ila 153.4 | 637.8 ila 652.5 | 337.8 ila 353.1 |

Sayılar ne söylüyor:

- **Bellek 0.1.1'deki gibidir.** İlk istekten önce sunucu ve analiz süreci birlikte 58 MiB yer
  kaplar. Dört istemciyle bütün süreçler birlikte, 0.1.1'deki 592 ila 644 MiB'a karşılık 574 ila
  653 MiB, sunucu ise 46 ila 54 MiB'a karşılık 45 ila 56 MiB kullandı. Bunlar, her çalıştırmanın,
  tablonun üçünü gösterdiği beş okumasının en düşük ve en yüksek değerleridir.
- **Bir istemciyle sunucu `endurance` ölçümünde 0.4 ila 0.8 MiB daha büyük:** 34.5 MiB'a karşılık
  34.9 ila 35.3 MiB. En fazla 512 KiB tutan log halkası bunun bir parçasıdır.
- **Analiz süreci bu çalıştırmalarda tek bir boyutta kaldı,** bir istemciyle her okumada 123.0 ila
  123.8 MiB; 0.1.1'in çalıştırmaları ise onu 122 MiB dolayında ya da 140 MiB dolayında göstermişti.
  0.1.2, bir analiz sürecinin sakladıklarında hiçbir değişiklik yapmaz; yani bu, sürümden çok
  çalıştırmalar hakkında bir şey söyler.
- **0.1.2 için ölçülmeyenler:** 100,000 hazırlama boyunca ve 24 sayfayla bellek.

### İlk bir seri ve buldukları

Aynı aşamalar daha önce bir kez, aynı günün 11:52 ile 12:48 saatleri arasında, kodun o zamanki hâli
üzerinde çalışmıştı. Sunucunun dört istemciyle belleği 0.1.1'e uymuyordu:

| Ölçüm | 0.1.1 | 0.1.2, ilk seri | 0.1.2, yayımlandığı hâliyle |
| --- | ---: | ---: | ---: |
| Dört istemciyle sunucu, `endurance` ölçümünün 4,004 hazırlamadan itibaren okumaları, MiB | 46.1 ila 53.9 | 75.2 ila 79.6 | 44.8 ila 56.0 |
| Dört istemciyle 4,000 ve 8,000 hazırlamadan sonra sunucu, `long` aşamasının kısa bir çalıştırması, MiB | 48.6 ila 53.5 | 81.1 | 48.9 ila 51.5 |
| Aynısı, log'un saklanan satırları kapatılmış olarak, MiB | | 47.0 | |

O ilk hâldeki sunucu, log'unun her satırını, isteğin thread'inde yapılan ayrı bir bellek ayırması
olarak saklıyordu. Bunlar kapatıldığında sunucu 47.0 MiB yer kapladı; 0.1.1 de `endurance` ölçümünde
bu kadar yer kaplar. Demek ki neden onlardı. Log, belleği bir kez ayrılan bir halkaya taşındı (bkz.
[`CHANGELOG.md`](CHANGELOG.md)) ve her aşama yeniden ölçüldü. Bu bölümde ilk serinin sayısı olarak
anılmayan her sayı ikinci seridendir.

## 0.1.1

2026-11-29 tarihinde 06:57 ile 07:54 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.1.0 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. 0.1.1, bir panic'in
daha önce her analiz sürecinin başlarken çevirdiği kütüphane fonksiyonlarını önbellek klasöründe
saklar (bkz. [`CHANGELOG.md`](CHANGELOG.md)). Yorumlayıcı, 0.1.0'ın yorumlayıcısıdır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 934,160 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.0, 902,496 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. `measure.py`, son dakikanın yük ortalaması 0.9'un üzerinde olmadığında bir çalıştırmayı başlatır. Bir an sonra, kütüphaneler sayfa önbelleğinden atıldıktan sonra okunduğunda, karşılaştırmanın altı çalıştırmasının başında 0.13 ila 0.92 idi. Diğer süreçler bu çalıştırmalar sırasında 0.03 ila 0.05, diğer çalıştırmalar sırasında 0.03 ila 0.08 işlemci kullandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Bu bölümdeki her şey, deponun `measure.py` betiğiyle, `benchmarks`, `pause`, `starts`, `written` ve
`endurance` aşamalarıyla, yayımlanan kod üzerinde ölçüldü. Her tablo, üç çalıştırmanın en düşük ve en
yüksek değerini verir; bir sütun aksini söylemedikçe milisaniye cinsinden. Hazırlanmış kütüphaneler,
"yazılmış" dendiği yerler dışında, her çalıştırmadan önce sayfa önbelleğinden atıldı. `pages` ve `long`
aşamaları 0.1.1 için çalıştırılmadı: ölçtükleri şey, yani 24 sayfayla ve 100,000 hazırlama boyunca
bellek, 0.1.0 bölümündedir.

### 0.1.1'de istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.1.0 medyan | 0.1.0 p95 | 0.1.1 medyan | 0.1.1 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.455 ila 6.709 | 6.928 ila 8.810 | 6.381 ila 6.622 | 7.479 ila 9.788 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 114.529 ila 115.512 | 129.948 ila 135.918 | 33.469 ila 33.782 | 47.513 ila 50.722 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.143 ila 0.170 | 0.181 ila 0.215 | 0.132 ila 0.154 | 0.168 ila 0.199 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 9.833 ila 9.926 | 10.827 ila 11.892 | 9.772 ila 9.865 | 10.387 ila 11.252 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 11.505 ila 11.734 | 12.579 ila 13.219 | 11.507 ila 11.618 | 12.291 ila 15.305 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.223 ila 10.459 | 10.954 ila 14.203 | 10.215 ila 10.305 | 15.347 ila 15.651 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 40.803 ila 41.783 | 46.902 ila 50.051 | 40.798 ila 41.252 | 47.137 ila 48.004 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 29.801 ila 29.963 | 31.607 ila 32.523 | 28.690 ila 29.092 | 30.421 ila 31.277 |
| `fib(27)` isteği, yorumlanmış | 30 | 32.979 ila 33.423 | 34.077 ila 34.785 | 33.349 ila 33.490 | 34.596 ila 36.365 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.568 ila 0.628 | 0.573 ila 0.632 | 0.566 ila 0.628 | 0.576 ila 0.634 |
| Adım sınırının durdurduğu istek | 10 | 509.149 ila 521.256 | 520.632 ila 530.378 | 513.234 ila 517.875 | 526.030 ila 528.806 |

Sayılar ne söylüyor:

- **Yeni bir sürecin ilk isteği 114.5 ila 115.5 ms yerine 33.5 ila 33.8 ms sürer.** Bu yine 0.0.3'ün
  süresidir; o, 0.1.0'ın karşılaştırmasında 34.3 ila 35.1 ms idi. Analiz süreci bir panic'in
  kütüphane fonksiyonlarını çevirmek yerine önbellek klasöründen okur.
- **Düzenlemeden sonraki bir istek 0.1.0'daki kadar sürer.** 7 satırlık program, 59 satırlık
  program, tip hatası ve 196 satırlık program için aralıklar örtüşür. Modüllü sayfa 0.7 ila 1.3 ms
  daha hızlı çıktı. 0.1.1'de bunu açıklayan bilinen bir şey yok ve bu bir kazanç olarak öne
  sürülmüyor. Tip hatasının 95. yüzdelik dilimi, 11.0 ila 14.2 ms'ye karşılık 15.3 ila 15.7 ms'dir.
  Yalnızca 0.1.0 için bu değer, kendi karşılaştırmasında 11.0 ila 18.2 ms idi; yani bu satırdaki
  oynama, iki sürüm arasındaki farktan büyüktür.
- **`fib(27)` 0.1.0'daki kadar sürer,** 33.0 ila 33.4 ms'ye karşılık 33.3 ila 33.5 ms; adım sınırının
  durdurduğu bir istek de öyle.

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek, `pause` aşamasıyla ölçüldü: her satır,
sunucunun `examples/calculator.rs` ile 15 kez başlatılmasıdır; iki kütüphane de 0.1.0 bölümündeki
"atılmış" durumundaydı.

| İlk istekten önceki bekleme | 0.1.0 medyan | 0.1.0 en düşük ve en yüksek | 0.1.1 medyan | 0.1.1 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 115.7 | 108.4 ila 961.1 | 34.4 | 32.8 ila 58.5 |
| 0.2 saniye | 22.1 | 20.0 ila 29.1 | 25.9 | 24.5 ila 27.3 |
| 0.5 saniye | 24.4 | 23.4 ila 34.0 | 26.0 | 25.4 ila 28.0 |
| 1.0 saniye | 24.1 | 21.8 ila 35.8 | 26.7 | 25.4 ila 29.1 |

- **Hemen gönderilen ilk istek 81 ms daha hızlıdır. Bir beklemeden sonra ise 1.6 ila 3.8 ms daha
  yavaştır.** 0.1.0'da başlangıçtaki çeviri aynı zamanda derleyicinin analiz sürecindeki ilk işiydi
  ve daha sonra gelen bir istek derleyiciyi ısınmış buluyordu. 0.1.1'de ilk istek, derleyicinin ilk
  işidir. Yalnızca bir analiz sürecinin ilk hazırlaması etkilenir.

### 0.1.1'de sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.1.0 | İstek başına adım, 0.1.1 | 0.1.0 medyan | 0.1.1 medyan | 0.1.1 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 8 | 8 | 0.129 ila 0.144 | 0.131 ila 0.178 | 0.146 ila 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.198 ila 0.236 | 0.202 ila 0.225 | 0.230 ila 0.290 | 0.33 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,518 | 9,518 | 0.299 ila 0.308 | 0.304 ila 0.344 | 0.369 ila 0.485 | 0.51 ila 0.54 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.353 ila 0.420 | 0.355 ila 0.358 | 0.408 ila 0.590 | 1.28 ila 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.338 ila 0.349 | 0.346 ila 0.352 | 0.404 ila 0.571 | 1.60 ila 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 ila 0.425 | 0.427 ila 0.456 | 0.476 ila 0.556 | 1.83 ila 1.90 |
| `system.rs` | 101 | 39,379 ila 39,486 | 39,462 ila 39,488 | 0.451 ila 0.458 | 0.450 ila 0.461 | 0.512 ila 0.540 | 1.24 ila 1.32 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.769 ila 0.802 | 0.775 ila 0.795 | 0.912 ila 0.946 | 4.31 ila 4.54 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.978 ila 0.982 | 0.983 ila 0.989 | 1.025 ila 1.078 | 4.93 ila 5.27 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.100 ila 3.170 | 3.181 ila 3.466 | 4.109 ila 4.555 | 24.40 ila 26.72 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.348 ila 8.431 | 8.508 ila 9.162 | 9.842 ila 10.406 | 79.42 ila 83.74 |

Sayılar ne söylüyor:

- **Her program 0.1.0'dakiyle aynı adımları yürütür.** `system.rs`, hash'leri rastgele baytlardan
  başlayan bir `HashMap` doldurur; bu yüzden adım sayısı iki sürümde de istekten isteğe değişir.
- **On bir programın dokuzu 0.1.0'daki kadar hızlı yanıt verir.** Aralıkları ya örtüşür ya da
  birbirinden en fazla 0.002 ms uzaktır.
- **En çok hesap yapan iki program daha yavaş çıktı.** `integers.rs`, 8.348 ila 8.431 ms'ye karşılık
  8.508 ila 9.162 ms, `math.rs` ise 3.100 ila 3.170 ms'ye karşılık 3.181 ila 3.466 ms sürdü. Üç
  çalıştırmanın ikisinde her biri 0.1.0'ın yüzde 0.3 ila 2.7, üçüncü çalıştırmada yüzde 8.7 ila 11.8
  üzerindedir. Yorumlayıcı iki sürümde de aynı kaynak koddur. Karşılaştırılan, `rusterpret`
  programının iki derlemesidir: kurulu 0.1.0 ve 0.1.1'in çalışma kopyasındaki derlemesi. Aynı
  kaynağın derlemeleri daha önce de farklı çıkmıştı: 0.1.0'ın karşılaştırmasında 0.1.0'ın çalışma
  kopyasındaki derlemesi `integers.rs` için 8.452 ila 8.633 ms, `math.rs` için 3.200 ila 3.235 ms
  sürmüştü. 0.1.1'in iki olağan çalıştırması bu kadar ya da daha az sürdü. `integers.rs` ve
  `math.rs` için aynı çalıştırma olmayan üçüncü çalıştırma açıklanmadı.

### İlk başlatma, boyut ve yazılmış bir kütüphane

| Ölçüm | 0.1.0 | 0.1.1 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.23 ila 14.73 s | 14.15 ila 14.62 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 104,683,038 bayt | 104,683,038 bayt |
| Önbellek klasöründeki çevrilmiş kütüphane fonksiyonları dosyası | yok | 716,455 bayt |
| Release çalıştırılabilir dosyası | çalışma kopyasında 902,376 bayt, kurulduğu hâliyle 902,496 bayt | 934,160 bayt |
| temiz bir target dizininden `cargo build --release` | 3.89 s | 3.91 s |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 34.3 ila 35.4 MiB | 34.3 ila 35.3 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 34.4 ila 35.5 MiB | 34.4 ila 35.4 MiB |

İlk başlatma eskisi kadar sürer. Çalıştırılabilir dosya yüzde 3.5 daha büyük; önbellek klasöründe de
0.7 MB'lık bir dosya daha var. Bu dosyayı ilk analiz süreci, adres yazdırıldıktan sonra yazar.
2,000 hazırlama boyunca sunucu iki sürümde de hazırlama başına 0.05 ila 0.06 KiB büyüdü. 0.1.0'ın
derleme süresi, kendi bölümü için ölçülendir; belleği ise buradaki, kurulu 0.1.0'a karşı yapılan üç
çalıştırmanınkidir.

Aynı benchmark, 0.1.1'in kütüphanesi her çalıştırmadan önce yeniden yazılmış olarak, yani 0.1.0
bölümündeki "yazılmış" durumunda, yukarıdaki tabloların "atılmış" durumuyla karşılaştırılıyor:

| Ölçüm | Çalıştırma başına örnek sayısı | Atılmış medyan | Atılmış p95 | Yazılmış medyan | Yazılmış p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.381 ila 6.622 | 7.479 ila 9.788 | 6.404 ila 6.472 | 9.443 ila 9.975 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 33.469 ila 33.782 | 47.513 ila 50.722 | 31.763 ila 32.523 | 45.922 ila 46.644 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.132 ila 0.154 | 0.168 ila 0.199 | 0.129 ila 0.174 | 0.163 ila 0.207 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 9.772 ila 9.865 | 10.387 ila 11.252 | 8.596 ila 9.122 | 10.712 ila 11.056 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 11.507 ila 11.618 | 12.291 ila 15.305 | 10.602 ila 10.885 | 11.336 ila 11.806 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.215 ila 10.305 | 15.347 ila 15.651 | 8.627 ila 8.754 | 9.521 ila 10.345 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 40.798 ila 41.252 | 47.137 ila 48.004 | 37.975 ila 38.299 | 43.230 ila 44.674 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 28.690 ila 29.092 | 30.421 ila 31.277 | 26.425 ila 26.561 | 28.447 ila 30.083 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.349 ila 33.490 | 34.596 ila 36.365 | 32.963 ila 33.426 | 34.529 ila 43.845 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.566 ila 0.628 | 0.576 ila 0.634 | 0.575 ila 0.605 | 0.586 ila 0.613 |
| Adım sınırının durdurduğu istek | 10 | 513.234 ila 517.875 | 526.030 ila 528.806 | 505.621 ila 515.513 | 528.263 ila 538.261 |

- **Bir hazırlamanın 0.6 ila 3.3 ms'sini hâlâ sayfa önbelleği belirler;** 0.1.0 bölümü de bunu
  bulmuştu. Yeni yazılmış bir kütüphaneyle, düzenlemeden sonraki bir istek 7 satırlık program için
  9.8 ila 9.9 ms yerine 8.6 ila 9.1 ms, 196 satırlık program için 40.8 ila 41.3 ms yerine 38.0 ila
  38.3 ms sürer. Yukarıdaki tablolar iki sürüm için de daha yavaş durumu gösterir.

### Dört istemciyle ve meşgul bir makinede hazırlamalar

0.1.0 bölümündeki gibi, yok sayılan `endurance` testi: 196 satırlık bir programı (`abstractions.rs`)
tekrar tekrar düzenler ve ister; böylece her istek bir hazırlamadır. 07:24 ile 07:54 arasında üç kez
çalıştı; her çalıştırmadan önce kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında
işlemci başına bir sürecin, yani 32 sürecin sonsuz bir döngü çalıştırdığı anlamına gelir.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 75.498 ila 78.939 | 85.620 ila 94.458 | 102.509 ila 106.378 | 951.939 ila 998.948 |
| Hazırlama, bir istemci, sakin makine | 300 | 37.831 ila 39.077 | 40.772 ila 41.558 | 47.095 ila 49.318 | 56.903 ila 69.641 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 35.999 ila 36.130 | 41.642 ila 41.761 | 49.374 ila 51.861 | 66.937 ila 72.508 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 66.355 ila 81.839 | 113.171 ila 115.549 | 136.839 ila 139.486 | 142.882 ila 159.965 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 52.444 ila 76.778 | 113.504 ila 114.451 | 132.790 ila 137.693 | 154.865 ila 157.531 |

Sayılar ne söylüyor:

- **Yeni bir analiz süreci bu programın ilk hazırlaması için 156 ila 158 ms yerine 86 ila 94 ms'ye
  ihtiyaç duyar.** Artık önce bir panic'in kütüphane fonksiyonlarını çevirmez. Sonraki her hazırlama,
  0.1.0'daki gibi 41 ila 42 ms sürer.
- **Dört istemci birbirini yavaşlatmaz.** Her birinin kendi analiz süreci vardır ve medyan, tek
  istemcideki 40.8 ila 41.6 ms'ye karşılık 41.6 ila 41.8 ms'dir.
- **Meşgul bir makinede bir hazırlama 2.7 ila 2.8 kat uzun sürer,** yani 113 ila 116 ms; 4,500
  hazırlamanın en yavaşı 160 ms sürdü.
- **Hepsinin en yavaş hazırlaması 1.00 saniye sürdü.** Bu, bir çalıştırmanın ilk hazırlamasıdır; o
  sırada kütüphane sayfa önbelleğinde değildir ve diskten okunur. Bir analizin sınırı olan 30 saniye
  bunun 30 katıdır.

### 25,005 hazırlama boyunca bellek

`endurance` ölçümünün aynı üç çalıştırması, her sürecin yerleşik boyutunu ve
`/proc/<pid>/smaps_rollup` içinden anonim belleğini okudu: bir istemciyle tek bir sayfanın 5,001
hazırlaması, sonra dört istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.4 ila 27.5 | 1 | 29.9 ila 30.0 | 57.3 ila 57.5 | 12.4 |
| 1 | 1 | 31.1 | 1 | 98.1 ila 98.2 | 129.2 ila 129.3 | 36.8 |
| 1,001 | 1 | 34.5 | 1 | 122.6 ila 142.0 | 157.1 ila 176.6 | 64.3 ila 83.7 |
| 3,001 | 1 | 34.5 | 1 | 121.7 ila 142.0 | 156.2 ila 176.5 | 63.5 ila 83.7 |
| 5,001 | 1 | 34.5 | 1 | 122.7 ila 141.5 | 157.2 ila 176.0 | 64.4 ila 83.1 |
| 4 | 4 | 40.8 ila 40.9 | 4 | 98.0 ila 98.4 | 433.5 ila 433.6 | 135.9 ila 136.1 |
| 4,004 | 4 | 46.1 ila 53.0 | 4 | 129.3 ila 153.5 | 592.3 ila 615.7 | 293.4 ila 317.2 |
| 12,004 | 4 | 48.2 ila 53.9 | 4 | 129.4 ila 153.0 | 611.6 ila 637.4 | 312.4 ila 338.4 |
| 20,004 | 4 | 48.4 ila 52.4 | 4 | 131.4 ila 153.5 | 618.4 ila 643.9 | 319.9 ila 344.7 |

Sayılar ne söylüyor:

- **Henüz hiçbir sayfa hazırlamamış bir analiz süreci 123 ila 124 MiB yerine 30 MiB yer kaplar.**
  Bir panic'in kütüphane fonksiyonlarını bir dosyadan okumuş ve derleyiciyi henüz çalıştırmamıştır.
  Sunucu ve bu süreç birlikte, ilk istekten önce 151 ila 152 MiB yerine 57 MiB yer kaplar.
- **5,000 kez düzenlenen tek bir sayfa belleğe mal olmaz.** İlk bin hazırlamadan sonra sunucu
  34.5 MiB'ta kalır. Analiz süreci de büyümez, ama artık tek bir boyutta kalmıyor: her
  çalıştırmanın, tablonun üçünü gösterdiği beş okumasında 121.4 ila 142.0 MiB'taydı; ya 122 MiB
  dolayında ya da 140 MiB dolayında, bir çalıştırmada ikisinde de. 0.1.0'da 126.3 ila 126.5 MiB'ta
  kalmıştı. Şimdi neden iki boyutu olduğu araştırılmadı.
- **Dört istemciyle bütün süreçler birlikte 592 ila 644 MiB kullandı;** 0.1.0'da bu 587 ila 658 MiB
  idi. Her analiz süreci 129 ila 154 MiB kullandı.
- **0.1.1 için ölçülmeyenler:** 100,000 hazırlama boyunca ve 24 sayfayla bellek. 0.1.1, sunucunun ya
  da bir analiz sürecinin hazırlamalar arasında sakladığını değiştirmez.

## 0.1.0

2026-11-29 tarihinde 00:27 ile 02:03 arasında, 0.0.3 altında anlatılan Linux makinesinde, aynı
toolchain ile ve 0.0.3 ölçümleriyle makinenin aynı başlatılışından sonra ölçüldü. 0.1.0 bir panic'ten
sonra yığını geri sarar, çevrilmiş kütüphane fonksiyonlarını hazırlamalar arasında saklar ve bir
analizin süresini sınırlar (bkz. [`CHANGELOG.md`](CHANGELOG.md)).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, 2026-11-28 günü saat 17:40'taki yeniden başlatmadan beri çalışıyor |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, 902,376 baytlık çalıştırılabilir dosya |
| Karşılaştırılan | crates.io'dan kurulduğu hâliyle `rusterpret` 0.0.3, 758,008 bayt |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin. Son dakikanın yük ortalaması, karşılaştırmanın altı çalıştırmasının başında 0.83 ila 0.88, sonunda 1.05 ila 1.23 idi; bu son değer benchmark'ın kendisidir. Çalıştırmalar sırasında diğer süreçler 0.03 ila 0.04 işlemci kullandı |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her tablo, üç çalıştırmanın en düşük ve en yüksek değerini verir; bir sütun aksini söylemedikçe
milisaniye cinsinden.

### 0.1.0 nasıl karşılaştırıldı

Aynı benchmark, yani 0.1.0 çalışma kopyasının benchmark'ı, dönüşümlü olarak kurulu 0.0.3'e ve yeni
derlemeye karşı çalıştı: 0.0.3, 0.1.0, 0.0.3, 0.1.0, 0.0.3, 0.1.0. `RUSTERPRET_BINARY=<program>` ile
testler, cargo'nun derlediği program yerine o programı başlatır. Her çalıştırmayı bir betik başlattı
ve önceki ölçümlerin yapmadığı üç şey yaptı:

- Son dakikanın yük ortalaması 0.9'un altına düşene kadar bekledi.
- Her çalıştırmadan önce iki sürümün de hazırlanmış standart kütüphanesini sayfa önbelleğinden attı;
  nedenini bir sonraki bölüm verir.
- Makinede çalıştırmaya ait olmayan her sürecin işlemci süresini topladı ve çalıştırmanın süresine
  böldü. Karşılaştırmanın altı çalıştırmasında diğer süreçler 0.03 ila 0.04 işlemci kullandı.

### Sayfa önbelleği her hazırlamayı değiştirir

Analiz süreci, hazırlanmış standart kütüphaneyi her hazırlama için belleğe eşler. Bir hazırlamanın ne
kadar sürdüğü, kütüphanenin dosyalarının sistemin sayfa önbelleğine nasıl girdiğine bağlıdır. Üç durum
aynı benchmark ile ölçüldü; sürüm ve durum başına üç çalıştırma, toplam 15 çalıştırma. 0.0.3 üçüncü
durumda ölçülmedi.

- **Atılmış:** kütüphane çalıştırmadan önce sayfa önbelleğinden atılır (`POSIX_FADV_DONTNEED` ile
  `posix_fadvise`), böylece ona ilk dokunan, sayfa sayfa, analiz süreçleri olur.
- **Yazılmış:** çalıştırmadan önce kütüphanenin klasörü silinir ve sunucu bir kez başlatılır, yani
  kütüphane birkaç saniye önce yazılmış ve hiç atılmamıştır.
- **Atılmış ve okunmuş:** kütüphane çalıştırmadan önce atılır ve sonra bir kez, her dosya baştan sona
  olmak üzere okunur.

"Atılmış", karşılaştırmanın 00:27 ile 00:42 arasındaki altı çalıştırmasıdır. "Yazılmış", 0.1.0 için
00:42 ile 00:49 arasında, 0.0.3 için 01:26 ile 01:34 arasında, "atılmış ve okunmuş" ise 01:34 ile 01:41
arasında ölçüldü. İlk başlatmalar, bir beklemeden sonraki ilk istek ve `endurance` ölçümü bunların
arasında, bellek için olan iki betik ise sonrasında çalıştı. Hiçbir iki ölçüm aynı anda çalışmadı.

Medyanlar:

| Ölçüm | 0.0.3, atılmış | 0.0.3, yazılmış | 0.1.0, atılmış | 0.1.0, yazılmış | 0.1.0, atılmış ve okunmuş |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir sürecin ilk isteği | 34.345 ila 35.123 | 31.823 ila 32.057 | 112.112 ila 116.265 | 106.361 ila 107.288 | 107.240 ila 109.969 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 0.151 ila 0.160 | 0.141 ila 0.171 | 0.152 ila 0.165 | 0.139 ila 0.152 | 0.131 ila 0.180 |
| Düzenlemeden sonraki istek, 7 satırlık program | 19.050 ila 19.446 | 16.686 ila 16.842 | 9.760 ila 9.955 | 9.123 ila 9.255 | 8.935 ila 9.399 |
| Düzenlemeden sonraki istek, 59 satırlık program | 20.713 ila 21.106 | 18.317 ila 18.573 | 11.534 ila 11.820 | 10.800 ila 11.021 | 10.726 ila 11.107 |
| Düzenlemeden sonraki istek, tip hatası | 10.234 ila 10.311 | 8.424 ila 8.598 | 10.222 ila 10.521 | 8.567 ila 8.689 | 8.705 ila 9.109 |
| Düzenlemeden sonraki istek, 196 satırlık program | 56.634 ila 56.786 | 53.418 ila 53.534 | 40.838 ila 41.671 | 37.972 ila 38.359 | 38.160 ila 39.260 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül | 33.656 ila 33.832 | 30.669 ila 31.028 | 29.555 ila 30.086 | 26.539 ila 27.250 | 27.019 ila 27.348 |
| `fib(27)` isteği, yorumlanmış | 33.653 ila 34.076 | 33.288 ila 34.284 | 32.672 ila 33.978 | 33.192 ila 33.874 | 33.460 ila 33.512 |

Sayılar ne söylüyor:

- **Kütüphaneye ilk dokunan analiz süreçleri olduğunda bir hazırlama 0.5 ila 3.7 ms daha yavaştır.**
  0.1.0'da bu, 7 satırlık sayfa için 0.5 ila 0.8 ms, 196 satırlık program için 2.5 ila 3.7 ms;
  0.0.3'te ise 2.2 ila 2.8 ms ve 3.1 ila 3.4 ms'dir. Yeni bir sürecin ilk isteği 0.1.0'da 5 ila 10 ms
  daha yavaştır. Hiçbir şey hazırlamayan bir istek değişmez.
- **Kütüphaneyi bir kez okumak süreyi geri verir.** "Atılmış ve okunmuş" durumu "yazılmış" kadar
  hızlıdır. Demek ki yardımcı olan yazma değil, dosyaların sayfa önbelleğine bütün olarak girmiş
  olmasıdır. İlk kez eşleme üzerinden dokunulan sayfaların neden daha yavaş kaldığı aranmadı.
- **Aşağıdaki 0.1.0 tabloları en yavaş durumu gösterir,** iki sürüm için de; böylece ikisi aynı
  durumda karşılaştırılır.
- **En hızlı durumda sonuç aynıdır:** 7 satırlık sayfa için 16.7 ila 16.8 ms yerine 9.1 ila 9.3 ms,
  196 satırlık program için 53.4 ila 53.5 ms yerine 38.0 ila 38.4 ms ve modüllü sayfa için 30.7 ila
  31.0 ms yerine 26.5 ila 27.3 ms.
- **0.0.3 bölümündeki sayılar iki durumun arasında yer alır.** O bölüm 7 satırlık sayfa için 18.0 ila
  18.3 ms verir; aynı sürüm bu gece 16.7 ila 16.8 ms ve 19.1 ila 19.4 ms sürdü. Kütüphanesi, makine
  yeniden başlatılmadan 70 dakika önce yazılmıştı ve yeniden başlatmadan sonra, bir saatlik testler
  sırasında geri okundu. Aşağıdaki daha önceki denetim, aynı geçmişe sahip başka bir kütüphaneyi yavaş
  durumda buldu: 19.1 ila 19.2 ms. Yani makine yeniden başlatıldıktan sonra bir kütüphane,
  dosyalarının ilk olarak nasıl okunduğuna bağlı olarak iki durumun arasında bir yerdedir. Ne
  "yazılmış" durumundan daha iyidir ne de "atılmış" durumundan daha kötüdür.
- **Rusterpret kütüphaneyi henüz kendisi okumuyor.** Bunu sunucu başlarken yapmak her kurulumu hızlı
  duruma getirirdi. Bu, açık işler arasındadır.

**Aynı etkinin daha önceki bir denetimi.** Temeli sağlamlaştıran oturum bu etkiyle ilk olarak
2026-11-28 akşamı, iki dal birleştirilmeden önce karşılaştı. Onun derlemesi, bir analizin sınırını
içeren ve bir hazırlamaya dokunan başka hiçbir şey içermeyen 0.0.3'tü ve 0.0.3'ün iki milisaniye önünde
çıktı. Küçük bir istemci nedenini denetledi: blok başına 7 satırlık sayfanın 200 düzenlemesi ve
programlar dönüşümlü olarak. Tablo, blokların en düşük ve en yüksek medyanını milisaniye cinsinden
verir.

| Program ve kütüphanesinin durumu | Blok | Medyan |
| --- | ---: | ---: |
| crates.io'dan kurulduğu hâliyle 0.0.3, kütüphane yeniden başlatmadan sonra geri okunmuş | 3 | 19.07 ila 19.22 |
| Çalışma kopyasında derlenmiş 0.0.3, aynı kütüphane | 3 | 19.02 ila 19.28 |
| Sağlamlaştırma dalı, kütüphane dakikalar önce yazılmış | 3 | 16.87 ila 17.36 |
| Alışverişi kendi thread'i yerine istek thread'inde yapan sağlamlaştırma dalı | 3 | 16.84 ila 17.16 |
| Dalın kütüphanesinin taze bir kopyasıyla 0.0.3 | 2 | 16.78 ila 16.86 |
| 0.0.3 kütüphanesinin taze bir kopyasıyla sağlamlaştırma dalı | 2 | 16.91 ila 16.99 |
| Kütüphanesi sayfa önbelleğinden atıldıktan sonra sağlamlaştırma dalı | 2 | 19.20 ila 19.51 |

Neden iki derlemeden hiçbiri değildi: kütüphanenin aynı durumunda ikisi de aynı hızdadır. Sınırın
gerektirdiği, bir analizi bekleyen thread de bu denetimin görebildiği hiçbir şeye mal olmaz.

Yeni yazılmış bir kütüphaneyle yapılan altı çalıştırmanın her birinde, düzenlemeden sonraki tek bir
istek, en son çalışan iki ölçümden birinde, 326 ila 467 ms sürdü. Kütüphanenin atıldığı dokuz
çalıştırmada düzenlemeden sonraki en yavaş istek 135 ms sürdü; bu, 0.0.3'ün bir çalıştırmasındaydı.
Neden aranmadı.

### 0.1.0'da istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.0.3 medyan | 0.0.3 p95 | 0.1.0 medyan | 0.1.0 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 6.373 ila 6.915 | 8.896 ila 9.536 | 6.033 ila 6.191 | 6.758 ila 7.456 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 34.345 ila 35.123 | 48.223 ila 51.887 | 112.112 ila 116.265 | 124.707 ila 132.380 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.151 ila 0.160 | 0.191 ila 0.209 | 0.152 ila 0.165 | 0.180 ila 0.204 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 19.050 ila 19.446 | 20.402 ila 21.199 | 9.760 ila 9.955 | 10.521 ila 11.061 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 20.713 ila 21.106 | 21.882 ila 22.813 | 11.534 ila 11.820 | 12.646 ila 13.742 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 10.234 ila 10.311 | 10.911 ila 14.772 | 10.222 ila 10.521 | 10.977 ila 18.156 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | 56.634 ila 56.786 | 61.743 ila 62.459 | 40.838 ila 41.671 | 46.684 ila 50.298 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | 33.656 ila 33.832 | 38.195 ila 39.180 | 29.555 ila 30.086 | 31.222 ila 36.703 |
| `fib(27)` isteği, yorumlanmış | 30 | 33.653 ila 34.076 | 34.855 ila 35.668 | 32.672 ila 33.978 | 34.963 ila 35.855 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | 0.610 ila 0.638 | 0.627 ila 0.645 | 0.614 ila 0.647 | 0.622 ila 0.651 |
| Adım sınırının durdurduğu istek | 10 | 517.535 ila 536.338 | 531.864 ila 565.359 | 505.310 ila 519.387 | 519.959 ila 555.912 |

Düzenlemeden sonraki en yavaş tekil istek, 7 satırlık programda 23 ila 26 ms, 59 satırlık programda
24 ila 55 ms, modülüyle birlikte sayfada 43 ms ve 196 satırlık programda 58 ila 63 ms sürdü. Her
çalıştırmanın 20 yeni sürecinden ilki, kütüphane sayfa önbelleğinden atılmışken başladı ve ilk isteği
iki sürümde de 0.83 ila 0.92 saniye sürdü. O satırın medyanları ve 95. yüzdelik dilimleri bunu
içermez.

Sayılar ne söylüyor:

- **Küçük bir sayfanın düzenlenmesinden sonraki ilk istek yarısı kadar sürer.** 7 satırlık sayfa için
  19.1 ila 19.4 ms yerine 9.8 ila 10.0 ms, 59 satır için 20.7 ila 21.1 ms yerine 11.5 ila 11.8 ms. Bu
  sayfaların ulaştığı kütüphane fonksiyonları artık yeniden çevrilmiyor.
- **Yol haritasının ilk hedefi küçük sayfalar için tutturuldu, daha büyükler için tutturulamadı.**
  Hedef, tek dosyalık küçük bir programın düzenlenmesi için en fazla 15 ms'lik bir 95. yüzdelik
  dilimdir. Bu değer 7 satır için 10.5 ila 11.1 ms, 59 satır için 12.6 ila 13.7 ms'dir. 196 satırlık
  program için 46.7 ila 50.3 ms, modüllü sayfa için 31.2 ila 36.7 ms'dir.
- **Daha büyük bir sayfa daha az kazanır.** 196 satırlık program 56.6 ila 56.8 ms yerine 40.8 ila
  41.7 ms sürer, yani yüzde 26 ila 28 daha az; modüllü sayfa ise yüzde 11 ila 13 daha az. Geriye
  kalan, derleyicinin sayfa üzerindeki kendi analizi ve sayfanın bir tipini taşıyan fonksiyonların
  çevirisidir; bunlar bir düzenlemenin ötesinde saklanamaz. Değişiklik günlüğü, 0.0.3'ün böyle bir
  hazırlamanın 24 ms'sini kütüphane fonksiyonlarına harcadığını söyler. İstek 24 değil, 15 ila 16 ms
  hızlandı: saklanan fonksiyonları bulmak ve programa vermek, kazanılanın bir kısmına mal olur. Bu
  kısım ayrıca ölçülmedi.
- **Yeni bir sürecin ilk isteği 77 ila 82 ms daha uzun sürer.** Geri sarmayla birlikte her sayfa bir
  panic için yaklaşık 900 kütüphane fonksiyonuna ihtiyaç duyar ve bir analiz süreci bunları başlarken
  bir kez çevirir. Benchmark isteğini port açıldığı anda gönderir, bu yüzden o istek bekler. Aşağıdaki
  tablo, 0.2 saniye sonra gelen bir isteğin beklemediğini ve o zaman 0.0.3'tekinden daha erken
  yanıtlandığını gösterir. En fazla dört tane olan sonraki her analiz süreci aynı bedeli bir kez öder.
- **Yorumlama değişmedi.** `fib(27)`, 33.7 ila 34.1 ms'ye karşılık 32.7 ila 34.0 ms sürer; bu,
  saniyede 187.4 ila 189.7 milyon adıma karşılık 187.9 ila 195.5 milyon adım ve native fonksiyonun
  53 ila 55 katına karşılık 50 ila 55 katı demektir. Aralıklar örtüşür. Geri sarma hiçbir talimat türü
  eklemedi. 0.0.3 bölümü aynı 0.0.3 için 57 ila 66 kat verir. Orada native fonksiyon 0.54 ila 0.60 ms,
  yorumlanan ise 34.1 ila 35.9 ms sürmüştü; burada 0.61 ila 0.64 ms ve 33.7 ila 34.1 ms. Çarpan
  ikisiyle birlikte değişir.
- **Hazırlanmış bir sayfa, bir tip hatası ve sürecin başlangıcı eskisi kadar sürer.**

Adres yazdırıldıktan bir süre sonra gönderilen ilk istek. Her satır, sunucunun
`examples/calculator.rs` ile 15 kez başlatılmasıdır ve 00:52 ile 00:54 arasında ölçüldü. 0.1.0'ın
kütüphanesi "yazılmış", 0.0.3'ünki ise "atılmış" durumdaydı; yani iki sürüm burada aynı durumda değil.
Tablo, tek bir sürümün satırları arasındaki fark için var:

| İlk istekten önceki bekleme | 0.0.3 medyan | 0.0.3 en düşük ve en yüksek | 0.1.0 medyan | 0.1.0 en düşük ve en yüksek |
| --- | ---: | ---: | ---: | ---: |
| yok | 34.6 | 33.2 ila 789.4 | 107.5 | 103.7 ila 110.7 |
| 0.2 saniye | 30.7 | 29.3 ila 32.6 | 21.6 | 19.8 ila 23.4 |
| 0.5 saniye | 30.7 | 28.5 ila 31.1 | 22.5 | 20.1 ila 31.6 |
| 1.0 saniye | 30.3 | 29.3 ila 32.3 | 23.1 | 20.6 ila 35.4 |

### 0.1.0'da sıradan sayfalar

Projenin test programları ve kabul örneği: her biri `x=39` ile hazırlanmış bir sayfa olarak ve test
sürecinin içine native olarak derlenmiş aynı fonksiyon olarak, 300 ms ısınmadan sonra çalıştırma
başına 2,000 kez ölçüldü. Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım, 0.0.3 | İstek başına adım, 0.1.0 | 0.0.3 medyan | 0.1.0 medyan | 0.1.0 p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 8 | 8 | 0.127 ila 0.174 | 0.131 ila 0.156 | 0.145 ila 0.196 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 4,541 | 0.192 ila 0.206 | 0.211 ila 0.215 | 0.230 ila 0.304 | 0.32 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,354 | 9,518 | 0.291 ila 0.330 | 0.285 ila 0.312 | 0.310 ila 0.468 | 0.49 ila 0.53 |
| `abstractions.rs` | 196 | 24,777 | 25,233 | 0.347 ila 0.353 | 0.353 ila 0.356 | 0.392 ila 0.584 | 1.27 ila 1.33 |
| `shapes.rs` | 169 | 25,689 | 26,086 | 0.338 ila 0.339 | 0.342 ila 0.353 | 0.542 ila 0.570 | 1.64 ila 1.72 |
| `numbers.rs` | 72 | 34,769 | 35,254 | 0.422 ila 0.432 | 0.425 ila 0.441 | 0.467 ila 0.495 | 1.82 ila 1.93 |
| `system.rs` | 101 | 38,685 ila 38,691 | 39,225 ila 39,413 | 0.449 ila 0.500 | 0.458 ila 0.485 | 0.519 ila 0.540 | 1.26 ila 1.31 |
| `details.rs` | 212 | 81,428 | 82,898 | 0.775 ila 0.791 | 0.785 ila 0.800 | 0.913 ila 0.952 | 4.27 ila 4.56 |
| `collections.rs` | 127 | 128,270 | 130,466 | 0.999 ila 1.038 | 0.980 ila 1.030 | 1.022 ila 1.152 | 5.07 ila 5.25 |
| `math.rs` | 189 | 387,589 | 392,109 | 3.170 ila 3.236 | 3.200 ila 3.235 | 4.091 ila 4.375 | 23.94 ila 25.52 |
| `integers.rs` | 214 | 1,128,705 | 1,148,522 | 8.534 ila 8.668 | 8.452 ila 8.633 | 9.606 ila 9.875 | 81.23 ila 85.45 |

Sayılar ne söylüyor:

- **Hazırlanmış bir sayfa 0.0.3'teki kadar hızlı yanıt verir.** Her programda iki aralık ya örtüşür
  ya da birbirine 0.01 ms'den yakındır.
- **En küçüğü dışındaki her program yüzde 1.2 ila 1.9 daha fazla adım yürütür.** Bir panic geçerken
  temizleyecek bir şeyi olan bir çağrıyı bir adım daha izler: iniş yerinin ötesine atlama. Adım sınırı
  bunu sayar. `fib(27)` ve en küçük sayfa içinde böyle bir çağrı yoktur ve bunlar eskisi gibi
  6,356,207 ve 8 adım yürütür.
- **Native Rust'a göre hiçbir şey değişmedi.** Aynı çalıştırmanın en küçük sayfası çıkarıldığında
  programların sekizi, native fonksiyonlarından 99 ila 263 kat daha yavaştır. 0.0.3 aynı
  çalıştırmalarda 96 ila 267 kat daha yavaştı. En küçük iki programda iki isteğin farkı 0.06 ila
  0.18 ms'dir ve iyi ölçülemeyecek kadar küçüktür.

### İlk başlatma ve boyut

| Ölçüm | 0.0.3 | 0.1.0 |
| --- | ---: | ---: |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; dönüşümlü olarak üçer başlatma | 14.30 ila 14.47 s | 14.26 ila 14.48 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | 101,631,104 bayt, `du` sayımıyla 98 MB | 104,683,038 bayt, `du` sayımıyla 100 MB |
| Release çalıştırılabilir dosyası | çalışma kopyasında 757,920 bayt, kurulduğu hâliyle 758,008 bayt | 902,376 bayt |
| temiz bir target dizininden `cargo build --release` | 3.41 s | 3.89 s |
| standart kütüphane önceden hazırlanmışken `cargo test` | 38 test, yaklaşık 26 s | 45 test, yaklaşık 26 s |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 30.8 ila 31.0 MiB | 34.3 ila 36.2 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 28.8 ila 28.9 MiB | 34.4 ila 36.3 MiB |

İlk başlatma, kütüphane artık `test` crate'ini içerdiği hâlde eskisi kadar sürer. Çalıştırılabilir
dosya yüzde 19 daha büyük. Sunucunun yerleşik belleği 3 ila 8 MiB daha yüksek. Hazırlanmış bir program
eskisinden daha büyüktür, çünkü bir panic'in kütüphane fonksiyonlarını taşır; bunlar yaklaşık 900
tanedir. Bunun farkın ne kadarını açıkladığı ölçülmedi. 2,000 hazırlama boyunca sunucu, üç
çalıştırmanın her birinde hazırlama başına 0.05 KiB büyüdü; bu, toplamda 0.1 MiB eder. 0.0.3'ün
derleme süresi ve test süresi, kendi bölümü için ölçülenlerdir.

### Dört istemciyle ve meşgul bir makinede hazırlamalar

```console
$ cargo test --release --test acceptance endurance -- --ignored --nocapture
```

Yok sayılan `endurance` testi 196 satırlık bir programı (`abstractions.rs`) tekrar tekrar düzenler ve
ister; böylece her istek bir hazırlamadır. 00:54 ile 01:25 arasında üç kez çalıştı; her çalıştırmadan
önce kütüphane sayfa önbelleğinden atıldı. "Meşgul", ölçüm sırasında işlemci başına bir sürecin, yani
32 sürecin sonsuz bir döngü çalıştırdığı anlamına gelir.

| Ölçüm | Çalıştırma başına örnek sayısı | En düşük | Medyan | p95 | En yüksek |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yeni bir analiz sürecinin ilk hazırlaması | 20 | 149.653 ila 151.417 | 155.689 ila 158.294 | 167.526 ila 175.560 | 984.345 ila 1041.829 |
| Hazırlama, bir istemci, sakin makine | 300 | 38.540 ila 39.454 | 41.735 ila 41.832 | 48.052 ila 48.460 | 61.470 ila 63.125 |
| Hazırlama, dört sayfada dört istemci, sakin makine | 1200 | 35.846 ila 36.514 | 42.156 ila 42.624 | 50.879 ila 52.665 | 62.538 ila 70.219 |
| Hazırlama, bir istemci, her işlemci meşgul | 300 | 63.875 ila 86.790 | 113.953 ila 114.878 | 138.090 ila 139.015 | 151.893 ila 157.964 |
| Hazırlama, dört sayfada dört istemci, her işlemci meşgul | 1200 | 57.642 ila 69.433 | 114.128 ila 115.124 | 136.979 ila 138.857 | 153.679 ila 158.295 |

Sayılar ne söylüyor:

- **Dört istemci birbirini yavaşlatmaz.** Her birinin kendi analiz süreci vardır ve medyan, tek
  istemcideki 41.7 ila 41.8 ms'ye karşılık 42.2 ila 42.6 ms'dir.
- **Meşgul bir makinede bir hazırlama 2.7 ila 2.8 kat uzun sürer,** yani 114 ila 115 ms; 4,500
  hazırlamanın en yavaşı 158 ms sürdü.
- **Hepsinin en yavaş hazırlaması 1.04 saniye sürdü.** Bu, her çalıştırmanın ilk hazırlamasıdır; o
  sırada kütüphane sayfa önbelleğinde değildir ve diskten okunur.
- **Bir analizin sınırı buna göre ölçülür.** Varsayılan 30 saniye, bu ölçümün en yavaş hazırlamasının
  28 katından, meşgul bir makinedeki en yavaş hazırlamanın da 180 katından fazladır.
- **Yeni bir analiz süreci bu programın ilk hazırlaması için 156 ila 158 ms'ye ihtiyaç duyar,**
  sonraki her hazırlama ise 42 ms sürer. Önce bir panic'in kütüphane fonksiyonlarını, sonra da ilk kez
  programın ulaştıklarını çevirir.

### Çok sayıda hazırlama boyunca bellek

Yol haritası, çok sayıda düzenleme boyunca sunucunun ve bütün analiz süreçlerinin belleğini istiyordu.
Buna üç ölçüm yanıt verir. Hepsi her sürecin yerleşik boyutunu ve `/proc/<pid>/smaps_rollup` içinden
anonim belleğini okur; anonim bellek, bir sürecin dosyalarla ya da başka süreçlerle paylaşmadığı
bellektir.

**`endurance` ölçümü,** üç çalıştırma: bir istemciyle tek bir sayfanın 5,001 hazırlaması, sonra dört
istemciyle dört sayfanın 20,004 hazırlaması. MiB cinsinden:

| Hazırlama | İstemci | Sunucu | Analiz süreçleri | Her analiz süreci | Bütün süreçler birlikte | Bütün süreçlerin anonim belleği |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.5 ila 27.6 | 1 | 122.9 ila 124.1 | 150.5 ila 151.6 | 26.9 ila 27.2 |
| 1 | 1 | 31.1 | 1 | 117.2 ila 117.4 | 148.2 ila 148.5 | 55.4 ila 55.8 |
| 1,001 | 1 | 34.5 | 1 | 126.3 ila 126.4 | 160.8 ila 160.9 | 67.8 ila 67.9 |
| 3,001 | 1 | 34.5 | 1 | 126.4 ila 126.5 | 160.9 ila 161.0 | 67.9 ila 68.0 |
| 5,001 | 1 | 34.5 | 1 | 126.5 | 161.0 | 67.9 ila 68.0 |
| 4 | 4 | 40.8 ila 40.9 | 4 | 106.1 ila 117.4 | 477.0 ila 487.9 | 178.2 ila 189.5 |
| 4,004 | 4 | 46.2 ila 49.5 | 4 | 120.3 ila 156.9 | 586.7 ila 618.3 | 286.9 ila 318.8 |
| 12,004 | 4 | 49.2 ila 50.5 | 4 | 132.4 ila 157.1 | 617.3 ila 641.3 | 317.4 ila 341.8 |
| 20,004 | 4 | 45.3 ila 52.7 | 4 | 131.5 ila 157.1 | 613.2 ila 658.3 | 313.2 ila 358.3 |

**Daha uzun bir çalıştırma,** çünkü `endurance` ölçümünün üçüncü çalıştırması bloktan bloğa yükseldi
(587, 611, 630, 644 ve 658 MiB) ve 20,004 hazırlama bunun nerede bittiğini gösteremedi. Bir betik aynı
düzenlemeleri dört sayfada dört istemciyle 100,000 hazırlama boyunca, 1,010 saniyede yaptı ve belleği
her 4,000 hazırlamadan sonra okudu. 0.0.3 aynısını 20,000 hazırlama boyunca çalıştırdı. MiB cinsinden:

| Hazırlama | 0.0.3, bütün süreçler birlikte | 0.1.0, sunucu | 0.1.0, her analiz süreci | 0.1.0, bütün süreçler birlikte | 0.1.0, anonim bellek |
| ---: | ---: | ---: | --- | ---: | ---: |
| 4,000 | 526.7 | 50.1 | 132.3 ila 151.7 | 612.6 | 312.7 |
| 20,000 | 610.3 | 52.6 | 132.6 ila 152.0 | 637.7 | 337.8 |
| 40,000 | çalıştırılmadı | 53.9 | 135.9 ila 152.8 | 645.2 | 345.1 |
| 60,000 | çalıştırılmadı | 52.4 | 132.6 ila 153.5 | 623.1 | 323.1 |
| 80,000 | çalıştırılmadı | 50.1 | 149.9 ila 153.6 | 658.1 | 358.0 |
| 100,000 | çalıştırılmadı | 51.6 | 144.4 ila 151.9 | 644.4 | 344.3 |
| 25 okumanın tamamının en düşüğü ve en yükseği | | 47.5 ila 53.9 | 132.3 ila 153.7 | 612.6 ila 660.1 | 312.7 ila 360.0 |

**Çok sayfa,** çünkü bir analiz süreci en son hazırladığı on altı sayfanın her biri için çevrilmiş
kütüphane fonksiyonlarını saklar, sunucu da her sayfanın hazırlanmış programını saklar. Bir betik, test
programlarının dokuzundan oluşturulmuş 24 sayfalık bir klasörü sundu, her sayfayı bir kez istedi, sonra
her sayfayı iki kez daha düzenleyip istedi; hepsi tek bir istemciyle ve dolayısıyla tek bir analiz
süreciyle. MiB cinsinden anonim bellek:

| Hazırlanan sayfa | 0.0.3, analiz süreci | 0.0.3, sunucu | 0.1.0, analiz süreci | 0.1.0, sunucu |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 20.8 | 5.4 | 45.1 | 6.9 |
| 4 | 35.4 | 8.8 | 62.3 | 15.2 |
| 8 | 40.5 | 13.9 | 74.3 | 26.1 |
| 16 | 71.4 | 24.2 | 99.3 | 49.2 |
| 24 | 74.6 | 33.6 | 108.0 | 71.3 |
| 24, her sayfa bir kez düzenlendikten sonra | 74.6 | 37.7 | 127.9 | 78.5 |
| 24, her sayfa iki kez düzenlendikten sonra | 70.9 | 38.0 | 130.4 | 79.3 |

Sayılar ne söylüyor:

- **5,000 kez düzenlenen tek bir sayfa belleğe mal olmaz.** İlk bin hazırlamadan sonra sunucu
  34.5 MiB'ta, analiz süreci 126.3 ila 126.5 MiB'ta kalır.
- **Dört istemciyle bellek bir bandın içinde hareket eder ve onu terk etmez.** 100,000 hazırlama
  boyunca bütün süreçler birlikte 613 ile 660 MiB arasında bellek kullandı ve son okuma, 644 MiB,
  36,000 hazırlamadan sonraki okumadan düşüktür. Her analiz süreci 132 ile 154 MiB arasında,
  `endurance` ölçümünün üç çalıştırmasında ise 157 MiB'a kadar hareket eder. `endurance` ölçümünün
  üçüncü çalıştırmasındaki yükseliş, o banda giden yoldu.
- **Bu belleğin çoğu Rusterpret'ın değil, derleyicinindir.** Hazırlamalar arasında hiçbir şey
  saklamayan 0.0.3, aynı çalıştırmada 527 ila 610 MiB kullandı ve 20,000 hazırlamadan sonra hâlâ
  yükseliyordu. 0.1.0, 27 ila 86 MiB daha fazlasına ihtiyaç duyar.
- **0.1.0'ın bir analiz süreci, 0.0.3'ünkinden yaklaşık 25 ila 60 MiB daha fazla kendi belleğini
  tutar,** sayfa sayısına göre: tek sayfayla 21 MiB'a karşılık 45 MiB, hepsi iki kez düzenlenmiş
  24 sayfayla 71 MiB'a karşılık 130 MiB. 24 sayfayla, her sayfa bir kez düzenlendikten sonra 128 MiB'a,
  ikinci kezden sonra 130 MiB'a ulaştı; yani düzleşir: en fazla on altı sayfanın kütüphane
  fonksiyonlarını saklar.
- **Sunucu hazırlanmış her sayfa için 2.8 MiB'a ihtiyaç duyar; 0.0.3'te bu 1.2 MiB idi.** 24 sayfayla
  bu, 34 MiB yerine 71 MiB eder. Hazırlanmış bir program artık bir panic'in kütüphane fonksiyonlarını,
  yaklaşık 900 tanesini taşır ve her sayfanın kendi programı vardır. Hepsi açılmış yüz sayfalık bir
  site sunucuda yaklaşık 280 MiB gerektirirdi. Bu hesaplandı, ölçülmedi.
- **Ölçülmeyenler:** dörtten fazla istemci, 24'ten fazla sayfa ve birkaç saatlik bir çalıştırma.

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
