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
- Il récupère la toolchain Rust exacte sur laquelle Rusterpret repose (1.0 à 1.4 GB sur disque, une
  seule fois). Le Rust que vous avez déjà reste tel quel. Sur une machine sans Rust, cette toolchain
  devient aussi celle par défaut, et `rustup default stable` change cela à tout moment.
- Il compile la commande `rusterpret`, ce qui prend quelques secondes.

Sur un Mac, le script vérifie d'abord la présence des Command Line Tools de Xcode, dont tout programme
Rust a besoin pour l'édition de liens. S'ils manquent, il s'arrête avant de télécharger quoi que ce
soit et indique la commande qui les installe. Sous Linux, il vérifie de la même façon la présence d'un
compilateur C (`cc`), parce que Rust s'en sert comme éditeur de liens. Si le script a dû installer
Rust, ouvrez ensuite un nouveau terminal pour que la commande `rusterpret` soit trouvée.

Si vous préférez les saisir vous-même, voici les deux commandes que le script exécute une fois Rust
présent :

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.0.2
```

Rusterpret 0.0.2 est testé sous Linux sur x86_64. La 0.0.1 a été testée sous macOS sur Apple Silicon,
et la 0.0.2 n'a pas encore tourné sur un Mac. Windows n'est pas encore pris en charge.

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
rusterpret 0.0.2 serving hello.rs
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

- Si `about.rs` et `about.html` existent tous les deux, c'est le programme qui répond. La réponse
  nomme le fichier masqué dans `X-Rusterpret-Hidden` et le journal du serveur indique quel fichier a
  la priorité.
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

Ceci est la version 0.0.2. La 0.0.1 était le premier chemin complet d'un vrai fichier `.rs` à une
réponse dans le navigateur, pour une partie volontairement minuscule du langage. La 0.0.2 rend ce
chemin correct et fiable et n'ajoute rien au langage. C'est une base à développer en public, pas
encore un outil sur lequel bâtir.

## Ce que la 0.0.2 sait exécuter

Rusterpret 0.0.2 interprète **un seul fichier source par page**.

| Domaine | Pris en charge dans la 0.0.2 |
| --- | --- |
| Types | `i32`, `bool`, texte (`&str`, `String`), tuples de ces types, références à des variables locales |
| Éléments | fonctions (y compris imbriquées), éléments `const` |
| Expressions | littéraux, constantes, variables locales (y compris `mut` et masquage), `+`, `-`, `*`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&&`, `\|\|` |
| Texte | `String::new`, `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` sur `i32`, `bool` et du texte, `+ &str`, `==` et `!=` sur du texte, `format!` avec `{}`, `{x}`, `{0}` et `{{ }}` |
| Flux de contrôle | `if` / `else`, `return` anticipé |
| Appels | appels directs à des fonctions non génériques du même fichier, récursivité comprise |
| Point d'entrée | `pub fn run()` ou `pub fn run(x: i32)`, renvoyant `i32`, `String` ou `&'static str` |
| Résultats | un `i32` en texte brut, du texte en HTML |

Ces constructions fonctionnent aussi, parce qu'elles se compilent vers les mêmes opérations, et sont
couvertes par des tests : `while`, `loop` avec `break`, `match` sur `i32` et `bool` (littéraux,
intervalles, `_`), fonctions sans valeur de retour.

Tout le reste est **signalé explicitement** au lieu d'être exécuté de travers. La réponse est HTTP 501,
avec la position et la construction, par exemple :

```console
$ curl http://127.0.0.1:8787/
rusterpret: hello.rs is valid Rust, but it goes beyond what this version can run.

Not supported yet:
  line 3, column 5: division (`/`)

