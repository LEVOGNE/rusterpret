import sys
import textwrap
from pathlib import Path


class Wording:
    TEXTS = {
        "": {
            "intro": "Measured on 2026-12-19 on the Linux machine described under 0.0.3, with the same toolchain as 0.1.22. What changed concerns a request that fails: every function of a page and of a local library carries the place of each of its instructions, every call notes where it was made, and a request that fails builds the member `error` with its chain of calls. A request that answers takes the way it took before, with one more store per call. 0.1.23 is compared with 0.1.22 as installed from crates.io, in turn in the benchmark and the phases `pause` and `pages`, where `measure.py` runs both programs, and in turn on pages that fail at every request, with `errors.py`.",
            "phases": "Every phase was measured with `measure.py` of the repository on the commit `{commit}`, from a worktree of its own in which nothing was edited, and while it ran the developer built and tested nothing; the commits after it change documents only. Every table gives the lowest and the highest value of three runs, in milliseconds unless a column says otherwise, except the table of the one-time setup, with one value per run, the table of the phase `pause`, with 15 starts per line, and the one with 24 pages, with one run per version. The prepared libraries were dropped from the page cache before every run of the benchmark. The phases `written`, `older_written`, `reread`, `starts`, `long` and `endurance` were not run. A first pass, begun on `a07c2e6`, was stopped and thrown away, because the developer built and ran tests while it measured. Two passes on `c2b8dc0` showed that the first request after a change of a page took 2.6 ms longer than with 0.1.22; the cause was corrected in `{commit}` (`research/2026-12-19-0.1.23/regression/`), and this pass ran after it. The raw output is in `research/2026-12-19-0.1.23/measurement/`.",
            "requests": "The benchmark of `tests/acceptance.rs`, three runs against 0.1.22 and three against 0.1.23, in turn. Another user's process kept one processor busy during the whole pass, both programs alike. Where the two programs lie apart beyond the spread of their runs, the changelog of 0.1.23 names the line.",
            "crates": "The project of the first crate, `strsim` 0.11.1 from a directory source: the phase `crates` of the pass, with 0.1.23 alone. The same table of 0.1.22 was measured in its own pass and is above; the two were not run in turn this time.",
            "install": "A fresh installation of the checkout at `{commit}`, three runs: rustup, the toolchain, `cargo install`, the first start and then the requests of two pages.",
            "failing_head": "### A request that fails in 0.1.23",
            "failing": "Pages that fail at every request beside one that answers, each asked through the browser's way and through the HTTP API, 0.1.22 as installed and 0.1.23 in turn, three passes with `research/2026-12-19-0.1.23/errors.py`: 2,000 calls of a page in a pass, 200 of the last one. `fine` answers. `short` overflows in a function `run` calls. `chained` overflows below 100 nested calls. `deep` calls itself until the limit of 1,000 calls. The table gives the lowest and the highest value of the three passes; the bytes are those of the whole answer, which through the HTTP API holds the member `error` in 0.1.23.",
            "failing_table": ["Page", "Way", "Status", "Bytes, 0.1.22", "Bytes, 0.1.23", "0.1.22 median", "0.1.23 median", "0.1.23 p95", "Requests per second, 0.1.22", "Requests per second, 0.1.23"],
            "ways": {"browser": "Browser: GET", "api": "HTTP API: run"},
        },
        "de": {
            "intro": "Gemessen am 2026-12-19 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie 0.1.22. Was sich geändert hat, betrifft eine Anfrage, die scheitert: Jede Funktion einer Seite und einer lokalen Bibliothek trägt den Ort jedes ihrer Befehle, jeder Aufruf merkt sich, wo er gemacht wurde, und eine scheiternde Anfrage baut das Glied `error` mit ihrer Aufrufkette. Eine Anfrage, die antwortet, nimmt den Weg wie bisher, mit einem Speichervorgang mehr je Aufruf. 0.1.23 wird mit 0.1.22 verglichen, wie von crates.io installiert, im Wechsel im Benchmark und in den Phasen `pause` und `pages`, in denen `measure.py` beide Programme ausführt, und im Wechsel auf Seiten, die bei jeder Anfrage scheitern, mit `errors.py`.",
            "phases": "Jede Phase wurde mit `measure.py` des Repositorys auf dem Commit `{commit}` gemessen, aus einem eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie lief, hat der Entwickler nichts gebaut und nichts getestet; die Commits danach ändern nur Dokumente. Jede Tabelle nennt den niedrigsten und den höchsten Wert aus drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes sagt, außer der Tabelle der einmaligen Einrichtung, mit einem Wert je Lauf, der Tabelle der Phase `pause`, mit 15 Starts je Zeile, und der mit 24 Seiten, mit einem Lauf je Version. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks aus dem Seitencache entfernt. Die Phasen `written`, `older_written`, `reread`, `starts`, `long` und `endurance` liefen nicht. Ein erster Durchgang, auf `a07c2e6` begonnen, wurde abgebrochen und verworfen, weil der Entwickler baute und Tests laufen ließ, während er maß. Zwei Durchgänge auf `c2b8dc0` zeigten, dass die erste Anfrage nach einer Änderung einer Seite 2.6 ms länger dauerte als mit 0.1.22; die Ursache wurde in `{commit}` behoben (`research/2026-12-19-0.1.23/regression/`), und dieser Durchgang lief danach. Die Rohausgabe liegt in `research/2026-12-19-0.1.23/measurement/`.",
            "requests": "Der Benchmark aus `tests/acceptance.rs`, drei Läufe gegen 0.1.22 und drei gegen 0.1.23, im Wechsel. Der Prozess eines anderen Nutzers hielt während des ganzen Durchgangs einen Prozessor beschäftigt, für beide Programme gleich. Wo die beiden Programme über die Streuung ihrer Läufe hinaus auseinanderliegen, nennt der Changelog von 0.1.23 die Zeile.",
            "crates": "Das Projekt des ersten Crates, `strsim` 0.11.1 aus einer Verzeichnisquelle: die Phase `crates` des Durchgangs, mit 0.1.23 allein. Dieselbe Tabelle von 0.1.22 wurde in deren eigenem Durchgang gemessen und steht weiter oben; im Wechsel liefen die beiden diesmal nicht.",
            "install": "Eine frische Installation des Checkouts auf `{commit}`, drei Läufe: rustup, die Toolchain, `cargo install`, der erste Start und dann die Anfragen zweier Seiten.",
            "failing_head": "### Eine Anfrage, die scheitert, in 0.1.23",
            "failing": "Seiten, die bei jeder Anfrage scheitern, neben einer, die antwortet, jede über den Weg des Browsers und über die HTTP-API angefragt, 0.1.22 wie installiert und 0.1.23 im Wechsel, drei Durchgänge mit `research/2026-12-19-0.1.23/errors.py`: 2,000 Aufrufe einer Seite je Durchgang, 200 der letzten. `fine` antwortet. `short` läuft in einer Funktion über, die `run` aufruft. `chained` läuft unter 100 verschachtelten Aufrufen über. `deep` ruft sich selbst auf, bis zur Grenze von 1,000 Aufrufen. Die Tabelle nennt den niedrigsten und den höchsten Wert der drei Durchgänge; die Bytes sind die der ganzen Antwort, die über die HTTP-API in 0.1.23 das Glied `error` enthält.",
            "failing_table": ["Seite", "Weg", "Status", "Bytes, 0.1.22", "Bytes, 0.1.23", "0.1.22 Median", "0.1.23 Median", "0.1.23 p95", "Anfragen pro Sekunde, 0.1.22", "Anfragen pro Sekunde, 0.1.23"],
            "ways": {"browser": "Browser: GET", "api": "HTTP-API: run"},
        },
        "es": {
            "intro": "Medido el 2026-12-19 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.22. Lo que cambió concierne a una petición que falla: cada función de una página y de una biblioteca local lleva el lugar de cada una de sus instrucciones, cada llamada anota dónde se hizo, y una petición que falla construye el miembro `error` con su cadena de llamadas. Una petición que responde toma el camino de antes, con un almacenamiento más por llamada. La 0.1.23 se compara con la 0.1.22 tal como se instala desde crates.io, por turnos en el benchmark y en las fases `pause` y `pages`, donde `measure.py` ejecuta ambos programas, y por turnos sobre páginas que fallan en cada petición, con `errors.py`.",
            "phases": "Cada fase se midió con `measure.py` del repositorio sobre el commit `{commit}`, desde un árbol de trabajo propio en el que no se editó nada, y mientras corría el desarrollador no compiló ni probó nada; los commits posteriores solo cambian documentos. Cada tabla da el valor más bajo y el más alto de tres ejecuciones, en milisegundos salvo que una columna diga otra cosa, excepto la tabla de la preparación única, con un valor por ejecución, la tabla de la fase `pause`, con 15 arranques por línea, y la de 24 páginas, con una ejecución por versión. Las bibliotecas preparadas se sacaron de la caché de páginas antes de cada ejecución del benchmark. Las fases `written`, `older_written`, `reread`, `starts`, `long` y `endurance` no se ejecutaron. Una primera pasada, empezada sobre `a07c2e6`, se detuvo y se desechó, porque el desarrollador compiló y ejecutó pruebas mientras medía. Dos pasadas sobre `c2b8dc0` mostraron que la primera petición después de un cambio de una página tardaba 2.6 ms más que con la 0.1.22; la causa se corrigió en `{commit}` (`research/2026-12-19-0.1.23/regression/`), y esta pasada corrió después. La salida en bruto está en `research/2026-12-19-0.1.23/measurement/`.",
            "requests": "El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.22 y tres contra la 0.1.23, por turnos. El proceso de otro usuario mantuvo ocupado un procesador durante toda la pasada, igual para los dos programas. Donde los dos programas quedan separados más allá de la dispersión de sus ejecuciones, el registro de cambios de la 0.1.23 nombra la línea.",
            "crates": "El proyecto del primer crate, `strsim` 0.11.1 desde una fuente de directorio: la fase `crates` de la pasada, con la 0.1.23 sola. La misma tabla de la 0.1.22 se midió en su propia pasada y está más arriba; esta vez las dos no corrieron por turnos.",
            "install": "Una instalación nueva del checkout en `{commit}`, tres ejecuciones: rustup, la toolchain, `cargo install`, el primer arranque y después las peticiones de dos páginas.",
            "failing_head": "### Una petición que falla en la 0.1.23",
            "failing": "Páginas que fallan en cada petición junto a una que responde, cada una pedida por la vía del navegador y por la API HTTP, la 0.1.22 tal como se instala y la 0.1.23 por turnos, tres pasadas con `research/2026-12-19-0.1.23/errors.py`: 2,000 llamadas de una página por pasada, 200 de la última. `fine` responde. `short` se desborda en una función que `run` llama. `chained` se desborda bajo 100 llamadas anidadas. `deep` se llama a sí misma hasta el límite de 1,000 llamadas. La tabla da el valor más bajo y el más alto de las tres pasadas; los bytes son los de la respuesta entera, que por la API HTTP contiene el miembro `error` en la 0.1.23.",
            "failing_table": ["Página", "Vía", "Estado", "Bytes, 0.1.22", "Bytes, 0.1.23", "0.1.22 mediana", "0.1.23 mediana", "0.1.23 p95", "Peticiones por segundo, 0.1.22", "Peticiones por segundo, 0.1.23"],
            "ways": {"browser": "Navegador: GET", "api": "API HTTP: run"},
        },
        "fr": {
            "intro": "Mesuré le 2026-12-19 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.22. Ce qui a changé concerne une requête qui échoue : chaque fonction d'une page et d'une bibliothèque locale porte le lieu de chacune de ses instructions, chaque appel note où il a été fait, et une requête qui échoue construit le membre `error` avec sa chaîne d'appels. Une requête qui répond prend le chemin d'avant, avec un stockage de plus par appel. La 0.1.23 est comparée à la 0.1.22 telle qu'installée depuis crates.io, à tour de rôle dans le benchmark et dans les phases `pause` et `pages`, où `measure.py` lance les deux programmes, et à tour de rôle sur des pages qui échouent à chaque requête, avec `errors.py`.",
            "phases": "Chaque phase a été mesurée avec `measure.py` du dépôt sur le commit `{commit}`, depuis un arbre de travail à elle où rien n'a été édité, et tant qu'elle tournait le développeur n'a rien compilé ni testé ; les commits suivants ne changent que des documents. Chaque table donne la valeur la plus basse et la plus haute de trois exécutions, en millisecondes sauf si une colonne dit autre chose, sauf la table de la mise en place unique, avec une valeur par exécution, la table de la phase `pause`, avec 15 démarrages par ligne, et celle des 24 pages, avec une exécution par version. Les bibliothèques préparées ont été retirées du cache de pages avant chaque exécution du benchmark. Les phases `written`, `older_written`, `reread`, `starts`, `long` et `endurance` n'ont pas tourné. Une première passe, commencée sur `a07c2e6`, a été arrêtée et jetée, parce que le développeur compilait et lançait des tests pendant qu'elle mesurait. Deux passes sur `c2b8dc0` ont montré que la première requête après un changement d'une page prenait 2.6 ms de plus qu'avec la 0.1.22 ; la cause a été corrigée dans `{commit}` (`research/2026-12-19-0.1.23/regression/`), et cette passe a tourné après. La sortie brute est dans `research/2026-12-19-0.1.23/measurement/`.",
            "requests": "Le benchmark de `tests/acceptance.rs`, trois exécutions contre la 0.1.22 et trois contre la 0.1.23, à tour de rôle. Le processus d'un autre utilisateur a occupé un processeur pendant toute la passe, pour les deux programmes de la même façon. Là où les deux programmes s'écartent au-delà de la dispersion de leurs exécutions, le journal des modifications de la 0.1.23 nomme la ligne.",
            "crates": "Le projet du premier crate, `strsim` 0.11.1 depuis une source de répertoire : la phase `crates` de la passe, avec la 0.1.23 seule. La même table de la 0.1.22 a été mesurée dans sa propre passe et se trouve plus haut ; cette fois les deux n'ont pas tourné à tour de rôle.",
            "install": "Une installation neuve du checkout à `{commit}`, trois exécutions : rustup, la toolchain, `cargo install`, le premier démarrage puis les requêtes de deux pages.",
            "failing_head": "### Une requête qui échoue dans la 0.1.23",
            "failing": "Des pages qui échouent à chaque requête à côté d'une qui répond, chacune demandée par la voie du navigateur et par l'API HTTP, la 0.1.22 telle qu'installée et la 0.1.23 à tour de rôle, trois passes avec `research/2026-12-19-0.1.23/errors.py` : 2,000 appels d'une page par passe, 200 de la dernière. `fine` répond. `short` déborde dans une fonction que `run` appelle. `chained` déborde sous 100 appels imbriqués. `deep` s'appelle elle-même jusqu'à la limite de 1,000 appels. La table donne la valeur la plus basse et la plus haute des trois passes ; les octets sont ceux de la réponse entière, qui par l'API HTTP contient le membre `error` dans la 0.1.23.",
            "failing_table": ["Page", "Voie", "Statut", "Octets, 0.1.22", "Octets, 0.1.23", "Médiane 0.1.22", "Médiane 0.1.23", "0.1.23 p95", "Requêtes par seconde, 0.1.22", "Requêtes par seconde, 0.1.23"],
            "ways": {"browser": "Navigateur : GET", "api": "API HTTP : run"},
        },
        "tr": {
            "intro": "2026-12-19'da, 0.0.3 altında anlatılan Linux makinesinde, 0.1.22 ile aynı toolchain'le ölçüldü. Değişen, başarısız olan bir istekle ilgilidir: bir sayfanın ve yerel bir kütüphanenin her işlevi, komutlarının her birinin yerini taşır, her çağrı nerede yapıldığını not eder ve başarısız olan bir istek, çağrı zinciriyle birlikte `error` üyesini kurar. Yanıt veren bir istek eskisi gibi aynı yolu izler, çağrı başına bir saklama fazlasıyla. 0.1.23, crates.io'dan kurulduğu haliyle 0.1.22 ile karşılaştırılır; `measure.py` iki programı da çalıştırdığı benchmark'ta ve `pause` ile `pages` aşamalarında sırayla, her istekte başarısız olan sayfalarda da `errors.py` ile sırayla.",
            "phases": "Her aşama, deponun `measure.py` betiğiyle `{commit}` commit'i üzerinde, içinde hiçbir şeyin düzenlenmediği kendi çalışma ağacından ölçüldü ve çalıştığı sürece geliştirici hiçbir şey derlemedi ve test etmedi; sonraki commit'ler yalnızca belgeleri değiştirir. Her tablo, bir sütun başka türlü söylemedikçe milisaniye cinsinden, üç çalıştırmanın en düşük ve en yüksek değerini verir; çalıştırma başına bir değer içeren tek seferlik kurulum tablosu, satır başına 15 başlatma içeren `pause` aşamasının tablosu ve sürüm başına bir çalıştırma içeren 24 sayfalı tablo dışında. Hazırlanan kütüphaneler benchmark'ın her çalıştırmasından önce sayfa önbelleğinden atıldı. `written`, `older_written`, `reread`, `starts`, `long` ve `endurance` aşamaları çalıştırılmadı. `a07c2e6` üzerinde başlayan ilk geçiş durduruldu ve atıldı, çünkü geliştirici o ölçerken derleme yaptı ve test çalıştırdı. `c2b8dc0` üzerindeki iki geçiş, bir sayfanın değişikliğinden sonraki ilk isteğin 0.1.22'ye göre 2.6 ms daha uzun sürdüğünü gösterdi; neden `{commit}` içinde düzeltildi (`research/2026-12-19-0.1.23/regression/`) ve bu geçiş ondan sonra çalıştı. Ham çıktı `research/2026-12-19-0.1.23/measurement/` içindedir.",
            "requests": "`tests/acceptance.rs` benchmark'ı, sırayla 0.1.22'ye karşı üç ve 0.1.23'e karşı üç çalıştırma. Başka bir kullanıcının süreci tüm geçiş boyunca bir işlemciyi meşgul tuttu, iki program için de aynı biçimde. İki programın, çalıştırmalarının yayılımının ötesinde ayrıldığı yerde 0.1.23'ün değişiklik günlüğü satırı adlandırır.",
            "crates": "İlk crate'in projesi, bir dizin kaynağından `strsim` 0.11.1: geçişin `crates` aşaması, yalnızca 0.1.23 ile. 0.1.22'nin aynı tablosu kendi geçişinde ölçüldü ve yukarıdadır; bu kez ikisi sırayla çalıştırılmadı.",
            "install": "`{commit}` üzerindeki checkout'un sıfırdan kurulumu, üç çalıştırma: rustup, toolchain, `cargo install`, ilk başlatma ve ardından iki sayfanın istekleri.",
            "failing_head": "### 0.1.23'te başarısız olan bir istek",
            "failing": "Her istekte başarısız olan sayfalar, yanıt veren bir sayfanın yanında; her biri tarayıcının yolundan ve HTTP API üzerinden istendi, kurulduğu haliyle 0.1.22 ve 0.1.23 sırayla, `research/2026-12-19-0.1.23/errors.py` ile üç geçiş: geçiş başına bir sayfanın 2,000 çağrısı, sonuncusunun 200 çağrısı. `fine` yanıt verir. `short`, `run` işlevinin çağırdığı bir işlevde taşar. `chained`, iç içe 100 çağrının altında taşar. `deep`, 1,000 çağrı sınırına kadar kendini çağırır. Tablo üç geçişin en düşük ve en yüksek değerini verir; baytlar, HTTP API üzerinden 0.1.23'te `error` üyesini içeren tüm yanıtın baytlarıdır.",
            "failing_table": ["Sayfa", "Yol", "Durum", "Bayt, 0.1.22", "Bayt, 0.1.23", "0.1.22 medyan", "0.1.23 medyan", "0.1.23 p95", "Saniyedeki istek, 0.1.22", "Saniyedeki istek, 0.1.23"],
            "ways": {"browser": "Tarayıcı: GET", "api": "HTTP API: run"},
        },
        "ar": {
            "intro": "قيس في 2026-12-19 على جهاز Linux الموصوف تحت 0.0.3، بالـ toolchain نفسه كما في 0.1.22. ما تغيّر يخصّ الطلب الذي يفشل: كل دالة من صفحة ومن مكتبة محلية تحمل مكان كل تعليمة من تعليماتها، وكل استدعاء يدوّن أين أُجري، والطلب الذي يفشل يبني العضو ‎`error`‎ مع سلسلة استدعاءاته. والطلب الذي يجيب يسلك الطريق الذي كان يسلكه، مع تخزين واحد إضافي لكل استدعاء. يُقارَن 0.1.23 بـ 0.1.22 كما يُثبَّت من crates.io، بالتناوب في الـ benchmark وفي المرحلتين ‎`pause`‎ و‎`pages`‎ حيث يشغّل ‎`measure.py`‎ البرنامجين، وبالتناوب على صفحات تفشل في كل طلب، مع ‎`errors.py`‎.",
            "phases": "قيست كل مرحلة بـ ‎`measure.py`‎ الخاص بالمستودع على الـ commit ‎`{commit}`‎، من شجرة عمل خاصة بها لم يُحرَّر فيها شيء، وما دامت تعمل لم يبنِ المطوّر شيئا ولم يختبر شيئا؛ والـ commits التي بعده تغيّر المستندات فقط. يعطي كل جدول أدنى قيمة وأعلى قيمة لثلاثة تشغيلات، بالميلي ثانية ما لم يقل عمود غير ذلك، عدا جدول الإعداد لمرة واحدة، بقيمة لكل تشغيل، وجدول المرحلة ‎`pause`‎، بـ 15 بدءا لكل سطر، وجدول الـ 24 صفحة، بتشغيل واحد لكل إصدار. أُخرجت المكتبات المحضَّرة من ذاكرة الصفحات المؤقتة قبل كل تشغيل للـ benchmark. ولم تُشغَّل المراحل ‎`written`‎ و‎`older_written`‎ و‎`reread`‎ و‎`starts`‎ و‎`long`‎ و‎`endurance`‎. ومرور أول، بدأ على ‎`a07c2e6`‎، أُوقف ورُمي، لأن المطوّر بنى وشغّل اختبارات وهو يقيس. ومروران على ‎`c2b8dc0`‎ أظهرا أن أول طلب بعد تغيير صفحة كان يستغرق 2.6 ms أكثر مما مع 0.1.22؛ وصُحّح السبب في ‎`{commit}`‎ (‎`research/2026-12-19-0.1.23/regression/`‎)، وهذا المرور جرى بعده. والمخرجات الخام في ‎`research/2026-12-19-0.1.23/measurement/`‎.",
            "requests": "الـ benchmark الخاص بـ ‎`tests/acceptance.rs`‎، ثلاثة تشغيلات مقابل 0.1.22 وثلاثة مقابل 0.1.23، بالتناوب. أبقت عملية مستخدم آخر معالجا واحدا مشغولا طوال المرور، للبرنامجين على السواء. وحيث يتباعد البرنامجان بما يتجاوز تشتّت تشغيلاتهما، يسمّي سجل تغييرات 0.1.23 السطر.",
            "crates": "مشروع أول crate، ‎`strsim`‎ 0.11.1 من مصدر دليل: المرحلة ‎`crates`‎ من المرور، مع 0.1.23 وحده. والجدول نفسه لـ 0.1.22 قيس في مروره الخاص وهو أعلاه؛ ولم يُشغَّل الاثنان بالتناوب هذه المرة.",
            "install": "تثبيت جديد للـ checkout عند ‎`{commit}`‎، ثلاثة تشغيلات: rustup، والـ toolchain، و‎`cargo install`‎، والبدء الأول ثم طلبات صفحتين.",
            "failing_head": "### طلب يفشل في 0.1.23",
            "failing": "صفحات تفشل في كل طلب إلى جانب صفحة تجيب، طُلبت كلٌّ منها عبر طريق المتصفّح وعبر HTTP API، 0.1.22 كما يُثبَّت و0.1.23 بالتناوب، ثلاثة مرورات مع ‎`research/2026-12-19-0.1.23/errors.py`‎: 2,000 استدعاء للصفحة في المرور، و200 للأخيرة. ‎`fine`‎ تجيب. و‎`short`‎ تفيض في دالة يستدعيها ‎`run`‎. و‎`chained`‎ تفيض تحت 100 استدعاء متداخل. و‎`deep`‎ تستدعي نفسها حتى حدّ 1,000 استدعاء. يعطي الجدول أدنى قيمة وأعلى قيمة للمرورات الثلاثة؛ والبايتات هي بايتات الإجابة كلها، وهي عبر HTTP API تحوي العضو ‎`error`‎ في 0.1.23.",
            "failing_table": ["الصفحة", "الطريق", "الحالة", "البايتات، 0.1.22", "البايتات، 0.1.23", "0.1.22، الوسيط", "0.1.23، الوسيط", "0.1.23، p95", "الطلبات في الثانية، 0.1.22", "الطلبات في الثانية، 0.1.23"],
            "ways": {"browser": "المتصفّح: GET", "api": "HTTP API: run"},
        },
    }
    BLOCKS = {1: "intro", 3: "phases", 5: "requests", 23: "crates", 26: "install"}
    LAST = 33

    @staticmethod
    def spread(values, digits):
        low, high = min(values), max(values)
        shown = lambda value: f"{value:.{digits}f}"
        return shown(low) if shown(low) == shown(high) else f"{shown(low)} to {shown(high)}"

    @classmethod
    def failing(cls, measured, texts, word):
        rows = {}
        for line in Path(measured).read_text().splitlines()[1:]:
            _, program, way, page, status, size, _, calls, median, high, rate, _ = line.split("\t")
            rows.setdefault((page, way), {}).setdefault(program, []).append((status, int(size), float(median), float(high), float(rate)))
        table = ["| " + " | ".join(texts["failing_table"]) + " |", "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
        for (page, way), programs in rows.items():
            old, new = programs["0.1.22"], programs["0.1.23"]
            cells = [
                f"`{page}`",
                texts["ways"][way],
                new[0][0],
                cls.spread([run[1] for run in old], 0),
                cls.spread([run[1] for run in new], 0),
                cls.spread([run[2] for run in old], 3),
                cls.spread([run[2] for run in new], 3),
                cls.spread([run[3] for run in new], 3),
                cls.spread([run[4] for run in old], 0),
                cls.spread([run[4] for run in new], 0),
            ]
            table.append("| " + " | ".join(cell.replace(" to ", f" {word} ") for cell in cells) + " |")
        return "\n".join(table)

    @classmethod
    def main(cls):
        commit, measured = sys.argv[1], sys.argv[2]
        words = {"": "to", "de": "bis", "es": "a", "fr": "à", "tr": "ila", "ar": "إلى"}
        for language, texts in cls.TEXTS.items():
            path = Path("BENCHMARKS.md") if not language else Path("docs") / language / "BENCHMARKS.md"
            text = path.read_text()
            start = text.index("\n## 0.1.22") + 1
            end = text.index("\n## 0.1.21", start) + 1
            blocks = text[start:end].split("\n\n")[: cls.LAST]
            shifted = [block.replace("0.1.22", "\0").replace("0.1.21", "0.1.22").replace("\0", "0.1.23") for block in blocks]
            wrapped = lambda prose: prose if language == "ar" else "\n".join(textwrap.wrap(prose, 100, break_long_words=False, break_on_hyphens=False))
            for index, name in cls.BLOCKS.items():
                shifted[index] = wrapped(texts[name].format(commit=commit))
            shifted += [texts["failing_head"], wrapped(texts["failing"]), cls.failing(measured, texts, words[language])]
            path.write_text(text[:start] + "\n\n".join(shifted) + "\n\n" + text[start:])


Wording.main()
