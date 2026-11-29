<p align="center">
  <img src="../logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

[English](../../README.md) · [Deutsch](../de/README.md) · [Español](../es/README.md) · **Français** · [Türkçe](../tr/README.md) · [العربية](../ar/README.md)

**Enregistrer. Recharger. Voir.** Du Rust tout simple qui répond dans le navigateur à l'instant où le
fichier est enregistré.

Rusterpret est un interpréteur Rust doté de son propre serveur HTTP. Vous écrivez un fichier `.rs`
ordinaire, vous l'enregistrez et vous ouvrez une adresse. Rusterpret confie au vrai front-end du
compilateur Rust l'analyse syntaxique, la vérification des types et la vérification des emprunts du
fichier, puis exécute lui-même le résultat et renvoie la réponse. Modifiez le fichier, rechargez, et
c'est le nouveau code qui répond. Le processus du serveur ne redémarre jamais et rien n'est compilé
entre-temps. Un dossier de tels fichiers forme un site web : des pages écrites en Rust qui répondent
en HTML, à côté de fichiers ordinaires.

## Installation

Une seule commande :

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

C'est tout. Le script met en place tout ce dont Rusterpret a besoin :

- Si Rust n'est pas encore installé, il l'installe d'abord avec l'installeur officiel de
  [rustup.rs](https://rustup.rs). Cet installeur ajoute `~/.cargo/bin` au PATH des nouveaux terminaux.
- Il récupère la toolchain Rust exacte sur laquelle Rusterpret repose (1.0 à 1.5 GB sur disque, une
  seule fois). Le Rust que vous avez déjà reste tel quel. Sur une machine sans Rust, cette toolchain
  devient aussi celle par défaut, et `rustup default stable` change cela à tout moment.
- Il compile la commande `rusterpret`, ce qui prend quelques secondes.

Au premier démarrage, `rusterpret` prépare la bibliothèque standard pour l'interprétation. Cela prend
environ 15 secondes, une seule fois, et ne demande aucun accès au réseau.

Sur un Mac, le script vérifie d'abord la présence des Command Line Tools de Xcode, dont tout programme
Rust a besoin pour l'édition de liens. S'ils manquent, il s'arrête avant de télécharger quoi que ce
soit et indique la commande qui les installe. Sous Linux, il vérifie de la même façon la présence d'un
compilateur C (`cc`), parce que Rust s'en sert comme éditeur de liens. Si le script a dû installer
Rust, ouvrez ensuite un nouveau terminal pour que la commande `rusterpret` soit trouvée.

Si vous préférez les saisir vous-même, voici les deux commandes que le script exécute une fois Rust
présent :

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.1
```

Rusterpret 0.1.1 est testé sous Linux sur x86_64. La 0.0.1 a été testée sous macOS sur Apple
Silicon, et aucune version depuis n'a tourné sur un Mac. Windows n'est pas encore pris en charge.

## Votre première page

Créez un fichier `hello.rs` :

```rust
pub fn run() -> i32 {
    6 * 7
}
```

Lancez Rusterpret avec ce fichier :

```console
$ rusterpret serve hello.rs
rusterpret 0.1.1 serving hello.rs
http://127.0.0.1:8787/
```

Ouvrez http://127.0.0.1:8787/ dans votre navigateur. Il affiche `42`.

Remplacez maintenant `6 * 7` par `6 * 8`, enregistrez le fichier et rechargez la page. Elle affiche
`48`. Vous n'avez rien redémarré et rien compilé.

## Un exemple un peu plus grand

Le dépôt contient `examples/calculator.rs` :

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

Remplacez `let x = 8;` par `let x = 9;`, enregistrez, et la requête suivante renvoie `18`.

### Une valeur tirée de l'adresse

Si `run` prend un paramètre, la valeur vient de l'adresse :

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

`/run` est un second nom pour `/`, donc `/run?x=7` fonctionne aussi.

Les paramètres sont retrouvés par leur nom. `run` peut en prendre plusieurs, de n'importe quel type
entier jusqu'à 64 bits, de type `bool` et de type `&str` :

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

## Un site web à partir d'un dossier

Donnez à Rusterpret un dossier au lieu d'un fichier, et chaque fichier `.rs` qu'il contient devient
une page. Une page dont `run` renvoie du texte répond en HTML. Tous les autres fichiers sont livrés
tels quels.

Le dépôt contient `examples/site/` :

| Fichier | Adresse | Ce que c'est |
| --- | --- | --- |
| `index.rs` | `/` | la page d'accueil, écrite en Rust |
| `double.rs` | `/double?x=21` | une page qui renvoie un nombre |
| `about.html` | `/about` | une page HTML statique |
| `favicon.svg`, `manifest.webmanifest` | `/favicon.svg`, `/manifest.webmanifest` | livrés tels quels |

Une page peut être répartie sur plusieurs fichiers. `examples/vorgaenge/` contient une page
`vorgaenge.rs` qui déclare `mod records;` et un module `records.rs` avec trois enregistrements et une
fonction qui les filtre :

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

Modifiez le statut de A-103 dans `records.rs`, enregistrez, et la requête suivante ne liste plus que
A-101.

La page d'accueil construit son HTML avec `format!`. `page` est une fonction du même fichier qui
enveloppe le corps dans un document HTML complet :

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

Ouvrez http://127.0.0.1:8787/ dans votre navigateur. Il affiche « 21 doubled is 42. ». Modifiez
`let x = 21;`, enregistrez et rechargez.

### Comment une adresse trouve son fichier

| Adresse | Servie par |
| --- | --- |
| `/` | `index.rs`, sinon `index.html` |
| `/about` | `about.rs`, sinon `about.html` |
| `/blog/` | `blog/index.rs`, sinon `blog/index.html` |
| `/blog`, si `blog` est un dossier | redirection (301) vers `/blog/` |
| `/favicon.svg` | le fichier `favicon.svg`, tel quel |

- Si `about.rs` et `about.html` existent tous les deux, c'est le programme qui répond sous `/about`.
  La réponse nomme le fichier masqué dans `X-Rusterpret-Hidden` et le journal du serveur indique quel
  fichier a la priorité. Le fichier lui-même reste livré sous `/about.html`.
- Chaque page est préparée et mise en cache séparément. `?x=` fonctionne sur toute page dont `run`
  prend `x`.
- Les fichiers `.rs` ne sont jamais livrés comme fichiers, pas même sous `/index.rs`. Les fichiers et
  dossiers dont le nom commence par un point ne sont pas livrés, pas plus que ce vers quoi un lien
  symbolique pointe hors du dossier.
- Le type de contenu suit l'extension : HTML, CSS, JavaScript, JSON, manifeste web, SVG, PNG, JPEG,
  GIF, WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, sinon `application/octet-stream`.
  Les fichiers sont transmis en flux, sans être chargés en mémoire.
- Le HTML est envoyé avec `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` : une
  page peut charger des styles, des scripts et des images depuis le même serveur et rien d'autre.
  Toutes les autres réponses reçoivent `default-src 'none'`.

## L'idée

Certains langages ont gagné leur place sur le web par leur immédiateté. Vous déposez un fichier sur un
serveur, vous le demandez, et il s'exécute. Vous changez une ligne, vous rechargez, et le changement
est là. D'autres l'ont gagnée en ne demandant au visiteur rien d'autre qu'un navigateur. Rust n'a
jamais donné cette impression : entre enregistrer et voir, il y a toujours eu une compilation.

Rusterpret tente de donner ce rythme à Rust tout en gardant le meilleur des deux mondes. Vous continuez
d'écrire du Rust ordinaire. Chaque requête exécute du code qui a passé le vrai analyseur syntaxique,
le vrai vérificateur de types et le vrai vérificateur d'emprunts. Et la distance entre une idée et un
résultat visible se réduit à un enregistrement et un rechargement. Le visiteur n'a besoin que d'un
navigateur.

Ceci est la version 0.1.1. La 0.0.1 était le premier chemin complet d'un vrai fichier `.rs` à une
réponse dans le navigateur, pour une partie volontairement minuscule du langage. La 0.0.2 a rendu ce
chemin correct et fiable. La 0.0.3 a exécuté pour la première fois du Rust ordinaire : vos propres
types de données, des modules et la bibliothèque standard. La 0.1.0 était la première version avec
un jalon prouvé : son arithmétique a été comparée à Rust natif sur 25,456 cas limites, où rien ne
différait, et sur les 70 fichiers de test du compilateur lui-même pour l'arithmétique, dont 66 se
terminent comme les programmes natifs et quatre sont signalés comme non pris en charge. Depuis la
0.1.0, une panique déroule la pile comme en Rust natif : `catch_unwind` l'intercepte et les
destructeurs s'exécutent. La 0.1.1 durcit cette version et exécute le même Rust. Elle reste un outil
de développement pour une seule machine, et la liste de ce qu'elle ne sait pas encore exécuter se
trouve plus bas.

## Ce que la 0.1.1 sait exécuter

Rusterpret 0.1.1 interprète du Rust ordinaire. Une page est un fichier `.rs` avec les modules qu'il
déclare.

| Domaine | Pris en charge dans la 0.1.1 |
| --- | --- |
| Types | tous les types entiers, `f32`, `f64`, `bool`, `char`, tuples, tableaux, slices, `&str`, références, pointeurs bruts, pointeurs de fonction |
| Vos propres types | structures, énumérations avec données, unions, blocs `impl`, traits avec méthodes par défaut, types et constantes associés, génériques, objets trait (`dyn`), surcharge d'opérateurs, `Drop` |
| Expressions | tous les opérateurs, conversions `as`, `match` avec intervalles, gardes et liaisons, `if let`, `let else`, fermetures des trois sortes, `?` |
| Flux de contrôle | `if`, `loop`, `while`, `for` sur n'importe quel itérateur, `break` et `continue` avec étiquettes, `return` anticipé, `async fn` et `.await` avec un exécuteur écrit dans la page |
| Paniques | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` et `take_hook`, destructeurs pendant le déroulement de la pile, `std::thread::panicking()` |
| Bibliothèque standard | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, itérateurs et leurs adaptateurs, tri, recherche, analyse de nombres, les fonctions mathématiques de `f64` et de `f32`, `format!` avec toutes ses options, `println!` (vers le journal du serveur), `Instant` et `SystemTime`, variables statiques, atomiques, `Mutex` et `OnceLock` sur un seul thread |
| Code unsafe | pointeurs bruts, `transmute`, unions, `Box::into_raw`. Le comportement indéfini n'est pas détecté |
| Plusieurs fichiers | `mod name;` à côté de la page, dossiers de modules imbriqués (`outer.rs` avec `outer/inner.rs`, ou `tree/mod.rs`), `include_str!` |
| Point d'entrée | `pub fn run`, avec des paramètres de types entiers, `bool` ou `&str`, renvoyant un entier, `String` ou `&'static str` |
| Résultats | un entier en texte brut, du texte en HTML |

Les résultats, le texte et les messages de panique sont comparés dans les tests avec les mêmes
fichiers compilés nativement. Chaque ligne de ce tableau est couverte par un tel test.

Ce qu'un programme atteint et que Rusterpret ne sait pas exécuter est **signalé explicitement** au lieu
d'être exécuté de travers. La réponse est HTTP 501 et le nomme :

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::linux_like::open64`, which is not supported yet
```

Pas encore pris en charge : les fichiers, les répertoires, l'environnement, les processus et les
sockets, les threads, les fermetures `async`, les crates autres que la bibliothèque standard, les
fonctions externes, l'assembleur en ligne, SIMD, `f16`, `f128` et les intrinsèques fast-math.

## Fonctionnement

1. Rusterpret lit le fichier de la page demandée et conserve un instantané de son contenu.
2. Le front-end du compilateur Rust s'exécute dans un processus d'analyse séparé que Rusterpret lance
   et conserve : analyse syntaxique, vérification des types, vérification des emprunts. Rusterpret lie
   le compilateur comme une bibliothèque (`rustc_driver`). Aucun code objet n'est généré.
3. En partant de `run`, le processus d'analyse demande au compilateur le MIR de chaque fonction que la
   page peut atteindre, avec ses arguments génériques renseignés. Cela inclut les fonctions de la
   bibliothèque standard, que Rusterpret a préparée avec son MIR à son premier démarrage.
4. Le MIR est traduit en instructions propres à Rusterpret. Elles travaillent sur des octets : les
   tailles, les décalages des champs et la disposition des énumérations sont ceux du compilateur. Le
   processus d'analyse conserve les fonctions traduites de la bibliothèque standard pour la prochaine
   préparation de la même page, et renvoie les instructions et les constantes au serveur.
5. L'interpréteur de Rusterpret les exécute dans le serveur, dans un bloc de mémoire par requête avec
   des constantes, une pile et un tas.
6. Le résultat est envoyé comme réponse HTTP : un entier en texte brut, du texte en HTML.

Pour le code utilisateur, le serveur n'exécute jamais `cargo run`, ne lance jamais de programme natif
généré et n'utilise jamais Miri. La bibliothèque standard est interprétée comme le code utilisateur. Ce
que l'interpréteur fournit lui-même (l'allocation, le message d'une panique et le déroulement de la
pile qui la suit, les intrinsèques, les fonctions mathématiques, les octets aléatoires, la sortie
standard, l'horloge) est listé dans le journal des modifications.

### Rechargement à chaud

À chaque requête, Rusterpret lit le fichier de la page et compare son contenu avec celui qu'il a
préparé en dernier pour ce fichier. Seul un contenu nouveau est préparé à nouveau. Les instructions
préparées sont réutilisées pour toutes les requêtes suivantes. Un fichier cassé ou non pris en charge
est mémorisé de la même façon, il n'est donc pas analysé de nouveau à chaque requête.

Chaque page est préparée séparément. Pendant qu'une page est analysée, les pages déjà préparées
continuent de répondre, et les requêtes portant sur le même nouveau contenu attendent une seule
préparation partagée.

Une page connaît les fichiers à partir desquels elle a été construite : ses modules, les fichiers
qu'elle inclut, et les fichiers de module que le compilateur a cherchés sans les trouver. Quand l'un
d'eux change ou apparaît, la page est préparée de nouveau, ainsi que toute autre page qui l'utilise.

Cinq en-têtes de réponse rendent cela visible :

| En-tête | Signification |
| --- | --- |
| `X-Rusterpret-Version` | compteur des contenus de fichier préparés depuis le démarrage du serveur |
| `X-Rusterpret-Prepared` | `fresh` si cette requête a préparé le contenu, `shared` si elle a attendu la préparation d'une autre requête, `reused` sinon |
| `X-Rusterpret-Error` | le type d'échec : `diagnostic`, `unsupported`, `runtime` ou `compiler`. Absent en cas de succès |
| `X-Rusterpret-Steps` | pas d'interprétation exécutés par cette requête |
| `X-Rusterpret-Hidden` | le fichier `.html` qu'un fichier `.rs` du même nom masque |

### Réponses

| Situation | Statut | Corps |
| --- | --- | --- |
| Nombre | 200 | le nombre en texte brut, par exemple `16` |
| Texte | 200 | le texte en HTML |
| Autre fichier d'un dossier | 200 | le fichier, avec le type de son extension |
| Dossier sans `/` final | 301 | `Location` avec le `/` |
| `x` répété ou qui n'est pas un `i32`, ou absent alors que `run` l'attend | 400 | ce qui ne va pas avec `x` |
| Aucune page ni aucun fichier pour l'adresse, une source `.rs`, un fichier ou un dossier dont le nom commence par un point | 404 | les fichiers recherchés |
| Autre méthode que `GET` | 405 | `Allow: GET` |
| En-tête de requête commencé mais incomplet après 5 secondes | 408 | court message |
| En-tête de requête de plus de 8 KiB | 431 | court message |
| Le fichier ne compile pas | 500 | le diagnostic du compilateur, inchangé |
| Une panique que rien n'intercepte (dépassement de capacité, indice, `unwrap`, `panic!`), ou une limite atteinte | 500 | fonction, position et le message que le Rust natif afficherait |
| Le programme a atteint quelque chose que Rusterpret ne sait pas encore exécuter | 501 | ce qui a été atteint |
| Fichier illisible | 500 | la raison |
| Rust valide hors de la partie prise en charge | 501 | position et construction |
| Le processus d'analyse a échoué (panique du compilateur, arrêt brutal, processus tué) | 503 | ce qui s'est passé. La requête suivante lance un nouveau processus d'analyse |
| L'analyse a duré plus longtemps que sa limite | 503 | la limite et comment la modifier. La requête suivante lance un nouveau processus d'analyse |

Une connexion qui n'envoie jamais rien est fermée sans réponse. Les navigateurs ouvrent de telles
connexions par anticipation.

Après une correction, la même adresse fonctionne de nouveau sans redémarrage. Un échec du processus
d'analyse ne met jamais fin au serveur : les pages préparées continuent de répondre, et le contenu en
échec est analysé de nouveau par la requête suivante.

Une analyse peut durer 30 secondes. Si le processus d'analyse n'a pas répondu d'ici là, Rusterpret
l'arrête. La requête qui attendait et toutes celles qui attendaient avec elle reçoivent le même 503,
les autres pages continuent de répondre, et la requête suivante lance une nouvelle analyse.
`--analysis-limit` fixe une autre limite. Les mesures qui justifient les 30 secondes se trouvent dans
[`BENCHMARKS.md`](BENCHMARKS.md).

### Erreurs d'exécution et limites

L'arithmétique est vérifiée exactement comme dans un build debug de Rust, parce que les vérifications
sont le même code. Une panique que rien n'intercepte met fin à la requête, pas au serveur, après
l'exécution des destructeurs sur son chemin :

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Chaque requête peut exécuter au plus 100,000,000 pas, imbriquer au plus 1,000 appels, utiliser une
pile de 4 MiB et un tas de 64 MiB. Un programme qui s'emballe est arrêté avec un message clair et le
serveur reste disponible. Sur la machine de test Linux, la limite de pas est atteinte après environ
0.5 seconde.

Ce budget appartient à la page en cours d'exécution et se compte en pas. La limite d'une analyse
appartient à la préparation de la page et se mesure en temps.

## Ligne de commande

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>]
```

Sans dossier ni fichier, c'est le dossier courant qui est servi.

Le serveur n'écoute que sur `127.0.0.1`. Le port par défaut est `8787`. Avec `--port 0`, le système
choisit un port libre et Rusterpret l'affiche.

`--analysis-limit` est le temps que peut durer une analyse, en secondes entières de 1 à 3600. La valeur
par défaut est 30.

## Prérequis en détail

Rusterpret utilise les mécanismes internes du compilateur, il lui faut donc une toolchain nightly
précise avec trois composants supplémentaires. L'installeur s'en charge. Les détails :

| Prérequis | Valeur |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Composants | `rustc-dev` (le compilateur sous forme de bibliothèque), `llvm-tools` (sans lui, l'édition de liens échoue avec `ld: library 'LLVM' not found`), `rust-src` (les sources de la bibliothèque standard, préparées au premier démarrage) |
| Espace disque | 1.0 GB pour la toolchain sous macOS, 1.5 GB sous Linux, et 100 MB pour la bibliothèque standard préparée |
| Dossier de cache | `~/.cache/rusterpret` sous Linux, `~/Library/Caches/rusterpret` sous macOS, ou le dossier indiqué dans `RUSTERPRET_CACHE` |
| Éditeur de liens | celui du système : sous macOS celui des Command Line Tools de Xcode (`xcode-select --install`), sous Linux un compilateur C `cc` (sous Debian et Ubuntu, celui de `build-essential`) |
| Plateforme testée | 0.0.2 à 0.1.1 : Ubuntu 26.04 sur x86_64 (`x86_64-unknown-linux-gnu`). 0.0.1 : macOS 27 sur Apple Silicon (`aarch64-apple-darwin`) |

Le programme compilé trouve les bibliothèques du compilateur de cette toolchain grâce à un rpath
défini par `build.rs`, la toolchain doit donc rester installée. Votre toolchain Rust habituelle n'est
pas modifiée. Une toolchain stable ne peut pas compiler Rusterpret et s'arrête sur
`error[E0463]: can't find crate for rustc_driver`.

## Depuis les sources

```console
$ git clone https://github.com/LEVOGNE/rusterpret
$ cd rusterpret
$ rustup toolchain install
$ cargo run --release -- serve ./examples/calculator.rs
```

Dans la copie de travail, `rustup toolchain install` lit `rust-toolchain.toml` et installe exactement
ce qu'il faut. `cargo install --path .` installe la commande `rusterpret` à partir de la copie de
travail.

## Ce qui a réellement été exécuté

Chaque commande de ce tableau a été exécutée sur la machine de test Linux sur le code final de la
0.1.1, avant sa publication. Cette machine garde le port 8787 libre pour d'autres travaux, chaque
`serve` y a donc été lancé avec `--port` et un autre port, et chaque `curl` a interrogé ce port :

| Commande | Résultat |
| --- | --- |
| `rustup toolchain install` dans la copie de travail | installe `nightly-2026-11-14` avec les composants de `rust-toolchain.toml` |
| `cargo build --release` | 3.9 s depuis un répertoire cible vide, binaire de 934,160 octets |
| `cargo run --release -- serve ./examples/calculator.rs` | sert sur `127.0.0.1` et répond `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | idem, sans cargo |
| `cargo install --path . --root <directory>`, puis `rusterpret serve ./examples/calculator.rs` | la commande installée sert sur `127.0.0.1` et répond `16` |
| `cargo package`, puis hors de la copie de travail `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | la crate telle qu'elle est publiée s'installe et sert |
| la même installation avec la toolchain stable | échoue comme décrit plus haut |
| le premier démarrage de la commande installée avec un dossier de cache vide | prépare la bibliothèque standard en 14.15 à 14.71 s dans 100 MB, puis sert |
| `rusterpret serve hello.rs`, puis `curl http://127.0.0.1:8787/` | `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8` |
| `curl http://127.0.0.1:8787/` avec `examples/calculator.rs` | `16`, puis `18` après avoir remplacé `let x = 8;` par `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, sans `x` et avec `?x=2000000000`, avec `run(x: i32)` | `14`, `0`, la phrase sur le paramètre manquant avec le statut 400, et le message de dépassement de capacité avec le statut 500 |
| `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` avec la page qui prend trois paramètres | `HOHOHO` |
| `rusterpret serve ./examples/site`, puis `curl` sur `/`, `/about`, `/double?x=21` et `/index.rs` | la page d'accueil avec `21 doubled is 42.`, la page statique en HTML, `42`, et le statut 404 pour la source |
| `let x = 21;` remplacé par `let x = 50;` dans `index.rs` | `50 doubled is 100.` à la requête suivante |
| `rusterpret serve ./examples/vorgaenge`, puis `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 et A-103, puis A-101 seul après avoir changé le statut de A-103 dans `records.rs` |
| une page qui lit un fichier, une qui lit l'environnement et une qui lance un thread | statut 501 avec le nom de la fonction atteinte |
| ouverture de l'adresse dans un navigateur, modification du fichier, rechargement | non répété depuis la 0.0.1, parce que le navigateur de la machine de test n'a pas le droit d'ouvrir des adresses locales. Dernière exécution avec la 0.0.1 sur un Mac |
| `cargo test` | 46 tests réussis |
| `uv run --no-project measure.py <results> <program of 0.1.0> <port> benchmarks pause starts written endurance`, qui exécute neuf fois `cargo test --release --test acceptance benchmark -- --ignored --nocapture` et trois fois la mesure `endurance` | les mesures de `BENCHMARKS.md` |
| `uv run --no-project testctl.py full` | formatage, lint, le paquet de fuzzing, tests, exécution aléatoire approfondie, trois minutes de fuzzing et paquet réussis |

L'installeur en une ligne et l'installation depuis crates.io ne peuvent être exécutés qu'une fois une
version rendue publique. Cette vérification est la dernière étape de chaque publication, et son
résultat est consigné dans le journal des modifications. Le chemin pour une machine sans Rust est
exécuté avec un répertoire personnel vide, afin de ne rien modifier sur la machine de test.

## Tests et contribution

```console
$ cargo test
```

Les tests démarrent le vrai serveur, envoient de vraies requêtes HTTP et comparent les réponses avec
du **Rust compilé nativement** : les mêmes fichiers `.rs` que Rusterpret interprète sont aussi compilés
dans le programme de test, et les deux doivent concorder pour des entrées fixes, des valeurs limites et
des entrées aléatoires issues d'une graine. Là où le Rust natif panique sur un dépassement de
capacité, Rusterpret doit répondre par une erreur de dépassement. Les pages qui renvoient du texte
doivent concorder caractère par caractère.

[`CONTRIBUTING.md`](../../CONTRIBUTING.md) explique comment préparer une copie de travail, comment les
tests sont organisés, quelles règles suit le code et comment une version est publiée.

## Documents

- [`CHANGELOG.md`](CHANGELOG.md) : ce que contient chaque version, les décisions qui la sous-tendent et les leçons tirées
- [`BENCHMARKS.md`](BENCHMARKS.md) : toutes les mesures, avec la méthode et la machine
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md) : développement, tests, règles, publications (en anglais uniquement)

Ce README, le journal des modifications et les benchmarks sont tenus à jour en six langues : anglais,
allemand, espagnol, français, turc et arabe. Les messages du programme et les diagnostics du
compilateur sont en anglais.

## Limites connues de la 0.1.1

- Un seul point d'entrée par page. Une page ne répond qu'avec la valeur que `run` renvoie : pas de
  codes de statut, d'en-têtes ni de cookies propres, et pas de formulaires, car seul `GET` est accepté.
- Une panique n'a pas de trace d'appels. Le texte du hook de panique par défaut va dans le journal du
  serveur, sans ses deux notes sur les traces d'appels.
- Les fichiers, l'environnement, les threads, les autres crates et les fonctions externes ne sont pas
  encore pris en charge.
- Un `static` démarre avec sa valeur initiale à chaque requête. Rien de ce qu'une page stocke ne survit
  à la requête.
- Le comportement indéfini dans du code `unsafe` n'est pas détecté.
- Chaque fichier `.rs` d'un dossier est une page, un fichier de module aussi. Interrogé directement,
  un module répond que son point d'entrée manque.
- Un fichier est vérifié à l'arrivée d'une requête. Il n'y a pas de surveillance en arrière-plan.
- Une analyse arrêtée à sa limite n'est pas expliquée. La réponse ne dit pas ce que faisait le
  compilateur.
- Seul le contenu le plus récent de chaque page est conservé. Revenir à un contenu antérieur le fait
  préparer à nouveau.
- Un thread par connexion, pas de keep-alive. C'est un serveur de développement pour une seule machine.
- `Instant` tire sa valeur de l'heure système. Il revient en arrière quand l'horloge de la machine est
  reculée.
- La première requête après une modification prend 10 à 41 ms sur la machine de test Linux, selon la
  page. Une requête qui arrive au moment où le serveur a démarré prend environ 34 ms, et une requête
  qui arrive 0.2 seconde plus tard 26 ms. Les chiffres se trouvent dans
  [`BENCHMARKS.md`](BENCHMARKS.md).
- L'installation nécessite le gestionnaire de toolchains de Rust, 1.0 à 1.5 GB pour la toolchain
  épinglée, et 15 secondes au premier démarrage.
- Chaque version prépare sa propre bibliothèque standard. Après une mise à jour, le dossier de
  l'ancienne version reste dans le dossier de cache jusqu'à ce que vous le supprimiez.
- Le serveur garde environ 3 MiB de mémoire pour chaque page préparée. Chacun de ses processus
  d'analyse, quatre au plus, occupe 30 MiB avant sa première préparation et 98 à 154 MiB ensuite.

## Licence

Rusterpret est distribué sous l'une ou l'autre des licences suivantes

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

à votre choix.

Sauf mention contraire explicite de votre part, toute contribution que vous soumettez
intentionnellement pour inclusion dans Rusterpret, au sens de la licence Apache-2.0, est placée sous la
double licence ci-dessus, sans conditions ni clauses supplémentaires.