Version 0.0.2 interprets one source file per page with functions, i32, bool, text (`&str` and `String`), tuples, references to local variables, constants, local variables, `+`, `-`, `*`, comparisons, if/else, loops, direct calls, return values and `format!` with `{}`. A page returns `i32` (sent as plain text) or text (sent as HTML).
```

Pas encore pris en charge, entre autres : `/`, `%`, `-` et `!` unaires, opérateurs bit à bit et de
décalage, `as`, tous les autres types (autres entiers, flottants, `char`, tableaux, slices),
structures, énumérations, traits, blocs impl, modules, variables statiques, génériques, fermetures,
boucles `for`, macros telles que `println!` et `assert!`, formatage autre que `{}` (par exemple
`{:?}` ou `{:x}`), et appels à la bibliothèque standard autres que les fonctions de texte ci-dessus.
Un second fichier source par page (`mod other;`, `include!`) est refusé.

## Fonctionnement

1. Rusterpret lit le fichier de la page demandée et conserve un instantané de son contenu.
2. Le front-end du compilateur Rust s'exécute dans un processus d'analyse séparé que Rusterpret lance
   et conserve : analyse syntaxique, vérification des types, vérification des emprunts. Rusterpret lie
   le compilateur comme une bibliothèque (`rustc_driver`). Aucun code objet n'est généré.
3. Le processus d'analyse demande au compilateur le MIR typé de chaque fonction.
4. Le MIR est traduit en une petite représentation propre à Rusterpret : affectations, arithmétique
   vérifiée, comparaisons, tuples, références, sauts, branchements, appels, opérations sur le texte et
   retours. Le processus d'analyse la renvoie au serveur.
5. L'interpréteur de Rusterpret exécute cette représentation dans le serveur : un cadre de pile par
   appel, des blocs de base, des variables locales.
6. Le résultat est envoyé comme réponse HTTP : un nombre en texte brut, du texte en HTML.

Pour le code utilisateur, le serveur n'exécute jamais `cargo run`, ne lance jamais de programme natif
généré et n'utilise jamais Miri. Les constantes nommées sont évaluées par le front-end du compilateur
pendant la préparation du fichier.

### Rechargement à chaud

À chaque requête, Rusterpret lit le fichier de la page et compare son contenu avec celui qu'il a
préparé en dernier pour ce fichier. Seul un contenu nouveau est préparé à nouveau. Les instructions
préparées sont réutilisées pour toutes les requêtes suivantes. Un fichier cassé ou non pris en charge
est mémorisé de la même façon, il n'est donc pas analysé de nouveau à chaque requête.

Chaque page est préparée séparément. Pendant qu'une page est analysée, les pages déjà préparées
continuent de répondre, et les requêtes portant sur le même nouveau contenu attendent une seule
préparation partagée.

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
| Aucune page ni aucun fichier pour l'adresse, une source `.rs`, un fichier caché | 404 | les fichiers recherchés |
| Autre méthode que `GET` | 405 | `Allow: GET` |
| En-tête de requête commencé mais incomplet après 5 secondes | 408 | court message |
| En-tête de requête de plus de 8 KiB | 431 | court message |
| Le fichier ne compile pas | 500 | le diagnostic du compilateur, inchangé |
| Erreur d'exécution (dépassement de capacité `i32`, limite atteinte) | 500 | fonction et cause |
| Fichier illisible | 500 | la raison |
| Rust valide hors de la partie prise en charge | 501 | position et construction |
| Le processus d'analyse a échoué (panique du compilateur, arrêt brutal, processus tué) | 503 | ce qui s'est passé. La requête suivante lance un nouveau processus d'analyse |

Une connexion qui n'envoie jamais rien est fermée sans réponse. Les navigateurs ouvrent de telles
connexions par anticipation.

Après une correction, la même adresse fonctionne de nouveau sans redémarrage. Un échec du processus
d'analyse ne met jamais fin au serveur : les pages préparées continuent de répondre, et le contenu en
échec est analysé de nouveau par la requête suivante.

### Erreurs d'exécution et limites

L'arithmétique est vérifiée exactement comme dans un build debug de Rust. Un dépassement de capacité
met fin à la requête, pas au serveur :

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: i32 overflow: 2000000000 * 2 does not fit in i32
```

Chaque requête peut exécuter au plus 10,000,000 pas, imbriquer au plus 1,000 appels et contenir au
plus 64 MiB de texte et de tuples. Un programme qui s'emballe est arrêté avec un message clair et le
serveur reste disponible. La limite de pas est atteinte après 100 à 110 ms sur la machine de test
Linux de la 0.0.2 et après environ 28 ms sur le Mac de la 0.0.1.

