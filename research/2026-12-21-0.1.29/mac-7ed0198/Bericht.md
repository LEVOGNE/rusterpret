# F5-Einzelprüfung auf Darwin

Stand von origin/dev-0.1.29 und sauberem Originalcheckout 7ed01989c876bcc5f4ec9ba8962280a6ffee6e21. Die lokale Teilprüfung von a_folder_of_the_page_named_like_the_placeholder_of_the_toolchain_stays_its_own bestand. Der bediente Ordner enthielt einen eigenen Ordner <toolchain> mit einer Textdatei und einem Rust-Modul. Die kombinierte Seite ergab mit und ohne --api jeweils HTTP 200 und exakt 14.

Ground::stands("the links", &[Ground::LINK]) steht im Original vor beiden externen Links. Ground ordnet LINK der Art fs-links zu und prüft den Ausschluss vor der Plattformfähigkeit. Die Originalzeile in original-skip.tsv belegt den Rücksprung. Ergebnis für den gesamten Test: teilweise ausgelassen. Die externe Linkprüfung und der davorliegende APFS-Existenzvergleich sind ungeprüft.

Im privaten Harness wurde der Existenzvergleich herausgenommen, das Originalgate beibehalten und der nachfolgende Linkzweig durch eine fehlschlagende Assertion ersetzt. Damit hätte ein Durchlaufen des Gates den Test fehlschlagen lassen. Der lokale Testabschnitt entspricht dem Original. Die Testdatei und der Server im getrennten Originalcheckout blieben unverändert.

Private Cargo-, Build-, Cache- und Tempverzeichnisse, natürlicher Host aarch64-apple-darwin, nightly-2026-11-14, cargo test --locked --no-run. Ein Libtest-Aufruf mit --exact und --nocapture nach Festport-Preflight über dieselbe Starterkette. RUSTERPRET_TEST_SKIP enthielt fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links. Alle 4 erfolgreichen IP-Bindungen sind im Interposer und im Harness protokolliert, an 127.0.0.1 im Bereich 24520 bis 24539. Die Suite und die separaten Cargo-Vergleiche gehören ausschließlich zu 01534a7.