## Ligne de commande

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>]
```

Sans dossier ni fichier, c'est le dossier courant qui est servi.

Le serveur n'écoute que sur `127.0.0.1`. Le port par défaut est `8787`. Avec `--port 0`, le système
choisit un port libre et Rusterpret l'affiche.

## Prérequis en détail

Rusterpret utilise les mécanismes internes du compilateur, il lui faut donc une toolchain nightly
précise avec deux composants supplémentaires. L'installeur s'en charge. Les détails :

| Prérequis | Valeur |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Composants | `rustc-dev` (le compilateur sous forme de bibliothèque), `llvm-tools` (sans lui, l'édition de liens échoue avec `ld: library 'LLVM' not found`) |
| Espace disque | 1.0 GB pour la toolchain sous macOS, 1.4 GB sous Linux |
| Éditeur de liens | celui du système : sous macOS celui des Command Line Tools de Xcode (`xcode-select --install`), sous Linux un compilateur C `cc` (sous Debian et Ubuntu, celui de `build-essential`) |
| Plateforme testée | 0.0.2 : Ubuntu 26.04 sur x86_64 (`x86_64-unknown-linux-gnu`). 0.0.1 : macOS 27 sur Apple Silicon (`aarch64-apple-darwin`) |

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

Chaque commande de ce tableau a été exécutée sur la machine de test Linux avant la publication de la
0.0.2. Cette machine garde le port 8787 libre pour d'autres travaux, chaque `serve` y a donc été lancé
avec `--port` et un autre port, et chaque `curl` a interrogé ce port :

| Commande | Résultat |
| --- | --- |
| `rustup toolchain install` dans la copie de travail | installe `nightly-2026-11-14` avec les composants de `rust-toolchain.toml` |
| `cargo build --release` | 1.9 s depuis un répertoire cible vide, binaire d'environ 403 KB |
| `cargo run --release -- serve ./examples/calculator.rs` | sert sur `127.0.0.1` et répond `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | idem, sans cargo |
| `cargo install --path . --root <directory>`, puis `rusterpret serve ./examples/calculator.rs` | la commande installée sert sur `127.0.0.1` et répond `16` |
| `cargo package`, puis hors de la copie de travail `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | la crate telle qu'elle est publiée s'installe et sert |
| la même installation avec la toolchain stable | échoue comme décrit plus haut |
| `rusterpret serve hello.rs`, puis `curl http://127.0.0.1:8787/` | `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8` |
| `curl http://127.0.0.1:8787/` avec `examples/calculator.rs` | `16`, puis `18` après avoir remplacé `let x = 8;` par `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'` et `?x=-1` avec `run(x: i32)` | `14` et `0` |
| `rusterpret serve ./examples/site`, puis `curl` sur `/`, `/about` et `/double?x=21` | la page d'accueil avec `21 doubled is 42.`, la page statique en HTML, `42` |
| `let x = 21;` remplacé par `let x = 50;` dans `index.rs` | `50 doubled is 100.` à la requête suivante |
| ouverture de l'adresse dans un navigateur, modification du fichier, rechargement | non répété pour la 0.0.2, parce que le navigateur de la machine de test n'a pas le droit d'ouvrir des adresses locales. Dernière exécution avec la 0.0.1 sur le Mac |
| `cargo test` | 29 tests réussis |
| `cargo test --release --test acceptance benchmark -- --ignored --nocapture` | les mesures de `BENCHMARKS.md` |
| `uv run --no-project testctl.py full` | formatage, lint, tests, exécution aléatoire approfondie et paquet réussis |

L'installeur en une ligne et l'installation depuis crates.io ne peuvent être exécutés qu'une fois une
version rendue publique. Cette vérification est la dernière étape de chaque publication, et son
résultat est consigné dans le journal des modifications. Le chemin pour une machine sans Rust a été
exécuté avec un répertoire personnel vide, afin de ne rien modifier sur la machine de test. Son
résultat figure lui aussi dans le journal des modifications.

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

## Limites connues de la 0.0.2

- Un seul point d'entrée par page, avec au plus un paramètre, `x: i32`. Une page ne répond qu'avec la
  valeur que `run` renvoie : pas de codes de statut, d'en-têtes ni de cookies propres, et pas de
  formulaires, car seul `GET` est accepté.
- Un fichier est vérifié à l'arrivée d'une requête. Il n'y a pas de surveillance en arrière-plan.
- Seul le contenu le plus récent de chaque page est conservé. Revenir à un contenu antérieur le fait
  préparer à nouveau.
- Un thread par connexion, pas de keep-alive. C'est un serveur de développement pour une seule machine.
- Une analyse qui ne se termine jamais n'est pas arrêtée. La requête qui l'a lancée attend, les autres
  pages répondent.
- L'installation nécessite le gestionnaire de toolchains de Rust et 1.0 à 1.4 GB pour la toolchain
  épinglée.

## Licence

Rusterpret est distribué sous l'une ou l'autre des licences suivantes

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

à votre choix.

Sauf mention contraire explicite de votre part, toute contribution que vous soumettez
intentionnellement pour inclusion dans Rusterpret, au sens de la licence Apache-2.0, est placée sous la
double licence ci-dessus, sans conditions ni clauses supplémentaires.
