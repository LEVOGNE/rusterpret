<p align="center">
  <img src="../logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

[English](../../README.md) · [Deutsch](../de/README.md) · [Español](../es/README.md) · **Français** · [Türkçe](../tr/README.md) · [العربية](../ar/README.md)

<p align="center">
  <img src="../demo.gif" alt="Playground de Rusterpret : le compilateur signale une erreur de type dans l’aperçu, la ligne 2 est corrigée et la page affiche Total: 42" width="900">
</p>

## Utiliser avec Codex ou Claude Code

Un assistant peut écrire une page Rust avec Rusterpret, lire ce que le compilateur en dit, la
corriger et l'exécuter, pendant que vous regardez le résultat dans votre navigateur.
[Installez Rusterpret](#installation) d'abord. Ouvrez ensuite un terminal dans un dossier vide et
lancez l'un des deux clients avec Rusterpret comme serveur MCP pour ce dossier :

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
```

```console
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

Les deux commandes donnent le serveur au client pour cette session seulement ; `codex mcp add` et
`claude mcp add` l'écriraient dans la configuration du client. Le serveur vit aussi longtemps que
la session, et il sert aussi le dossier à votre navigateur, sur un port libre de `127.0.0.1` que
le système choisit. L'assistant reçoit l'adresse de Rusterpret et vous la donne. Donnez-lui ce
prompt :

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

Cela a tourné le 2026-12-04 sur un MacBook avec Apple M5 Max et macOS 27.0.1, avec le code de
cette version, dans l'interface interactive de Codex CLI 0.174.0 et de Claude Code 2.1.336. Chaque
client a écrit `index.rs`, a reçu le statut 500 avec `error[E0308]: mismatched types` à
`index.rs:2:22`, a modifié la ligne 2, a reçu le statut 200 et a donné l'adresse. Un navigateur y
a affiché le diagnostic, puis « Total: 42 ». L'enregistreur de l'exécution a fixé le port à 29480,
car la machine n'autorisait à cette exécution qu'une plage fixe de ports.

Codex a demandé avant chaque appel d'un outil qui modifie des fichiers ou exécute une page, ici
`write` et `get` (« Allow the rusterpret MCP server to run tool "write"? »), et pas avant
`about`, qui ne fait que lire. Pendant le démarrage du serveur, il a parcouru le dossier avec son
propre shell sans demander. Claude Code demande selon le mode de permissions que vous réglez : dans
son mode par défaut, il a demandé « Do you want to proceed? » avant chaque appel d'un outil de
Rusterpret, `about` compris, et dans son mode automatique il n'a rien demandé.

Le premier démarrage prépare la bibliothèque standard, une fois. Avec un dossier de cache vide, les
outils sont arrivés à Codex 14.9 s et à Claude Code 12.1 s après le démarrage du client sur ce
MacBook, et les deux clients les ont attendus. Codex 0.174.0 a démarré le serveur une seconde fois
pendant qu'il attendait, et le second processus a trouvé la bibliothèque que le premier avait
préparée. Sous Linux, la préparation prend environ 15 s, et aucun client n'y a encore tourné. La
façon dont les clients ont été exécutés se trouve dans
[`research/2026-12-04-clients/`](../../research/2026-12-04-clients/mac-acceptance.txt).

**Enregistrer. Recharger. Voir.** Du Rust tout simple qui répond dans le navigateur à l'instant où le
fichier est enregistré.

Rusterpret est un interpréteur Rust doté de son propre serveur HTTP. Vous écrivez un fichier `.rs`
ordinaire, vous l'enregistrez et vous ouvrez une adresse. Rusterpret confie au vrai front-end du
compilateur Rust l'analyse syntaxique, la vérification des types et la vérification des emprunts du
fichier, puis exécute lui-même le résultat et renvoie la réponse. Modifiez le fichier, rechargez, et
c'est le nouveau code qui répond. Le processus du serveur ne redémarre jamais et rien n'est compilé
entre-temps. Un dossier de tels fichiers forme un site web : des pages écrites en Rust qui répondent
en HTML, à côté de fichiers ordinaires.

Ce que vous faites à la main, un programme peut le faire aussi : Rusterpret a un serveur MCP pour les
assistants et une API HTTP pour les scripts, voir [MCP et API](#mcp-et-api). Et `rusterpret playground`
place côte à côte, dans le navigateur, un éditeur et l'aperçu d'une page, voir
[Un playground dans le navigateur](#un-playground-dans-le-navigateur).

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

Au premier démarrage, `rusterpret` prépare la bibliothèque standard pour l'interprétation. Cela
prend environ 15 secondes, une seule fois, et ne demande aucun accès au réseau. Depuis la 0.1.29, il
y a deux bibliothèques préparées d'environ 101 MB chacune : une pour `rusterpret serve` sans
l'interface et une, dont les fichiers nomment la toolchain par le substitut `<toolchain>`, pour
l'interface pour les programmes (`--api`, `rusterpret mcp`, le playground). Une machine qui utilise
les deux voies garde les deux, et le premier démarrage dans la seconde voie prépare la seconde, de
nouveau environ 15 secondes. Ces 15 secondes sont celles de la machine Linux des mesures ; sur un Mac
avec Apple Silicon, trois premiers démarrages successifs ont pris 7.4, 8.1 et 8.5 secondes avec la
0.1.42.

Sur un Mac, le script vérifie d'abord la présence des Command Line Tools de Xcode, dont tout programme
Rust a besoin pour l'édition de liens. S'ils manquent, il s'arrête avant de télécharger quoi que ce
soit et indique la commande qui les installe. Sous Linux, il vérifie de la même façon la présence d'un
compilateur C (`cc`), parce que Rust s'en sert comme éditeur de liens. Si le script a dû installer
Rust, ouvrez ensuite un nouveau terminal pour que la commande `rusterpret` soit trouvée.

Si vous préférez les saisir vous-même, voici les deux commandes que le script exécute une fois Rust
présent :

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.49
```

`rusterpret --version` ou `-V` affiche la version installée, par exemple `rusterpret 0.1.49` ;
jusqu'à la 0.1.17, il affichait l'aide d'utilisation à la place.

Rusterpret 0.1.49 est testé sous Linux sur x86_64. Ses tests tournent aussi avec la bibliothèque
standard de macOS sur Apple Silicon, interprétée sous Linux. Sur un MacBook avec Apple M5 Max et
macOS 27.0.1, l'agent « Rusterpret Debugger » a installé la 0.1.7 avec l'installeur de ce README,
pris à l'étiquette `v0.1.7`, a servi la première page et sa modification, et a exécuté les tests :
deux d'entre eux ont échoué. La 0.1.8 modifie le serveur et le test pour les deux, et sur le même
MacBook, la 0.1.8 publiée s'est installée avec le même installeur, a servi la première page et sa
modification, et a réussi les 80 tests. Le code et les tests de la 0.1.9 ont réussi les 84 tests sur
le même MacBook après la publication de la 0.1.9, et la 0.1.10 publiée y a réussi son installation,
sa première page et sa modification, les 88 tests et l'exemple de stockage. La 0.1.11 publiée y a
réussi son installation, sa première page et sa modification, 86 de ses 90 tests et l'exemple de
stockage ; l'agent a laissé de côté les quatre tests qui remplacent un dossier pendant qu'un appel
s'exécute, si bien qu'ils n'ont pas tourné sur un Mac. Avant la publication de la 0.1.12, son code y
a réussi 86 de ses 93 tests en tant que version candidate `714fb6c`, les sept tests qui remplacent
un dossier pendant qu'un appel ou une lecture s'exécute étant laissés de côté de la même manière.
Avant la publication de la 0.1.13, son code y a réussi 94 de ses 106 tests en tant que version
candidate `aa1e014` : l'agent a laissé de côté les mêmes sept tests et trois qui tentent de lire
hors du dossier servi ou dans la session d'un autre visiteur, et les deux tests d'une session
derrière une machine virtuelle ne tournent que sous Linux. La page du playground y a été vérifiée
dans Chromium 158. Avant la publication de la 0.1.14, la section pour les assistants y a réussi ses
exécutions en tant que version candidate `45d925e`, avant sa fusion avec le playground de la 0.1.13,
ainsi que 87 de ses 98 tests : l'agent a laissé de côté les mêmes sept tests, deux dans lesquels une
page tente de contourner la limite du dossier servi, et deux qui démarrent le serveur sur un port
choisi par le système, ce que cette machine n'autorisait pas. Le code fusionné de la 0.1.14 et le
code de la 0.1.15 et de la 0.1.16 n'ont tourné que sous Linux avant leur publication, parce que la
machine de vérification n'était pas disponible. Après sa publication, la 0.1.17 s'est installée
depuis crates.io avec `--locked` sur le même MacBook, sa première modification a donné 1 puis 3
comme `cargo run`, et 217 de ses 226 tests y ont réussi : quatre ont échoué parce qu'ils attendaient
le côté natif de Linux, que la 0.1.18 pose par plateforme, et 5 ont été ignorés. Après sa
publication, la 0.1.18 a été installée depuis crates.io avec `--locked` sur un Mac sous macOS 27.3
sur arm64 : 225 de ses tests y ont réussi, 3 ont échoué parce qu'ils attendent le côté natif de
Linux et réussissent quand le Mac est nommé comme cible, 5 ont été ignorés et 7 laissés de côté.
Après sa publication, la 0.1.19 a été installée depuis crates.io avec `--locked` sur un Mac sous
macOS 27.3 sur arm64 : sa première modification a été servie par le même processus, un lockfile
absent a été écrit octet pour octet comme `cargo run --offline` l'écrit, et un workspace au-dessus
du dossier de cache a laissé la même bibliothèque standard sous trois formes. De ses 259 tests,
exécutés là sans cible nommée, 223 ont réussi, 3 ont échoué parce qu'ils prenaient le côté natif de
Linux et réussissent quand le Mac est nommé comme cible, 4 ont été ignorés et 29 laissés de côté :
ceux qui ont besoin d'un tube nommé ou d'une source de cargo redirigée, ceux qui échangent un
dossier pendant qu'un appel tourne, et celui qui lit la mémoire du serveur dans `/proc`. Après sa
publication, la 0.1.20 a été installée depuis crates.io avec `--locked` sur un Mac sous macOS 27.3
sur arm64 : son premier changement a été servi par le même processus, et sans l'interface un flag,
un niveau de lint et `env!("CARGO_PKG_NAME")` dans une page et dans une bibliothèque ont répondu
comme `cargo run` sur cette machine. Sur ses 270 tests, lancés là sans cible nommée, 231 ont réussi,
aucun n'a échoué, 3 ont été ignorés et 36 laissés de côté par les règles de la machine de la
vérification, aucun pour une propriété de macOS. Avant sa publication, le code de la 0.1.21 au
commit `0b3970f` a tourné sur le même Mac : un projet avec une bibliothèque nommée pour Windows et
un autre avec une bibliothèque nommée pour Linux ont répondu comme `cargo run`, chacun avec un
lockfile absent, périmé et à jour, et le lockfile était octet pour octet celui de cargo. Sur les 312
tests de ce commit, lancés là sans cible nommée, 259 ont réussi, aucun n'a échoué, 3 ont été ignorés
et 50 laissés de côté par les règles de la machine de la vérification. Après sa publication, la
0.1.21 installée depuis crates.io y a tourné aussi : une page a changé sous un même processus du
serveur et a répondu 200 avant et après, sur les 315 tests du tag 262 ont réussi, aucun n'a échoué,
3 ont été ignorés et 50 laissés de côté, et une bibliothèque nommée seulement pour Windows a répondu
comme `cargo run`, avec son lockfile octet pour octet. Après sa publication, la 0.1.22 installée
depuis crates.io avec `--locked` y a tourné aussi : une page a changé sous un même processus du
serveur et a répondu 200 avant et après, sur les 362 tests du tag 299 ont réussi, aucun n'a échoué,
13 ont été ignorés et 50 laissés de côté par les règles de la machine de la vérification, et un
workspace avec `members = ["crates/*"]` a répondu comme `cargo run` sans l'interface. Avant sa
publication, le code de la 0.1.23 y a tourné deux fois : un dépassement et une panique dans la
bibliothèque standard ont donné le message et le lieu de Rust natif par l'API HTTP et MCP, et les
processus qu'un serveur laisse ont été trouvés sans `/proc`. `cargo test` sans liste tenue à la main
n'y a pas tourné pour la 0.1.23 : l'agent qui vérifie laisse des tests de côté par les règles de sa
machine, 52 sur 368 à la première exécution, et 8 de plus n'ont pas tourné parce qu'il avait
désactivé `mkfifo`. Après sa publication, la 0.1.23 telle qu'installée depuis crates.io avec
`--locked` y a tourné aussi : une page a changé sous un seul processus serveur et a répondu 200
avant et après, et une valeur lancée avec `panic_any`, un dépassement de `pow` et un abandon après
une panique rattrapée ont donné par MCP le genre, le message et le lieu de Rust natif, l'abandon
avec le lieu de son appel, que Rust natif n'affiche pas. Sur les 372 tests du tag, lancés là sans
cible nommée, 290 ont réussi en entier, 2 ont réussi sans la partie qui lit `/proc` ou le pic de
mémoire, 8 ont annoncé ok sans avoir tourné parce que `mkfifo` était remplacé, aucun n'a échoué, 25
ont été ignorés et 47 laissés de côté par les règles de la machine de la vérification. Avant sa
publication, le code de la 0.1.24 y a tourné : derrière l'interface un crate a été compilé par un
compilateur avec un environnement vidé et a répondu comme nativement, et une panique à l'intérieur
d'un crate a nommé `<cargo-home>/vendor/…` dans la réponse, dans les données et dans le journal,
avec le cargo home écrit de deux façons. Sur ses 381 tests, 290 ont réussi en entier, 1 a réussi
sans le pic de mémoire, 8 ont annoncé ok sans avoir tourné parce que `mkfifo` était remplacé, aucun
n'a échoué, 25 ont été ignorés et 57 laissés de côté par les règles de la machine de la
vérification, parmi eux huit des dix nouveaux tests des lieux. Après sa publication, la 0.1.24 telle
qu'installée depuis crates.io avec `--locked` y a tourné aussi : derrière l'interface un crate local
a répondu `42` depuis un cache vide et `43` après une modification, comme nativement, et une panique
à l'intérieur a nommé `<cargo-home>` dans chaque réponse et dans le journal. Avant sa publication, le
code de la 0.1.25 y a tourné : des pages, des modules et une bibliothèque locale ont répondu comme
cargo avec et sans l'interface, et un module utilisé et non déclaré n'a reçu aucune indication
derrière l'interface. Un fichier hors du dossier servi dans ses différents états n'y a pas été
essayé. Après sa publication, la 0.1.25 telle qu'installée depuis crates.io avec `--locked` y a
tourné aussi : 16 comparaisons d'une page, d'un module et d'une bibliothèque locale avec
`cargo run`, avec et sans l'interface, ont concordé. Après sa publication, la 0.1.26 telle
qu'installée depuis crates.io y a tourné aussi : un crate d'une source de dossier qui inclut un
fichier par le chemin de son manifeste a répondu comme cargo derrière l'interface, et un module
désigné par un chemin absolu y a été refusé. Ce qu'un crate ou une page lit hors de son dossier n'a
pas été essayé sur un Mac. Avant sa publication, le code de la 0.1.27 y a tourné : 40 réponses de pages, de
modules, d'une bibliothèque locale et d'un crate ont concordé avec cargo, avec et sans
l'interface, et les tests sont passés sans aucun échec. Après sa publication, la 0.1.27 installée depuis crates.io avec `--locked`
y a tourné aussi : 36 réponses ont concordé avec cargo, avec et sans l'interface, et les tests
de l'étiquette sont passés sans aucun échec. Avant sa publication, le code de la 0.1.28 y a tourné :
un crate compilé de nouveau a répondu comme cargo, avec et sans l'interface, et un socket à la place
d'un module a été refusé avec 501. Après sa publication, la 0.1.28 installée depuis crates.io avec
`--locked` y a tourné aussi : une page, son changement et un changement d'un crate local ont répondu
comme cargo, avec et sans l'interface, et les tests de l'étiquette sont passés sans aucun échec, pour
la première fois sans liste de tests laissés de côté à la main. Avant sa publication, le code de la
0.1.29 y a tourné : sans l'interface, dix réponses étaient les mêmes octets que celles de la 0.1.28
installée, derrière elle la bibliothèque était nommée `<toolchain>` aussi par `/tmp` face à
`/private/tmp` et par un second nom de la toolchain, et les tests sont passés sans aucun échec et
sans aucun test laissé de côté à la main. Après sa publication, la 0.1.29 installée depuis crates.io
avec `--locked` y a tourné aussi : une page et son changement dans le même processus, la seconde
bibliothèque préparée à côté de la première après un démarrage avec l'interface, et les tests de
l'étiquette sans aucun échec et sans aucun test laissé de côté à la main.
Les versions 0.1.30 à 0.1.35 y ont tourné avant leur publication et, installées depuis crates.io
avec `--locked`, après celle-ci, et les tests de chaque étiquette sont passés sans aucun échec et
sans aucun test laissé de côté à la main. Pour la 0.1.33, une page qui est une cible de son paquet a
répondu avec le nom que `cargo run` donne à cette cible, dans quatre cas avec et sans l'interface,
et un fichier seul a gardé `rusterpret_source`.
La 0.0.1 a été testée sous macOS sur Apple Silicon.
Windows n'est pas encore pris en charge.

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
rusterpret 0.1.49 serving hello.rs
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
entier jusqu'à 128 bits, de type `bool`, de type `&str` et de type `Option<&str>`, qui vaut `None`
quand la valeur manque :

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
- Un fichier sans extension ne prend pas l'adresse d'un programme du même nom : si `about.rs` et un
  fichier `about` existent tous les deux, c'est le programme qui répond sous `/about`, et la réponse
  et le journal nomment `about` de la même manière. Ce fichier n'a pas d'autre adresse : un
  navigateur ne l'obtient donc pas tant que le programme est là. L'interface pour les programmes le
  lit toujours.
- Chaque page est préparée et mise en cache séparément. `?x=` fonctionne sur toute page dont `run`
  prend `x`.
- Les fichiers `.rs` ne sont jamais livrés comme fichiers, pas même sous `/index.rs`. Les fichiers et
  dossiers dont le nom commence par un point ne sont pas livrés, pas plus que ce vers quoi un lien
  symbolique pointe hors du dossier.
- Une adresse ne trouve un fichier que dans la graphie de son nom dans le dossier : `/About` ne
  trouve pas `about.rs`. C'est construit pour un système de fichiers qui ne distingue pas les
  majuscules des minuscules, comme celui d'un Mac, et vérifié sous Linux et, avec la 0.1.8 et la
  0.1.9, sur un Mac.
- Le type de contenu suit l'extension : HTML, CSS, JavaScript, JSON, manifeste web, SVG, PNG, JPEG,
  GIF, WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, sinon `application/octet-stream`.
  Les fichiers sont transmis en flux, sans être chargés en mémoire.
- Le HTML est envoyé avec `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` : une
  page peut charger des styles, des scripts et des images depuis le même serveur et rien d'autre.
  Toutes les autres réponses reçoivent `default-src 'none'`.

## Formulaires

Une page peut répondre à un formulaire. À côté de `run`, elle déclare `pub fn post`, que le serveur
appelle pour un `POST` vers l'adresse de la page. Ses paramètres sont retrouvés par leur nom dans le
formulaire, comme ceux de `run` le sont dans l'adresse. Une fonction qui veut choisir son statut et
un en-tête `Location` renvoie une structure avec les champs `status: u16`,
`location: Option<String>` et `body: String`. Vous choisissez le nom de la structure. Un paramètre
de type `Option<&str>` vaut `None` quand la valeur manque.

`examples/formular/vorgang.rs` affiche une affaire avec un bouton « Erledigt ». Le bouton envoie le
numéro de l'affaire à la même adresse, la page répond `303 See Other`, et le navigateur suit la
redirection jusqu'à une confirmation :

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

`run(erledigt: Option<&str>)` affiche l'affaire avec son formulaire quand `erledigt` manque, et la
confirmation pour `/vorgang?erledigt=A-101`. `Antwort::seite` enveloppe un texte dans un document
HTML avec le statut donné.

```console
$ rusterpret serve ./examples/formular
```

Ouvrez http://127.0.0.1:8787/vorgang dans votre navigateur et appuyez sur « Erledigt ». Le navigateur
affiche la confirmation sous `/vorgang?erledigt=A-101`. Un rechargement redemande cette adresse et
n'envoie pas le formulaire une seconde fois. Modifiez un texte dans `vorgang.rs`, enregistrez et
rechargez : le serveur, toujours en marche, affiche le nouveau texte.

La même chose avec `curl`, qui montre le statut et l'en-tête `Location` :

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

La confirmation dit que le formulaire a été traité. Cette page ne stocke rien, l'affaire est donc de
nouveau ouverte à la visite suivante. Comment une page garde ce qu'on lui envoie, la section suivante
le montre : [Stocker des données](#stocker-des-données).

Un programme envoie le même formulaire par l'interface, avec `run` et les champs dans `form`. Lancé
avec `--api` et le jeton `my-secret`, le serveur répond :

```console
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' -d '{"page":"/vorgang","form":{"id":"A-101"}}' http://127.0.0.1:8787/.rusterpret/api/run
{"status":303,"content_type":"text/html; charset=utf-8","headers":{"Location":"/vorgang?erledigt=A-101","X-Rusterpret-Steps":"960","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"fresh"},"body":"","encoding":"utf-8","bytes":0,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
```

L'outil `run` du serveur MCP accepte le même `form`. L'interface ne suit pas le `Location` : le
programme le lit et le demande avec `get`.

Ce que le serveur fait d'un formulaire :

- Il n'accepte un formulaire que depuis sa propre adresse. `Host` doit être `127.0.0.1:<port>` ou
  `localhost:<port>`, un `Origin`, si le navigateur en envoie un, doit nommer cette adresse, et
  `Sec-Fetch-Site: cross-site` ou `same-site` est refusé. Sinon, la réponse est 403 : un autre site
  web ouvert dans le même navigateur ne peut donc pas envoyer de formulaire à une page.
- Il lit `application/x-www-form-urlencoded`, avec `+` pour un espace et `%XX` pour un octet
  d'UTF-8. Les autres encodages, comme `multipart/form-data`, reçoivent un 415.
- Il lit au plus 64 KiB. Un `Content-Length` plus grand reçoit un 413 avant que le corps soit lu. Un
  corps qui se termine avant son `Content-Length` reçoit un 400, un corps qui cesse d'arriver pendant
  5 secondes un 408, et `Transfer-Encoding` un 400.
- Un champ manquant reçoit un 400 et son nom, sauf si le paramètre est un `Option<&str>`, qui vaut
  alors `None`. Un champ donné deux fois ou qui n'est pas de l'UTF-8 valide en encodage-pourcent
  reçoit un 400 et son nom, même pour un `Option<&str>`.
- Une page sans `pub fn post`, et un fichier du dossier, répondent à un formulaire par 405 et
  `Allow: GET`. Une `fn post` privée est une fonction ordinaire de la page, pas un point d'entrée.
- Le statut d'une réponse de page est l'un des statuts 200, 201, 202, 301, 302, 303, 307, 308, 400,
  403, 404, 409, 410, 422, 429, 500 et 503. Un `Location` est un chemin sur ce serveur : il commence
  par un seul `/` et ne contient que des caractères ASCII visibles. Un statut de 300 à 399 en exige
  un. Une page qui répond autrement reçoit un 500 avec la raison.
- Le corps d'une réponse de page est envoyé en HTML.

## Stocker des données

Une page garde des données dans des fichiers, avec `std::fs` comme dans tout programme Rust. Ce
qu'elle écrit est là à la requête suivante et après un redémarrage du serveur. `examples/ablage/`
marque des affaires comme réglées et les garde dans `.daten/erledigt.txt` :

```console
$ cd examples/ablage
$ rusterpret serve
```

Ouvrez http://127.0.0.1:8787/vorgaenge, appuyez sur « Erledigt » à côté de A-101, arrêtez le serveur
avec Ctrl+C, relancez-le et rechargez : A-101 est toujours réglée. `vorgaenge.rs` affiche la liste et
reçoit le formulaire, `speicher.rs` stocke une affaire. Stocker, c'est du Rust ordinaire :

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

Le verrou empêche que deux requêtes qui stockent en même temps lisent toutes deux l'ancienne liste :
le serveur exécute chaque requête sur un thread qui lui est propre. La liste entière est écrite dans
un nouveau fichier, renommé par-dessus l'ancien : un lecteur voit donc l'ancienne liste ou la
nouvelle, et une écriture qui échoue laisse l'ancienne liste telle qu'elle était. `post` ne répond
`303 See Other` qu'une fois cette fonction revenue, et le serveur n'envoie une réponse que lorsque la
fonction est revenue : le navigateur reçoit donc la confirmation après le stockage de l'affaire. Un
formulaire envoyé deux fois ne stocke son affaire qu'une fois.

La même chose avec `curl`, lancé dans une copie de `examples/ablage` :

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

Le 500 vient de la page, qui en donne la raison ; il n'a pas de `X-Rusterpret-Error`, qui marque les
erreurs de Rusterpret lui-même.

Ce qu'une page peut faire avec des fichiers :

- lire et écrire : `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`,
  `File::create_new`, `OpenOptions`, `Read`, `Write` et `Seek`, `BufReader`, `BufWriter`,
  `set_len`, `try_clone`, `fs::copy`
- dossiers et noms : `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`,
  `fs::remove_dir_all`, `fs::rename`, `fs::metadata`, `fs::read_dir` avec le nom, le chemin, le type
  et les métadonnées de chaque entrée, `fs::canonicalize`, `std::env::current_dir`,
  `std::env::set_current_dir`, `std::path::absolute`
- liens, permissions et dates : `std::os::unix::fs::symlink`, `fs::read_link`,
  `fs::symlink_metadata`, `fs::hard_link`, `fs::set_permissions`, `File::set_permissions`,
  `File::set_times`, `File::set_modified`
- durabilité et verrous : `sync_all`, `sync_data`, `File::lock`, `lock_shared`, `try_lock`,
  `try_lock_shared`, `unlock`

Une erreur a le code et le texte que donne le système, comme dans un programme natif, et un test
compare 35 cas avec le même fichier compilé par `rustc`, sous Linux et sur un Mac. L'ordre des
entrées d'un dossier est celui que donne le système, que le Rust natif ne promet pas non plus : le
test compare donc les noms triés. Un chemin qui se termine par une barre oblique suit les règles de
chaque système : macOS suit un lien placé avant la barre oblique, Linux non. Chaque fichier et chaque
dossier qu'une requête ouvre est fermé quand la requête se termine.

Le dossier de travail d'une page est le dossier servi, ou le dossier du fichier quand le serveur sert
un seul fichier : `std::env::current_dir` le donne, et `fs::canonicalize` et `std::path::absolute`
donnent des chemins sous ce dossier, comme dans un programme natif lancé dans ce dossier.
`std::env::set_current_dir` le change en un autre dossier sous le dossier servi pour le reste de la
requête. La requête suivante repart du dossier servi.

Une requête qui attend un verrou que tient une autre requête ou un autre programme attend au plus
30 secondes. Elle se termine alors avec un 500, `X-Rusterpret-Error: runtime` et un message qui nomme
le fichier, et le journal du serveur dit qu'elle a abandonné. `--lock-limit` fixe une autre limite,
voir [Ligne de commande](#ligne-de-commande). Une page qui verrouille un fichier qu'elle tient déjà
par un autre `File`, ce qui attendrait indéfiniment dans un programme natif, reçoit aussitôt un 501.

**Une page n'atteint que les fichiers sous le dossier servi.** Un chemin relatif part du dossier que
le serveur sert, y compris pour une page dans un sous-dossier, ou du dossier du fichier quand le
serveur sert un seul fichier. Un chemin qui en sort, avec `..`, comme chemin absolu ou par un lien
symbolique, met fin à la requête avec un 501 et nomme le chemin. Il ne reçoit pas pour réponse une
erreur qu'un programme pourrait prendre pour la réponse du système. Cela vaut pour chaque appel
ci-dessus : un lien qu'une page crée doit lui aussi mener dans le dossier au moment où il est créé,
une copie, un lien physique et une modification des permissions ne prennent que des chemins qui s'y
trouvent, et la lecture d'un lien qui mène au-dehors, avec `fs::read_link` ou
`fs::symlink_metadata`, se termine par un 501. La cible d'un lien qu'une page crée ne peut pas non
plus contenir `..`, même quand elle mène à l'intérieur : un tel lien mènerait ailleurs dès qu'une
page ou l'interface le déplacerait, lui ou un dossier au-dessus de lui, si bien que la requête se
termine par un 501, de même pour un lien physique qu'une page crée d'un tel lien. Une cible relative sans `..` descend depuis le dossier du lien, une cible absolue
nomme un seul endroit, et aucune ne mène au-dehors après un déplacement. Un lien que vous posez
vous-même peut contenir `..`, et un lien d'une page peut passer par lui. Quand un déplacement fait
mener un tel lien au-dehors, chaque accès par lui est refusé comme tout autre chemin qui mène
au-dehors, par une page, par l'interface et par le compilateur. Un programme extérieur à Rusterpret
qui travaille dans le dossier suit le lien comme le fait le système. `fs::read_dir` liste les noms d'un dossier tels que le système les donne, y
compris un lien qui mène au-dehors. La frontière tient aussi pendant que les dossiers d'un chemin
changent : chaque chemin est parcouru depuis un descripteur ouvert du dossier servi, un dossier à la
fois, et utilisé relativement au dossier ouvert qui contient son dernier nom, de sorte qu'un dossier
remplacé par un lien vers ailleurs pendant qu'un appel s'exécute ne peut pas mener l'appel
au-dehors. Le serveur lit de la même manière un fichier qu'il livre et la source d'une page, de
sorte qu'un lien qu'une page crée après que le serveur a vérifié une adresse ne peut pas non plus
mener la réponse au-dehors. Le serveur ne livre aucun fichier dont le chemin a une partie qui
commence par un point : les données d'un dossier comme `.daten` ne peuvent donc pas être récupérées
par un navigateur.

Tant que l'interface pour les programmes est active, une page n'atteint que les fichiers que
l'interface atteint : le fichier servi seul quand le serveur sert un seul fichier, et sinon aucun
chemin dont une partie commence par un point. Les autres chemins reçoivent alors un 501, de même que
le listage d'un dossier qui contient un tel nom, quand `fs::read_dir` l'atteint, et un lien vers un
tel nom (voir
[Ce qu'une page peut lire tant que l'interface est active](#ce-quune-page-peut-lire-tant-que-linterface-est-active)).
`examples/ablage` stocke avec `rusterpret serve`. Une page qui doit aussi stocker par l'interface
garde ses données dans un dossier sans point, que le serveur livre aussi à un navigateur.

## Une bibliothèque de crates.io

Un dossier avec un `Cargo.toml` et un `Cargo.lock` est un projet, et ses pages peuvent appeler les
bibliothèques dont dépend le projet. `research/2026-12-04-first-crate/project/` est un tel projet,
celui qu'utilisent les tests du premier crate externe, dans un checkout de ce dépôt : sa page
`index.rs` appelle `strsim` 0.11.1 de crates.io.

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

Remplacez `"cafe"` par `"Kanu"`, enregistrez et rechargez : `3`. `cargo run` du même projet affiche
aussi `1` et `3`.

**Quand le serveur démarre sur un projet, il prépare les dépendances avant d'afficher son adresse.**
Il exécute `cargo metadata` et `cargo check` de la toolchain de Rusterpret, contre la bibliothèque
standard qu'il a préparée, pour que le compilateur conserve le MIR de chaque fonction d'une
dépendance. Rien n'est lié et aucun code d'une dépendance ne s'exécute : l'interpréteur exécute leur
MIR comme il exécute celui de la page. Cargo tourne hors ligne (`--frozen`) avec votre dossier de
cargo : il utilise ce que votre propre `cargo build` ou `cargo fetch` a téléchargé, et **Rusterpret
ne télécharge rien**. Quand une source manque, la page répond 500 avec le message de cargo et le
conseil d'exécuter une fois `cargo fetch` dans le projet. Depuis la 0.1.20, cette préparation prend
environ un tiers du temps de la 0.1.19, 115 à 118 ms au lieu de 310 à 315 ms à un démarrage
ultérieur sur un projet avec une crate, parce que cargo garde ce que le compilateur lui a dit ; les
tableaux sont dans [`BENCHMARKS.md`](BENCHMARKS.md). Depuis la 0.1.19, Rusterpret écrit `Cargo.lock`
là où `cargo run` l'écrirait : quand le fichier manque ou ne correspond pas à `Cargo.toml`, et
seulement quand cela ne demande pas le réseau. Le journal le dit et `describe` nomme le fichier sous
`dependencies.written`. Depuis la 0.1.21, cela vaut aussi pour un lockfile qui nomme un paquet dont
plus personne n'a besoin : il perd ce paquet comme `cargo run` le retire, et un lockfile que cargo
laisserait tel quel n'est pas touché. Rien d'autre n'est écrit dans le projet, et ce que cargo
vérifie reste dans le dossier de cache, pas dans le dossier `target` du projet.

**Une modification d'une page ne prépare que la page.** Une modification de `Cargo.toml`, de
`Cargo.lock` ou d'un fichier de configuration de cargo prépare de nouveau les dépendances, et la
requête suivante attend cela, jusqu'à la limite d'une analyse (`--analysis-limit`). À la limite,
elle reçoit un 503, et la préparation continue pour une requête ultérieure. Quand cargo échoue, la
page répond 500 avec le message de cargo, et le serveur continue de servir ; les dépendances sont
préparées de nouveau quand l'un de ces fichiers change ou quand le serveur démarre. Une page d'un
projet est compilée avec l'édition de son paquet et les features que son paquet active. L'opération
`describe` de l'interface nomme l'état des dépendances et leurs paquets.

**Ce que Rusterpret refuse avant que `cargo check` ne s'exécute.** Ce que demande un projet, c'est
cargo lui-même qui le décide : Rusterpret lit le graphe de `cargo metadata` et le plan de
`cargo check --unit-graph`, qui énumère chaque unité que `cargo check` construirait sans en
construire aucune, et jamais le texte de `Cargo.toml` à lui seul. Il refuse avec 501 :

- un script de build et une macro procédurale, et tout ce qui serait construit pour votre machine
  afin d'y être exécuté, parce que `cargo check` l'exécuterait en natif ;
- une source autre que crates.io et vos propres bibliothèques : une dépendance de git ou d'un autre
  registre, une dépendance de chemin hors du dossier servi et un paquet que `[patch]` ou `[replace]`
  prend dans un dossier, voir [Vos propres bibliothèques](#vos-propres-bibliothèques) ;
- un projet à l'intérieur du workspace d'un dossier parent, et un workspace sans paquet à sa racine.

Cargo refuse lui-même chaque fonctionnalité instable que demande `cargo-features` dans un manifeste,
quelle que soit son écriture, parce que Rusterpret le lance avec `-Zallow-features=` : par une telle
feature, un profil pourrait faire charger au compilateur une bibliothèque de code natif alors qu'il
ne fait que vérifier. Une fonctionnalité que cargo a stabilisée, comme `edition2024`, il l'accepte,
comme en natif, et une liste vide aussi. Depuis la 0.1.44, un projet que cargo refuse ainsi reçoit
une réponse 501 et non le 500 d'un diagnostic, et la réponse nomme le fichier. Deux choses doivent
être vraies pour cela : Rusterpret trouve lui-même l'endroit, en lisant les manifestes que cargo lit
pour le projet (le sien, ceux de ses bibliothèques locales, celui vers lequel pointe
`package.workspace` ou ceux des dossiers au-dessus jusqu'au premier workspace) à la recherche de
`cargo-features` et les fichiers de configuration à la recherche d'une table `unstable` ; et cargo
dit que la fonctionnalité n'est pas dans la liste des fonctionnalités autorisées. Un projet avec une
telle ligne dont cargo échoue pour une autre raison garde son 500 et son message. Depuis la 0.1.45,
un crate d'un registre dont le propre manifeste demande une fonctionnalité instable de cargo est lu
pour cela aussi et nommé dans la réponse, « the manifest of the crate `…` », aussi là où il se
trouve sous `registry/src` du cargo home (jusqu'à la 0.1.44, un 500 avec le message de cargo). Et
depuis la 0.1.45, `rustflags` dans un profil, à côté de `[unstable] profile-rustflags = true` dans
une configuration de cargo, ce qui se construit en natif, reçoit un 501 qui nomme le fichier ; sans
le déblocage, il reste le 500 que donne aussi `cargo run`. `codegen-backend` et
`panic = "immediate-abort"` dans un profil restent un 500 quand une configuration les débloque : en
natif, le premier a besoin d'un vrai backend du compilateur, et `cargo run` refuse le second sans
une bibliothèque standard construite pour lui. Les réglages instables de cargo qui pourraient faire
la même chose ou changer l'éditeur de liens, venant d'une
configuration ou de l'environnement, sont désactivés à chaque appel. Cargo lit une copie privée
exactement du `Cargo.toml` et du `Cargo.lock` que Rusterpret a lus, de sorte qu'un fichier écrit
pendant que cargo travaille n'est pas ce que cargo vérifie. En dernière couche, l'éditeur de liens
des scripts de build et des macros procédurales est un programme qui n'existe pas, et aucun wrapper
de rustc d'une configuration n'est utilisé.

**À qui cela fait confiance.** Sans l'interface pour les programmes, Rusterpret prépare les
dépendances avec la même confiance que votre propre `cargo build` : avec votre environnement et
votre configuration de cargo, qui peut encore fixer `[patch]`, `[source]`, `paths` et `include`
pour la préparation. Sans l'interface, un nom de `[env]` atteint une page ou une
bibliothèque qui le demande avec `env!` ou `option_env!`, comme nativement. Un nom qui commence par
`RUSTERPRET_` est réservé à Rusterpret : depuis la 0.1.27, une configuration qui en définit un sous
`[env]`, avec ou sans `force`, reçoit un 501 avec ce nom, avec et sans l'interface. Depuis la 0.1.41, il en va de même pour une variable par laquelle le chargeur de programmes, la bibliothèque C ou un
shell charge du code dans un programme (`LD_*`, `DYLD_*`, `GCONV_PATH`, `GETCONF_DIR`, `BASH_ENV`, `ENV`,
`BASH_FUNC_*`, `SHELLOPTS`, `BASHOPTS`, `PS4`, `IFS`) : le
projet reçoit un 501, avec l'interface et sans. De la 0.1.16 à la 0.1.40, `LD_PRELOAD`
sous `[env]` chargeait la bibliothèque qu'il nomme dans le compilateur et dans les processus de Rusterpret. Tant que l'interface est
active, un projet reçoit un 501 dès qu'une configuration de cargo qui vaut pour lui définit `[env]`,
quoi que demande la page, et la réponse ne nomme aucun nom, aucune valeur ni aucun fichier. Tant que
l'interface est active, il protège contre ce que peut écrire un programme qui la pilote ou une page,
c'est-à-dire les fichiers sans point du dossier servi : ils peuvent écrire `Cargo.toml`, mais aucun
dossier `.cargo`, cargo ne reçoit pas d'autre environnement que `PATH`, `HOME` et `TMPDIR`, et un
réglage de `[unstable]` qui n'est ni vrai ni faux est refusé. Le message de cargo n'atteint alors ni
la réponse ni le journal de l'interface, parce que cargo cite les fichiers qu'il lit, y compris un
`Cargo.toml` hors du dossier servi que nomme une dépendance de chemin ; la réponse nomme le type
d'échec et le fichier du dossier de cache où vous trouvez le message. Avec `--api` ou `rusterpret
mcp`, le serveur ne démarre pas quand le dossier servi se trouve dans son dossier de cache, ou son
dossier de cache dans le dossier servi sous un premier nom sans point ; sous un premier nom avec
point, comme `.cache` quand vous servez votre dossier personnel, le cache reste hors de portée de
l'interface et d'une page. Il ne démarre pas non plus quand le chemin de son dossier de cache passe
par un dossier ou un lien de la partie visible du dossier servi, parce qu'un programme pourrait
alors décider où le prochain démarrage place le cache. Fixez alors `RUSTERPRET_CACHE`. Une session
du playground ne prépare pas de dépendances et répond à un `Cargo.toml` qu'il n'y est pas pris en
charge. Un serveur qui sert un seul fichier ne lit aucun `Cargo.toml`. Le dossier de cache
appartient à l'utilisateur qui lance le serveur et n'a pas sa place sous le dossier servi : il
contient la bibliothèque standard préparée et ce que cargo garde pour un projet, dont les réponses
du compilateur, et qui peut y écrire décide de ce qu'une page répond. Sans l'interface, une page y
écrit avec vos droits quand le dossier se trouve sous le dossier servi.

## Vos propres bibliothèques

Une application faite de plusieurs paquets Rust nomme ses propres bibliothèques avec un `path`. Un
projet peut le faire pour des bibliothèques situées sous son dossier.
`research/2026-12-05-local-library/project/` est un tel projet : son `Cargo.toml` nomme
`mylib = { path = "mylib" }`, et sa page appelle une de ses fonctions.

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

Remplacez `self.start + 1` par `self.start + 2` dans `mylib/src/lib.rs`, laissez la page telle
quelle, enregistrez et rechargez : `2`. `cargo run` du même projet affiche lui aussi `1` et `2`. Il
en va de même par l'API HTTP, MCP sur HTTP et MCP sur l'entrée standard, quand un programme écrit le
fichier de la bibliothèque avec `write` et appelle `run`.
`describe` nomme chaque bibliothèque locale sous `libraries` de `dependencies`, avec son nom, son
chemin, les arguments avec lesquels elle est compilée et les bibliothèques qu'elle utilise, et les
réglages de la page sous `page`.

**Une modification d'une bibliothèque prépare la bibliothèque et la page, sans cargo.** Cargo
planifie les bibliothèques locales au démarrage du serveur et quand `Cargo.toml`, `Cargo.lock` ou un
fichier de configuration de cargo change : le plan de `cargo check --unit-graph` donne à chaque
bibliothèque son édition, ses features, son profil et ses dépendances. Le processus d'analyse
compile ensuite la bibliothèque lui-même, avec les arguments que `cargo check -v` passe à `rustc`
pour la même unité, ce qu'un test compare. Chaque compilation donne à la bibliothèque un nouveau nom
pour le compilateur, si bien qu'aucune traduction d'une version antérieure ne s'exécute, même quand
seul le corps d'une fonction a changé sous le même nom et la même signature. Cargo lui-même ne
distinguerait pas les deux : il nomme un paquet de chemin d'après son emplacement, non d'après son
contenu. Ce qui décide si la bibliothèque est compilée de nouveau, c'est le contenu des fichiers
qu'elle lit, si bien qu'un fichier dont l'heure recule est lui aussi reconnu. Les fichiers qu'une bibliothèque lit sont surveillés comme les fichiers
d'une page, si bien qu'une modification d'un de ses modules, ou un fichier de module qui manquait et
qui est écrit, la prépare de nouveau à la requête suivante.

Ce qui s'exécute :

- des bibliothèques sous le dossier du projet, nommées par un chemin relatif dans son `Cargo.toml` ;
- une bibliothèque qu'une autre bibliothèque locale utilise, nommée par un chemin relatif dans le
  `Cargo.toml` de cette bibliothèque ;
- leurs dépendances de crates.io, leurs features telles que le projet les active, leurs éditions
  2021 et 2024, et le profil du projet avec ses vérifications de dépassement.

Un test exécute un projet de deux bibliothèques, l'une de l'édition 2021 avec une feature et
`strsim` de crates.io, l'autre de l'édition 2024, par le serveur et par `cargo run`, avec la feature
activée et désactivée, un dépassement et une panique, et compare chaque réponse. Dans chaque
bibliothèque, la valeur temporaire d'un `if let` est libérée comme son édition le décide.

Depuis la 0.1.18, une bibliothèque peut aussi être nommée par un chemin absolu sous le dossier
servi, tant que l'interface pour les programmes est désactivée. Une bibliothèque que le projet ne
nomme que sous `[dev-dependencies]`, ou que sous `[build-dependencies]` alors que le projet n'a pas
de script de build, n'agit pas sur la page et est laissée de côté, comme `cargo run` la laisse de
côté. Depuis la 0.1.21, une bibliothèque nommée seulement pour une autre cible, par exemple sous
`[target.'cfg(windows)'.dependencies]`, est laissée de côté de la même façon, là où la 0.1.19 et la
0.1.20 répondaient 500 pour le projet. Une bibliothèque nommée par un chemin absolu dans un
manifeste et par un chemin relatif dans un autre est un seul paquet depuis la 0.1.36, comme cargo la prend ; auparavant, elle répondait 501.

Depuis la 0.1.22, le `Cargo.toml` de la page peut nommer des membres d'un workspace à côté de son
paquet : `members`, y compris par un motif comme `crates/*`, `exclude`, et ce que
`[workspace.package]`, `[workspace.dependencies]` et `[workspace.lints]` donnent aux membres. Un
membre est une bibliothèque locale comme une autre, le lockfile contient chaque membre comme
`cargo run` l'écrit, et un membre qui arrive sous un motif ou qui s'en va est suivi à la requête
suivante. Un membre que personne n'utilise n'est pas compilé, et son script de build ne tourne pas.
Tant que l'interface pour les programmes est activée, un motif avec une partie qui commence par `*`,
`?` ou un ensemble qui contient le point est refusé avec 501 : les motifs de cargo rencontrent des
noms qui commencent par un point, que l'interface n'atteint pas, et aucune réponse ne doit dire à un
programme si un tel nom est là. Ainsi l'habituel `members = ["crates/*"]` répond 501 tant que
l'interface est activée ; écrivez `members = ["crates/[a-z]*"]`, qui tourne avec et sans elle, ou
nommez les membres un par un.

Ce qui répond 501, pas encore pris en charge : un workspace sans paquet à sa racine ou avec des `default-members` qui laissent la page de côté, des `default-members` à côté de la page dont l'un a un binaire, entre lesquels `cargo run` ne peut pas choisir non plus (depuis la 0.1.36, les autres membres à côté de la page sont construits comme `cargo run` les construit et unissent leurs features à celles de la page), un `Cargo.toml` d'une bibliothèque locale de plus de 16 MiB, une bibliothèque
atteinte par un lien à l'intérieur du dossier servi, une bibliothèque nommée par un chemin absolu
tant que l'interface pour les programmes est activée et, comme auparavant, une bibliothèque avec un
script de build ou une qui est une macro procédurale, parce que cargo ou le compilateur
exécuteraient leur code en natif. Un chemin qui mène hors du dossier servi, directement ou par un
lien, est refusé avant que cargo n'y ouvre quoi que ce soit. Tant que l'interface pour les
programmes est activée, une bibliothèque sous un nom commençant par un point est refusée elle aussi,
et un refus ne nomme aucun paquet d'une bibliothèque locale. Une page ou une bibliothèque qui
demande avec `env!` ou `option_env!` une variable que cargo définit pour un paquet, comme
`CARGO_PKG_NAME`, reçoit la valeur que `cargo run` lui donne, et sans l'interface un nom de `[env]`
de la configuration de cargo aussi ; une variable que cargo et la toolchain définissent pour le
build lui-même, comme `LD_LIBRARY_PATH`, reçoit un 501 qui la nomme (les noms de macOS sont
`DYLD_LIBRARY_PATH` et `DYLD_FALLBACK_LIBRARY_PATH` ; le second a été exécuté sur un Mac avec la
0.1.42, le premier non). Une question pour une variable que Rusterpret définit ou lit pour lui-même,
`RUSTC_ICE` ou l'un des noms `RUSTERPRET_…` que le programme lit, reçoit un 501 qui la nomme quand
le processus d'analyse l'a, et `None` quand il ne l'a pas (depuis la 0.1.45 ; jusqu'à la 0.1.44, une
page recevait `Some("0")` pour `RUSTC_ICE`). Depuis la 0.1.47, il en va de même sous Linux pour
`MALLOC_ARENA_MAX` quand Rusterpret l'a fixée pour le processus d'analyse : la question reçoit un
501, là où une valeur que vous fixez pour le serveur est lue comme en natif sans l'interface. Depuis la 0.1.45, un crate que cargo compile pour le
projet lit `RUSTC_WRAPPER`, `RUSTC`, `CARGO_TARGET_DIR`, `CARGO_ENCODED_RUSTFLAGS`, l'éditeur de
liens de la cible et leurs parents tels que `cargo run` les donne dans l'environnement du serveur,
et non les valeurs que Rusterpret donne à cargo. Pour `PATH` et `RUST_RECURSION_COUNT`, la mesure
est `cargo run` avec le cargo de la toolchain épinglée lancé par son chemin, comme Rusterpret le
lance, et non par le proxy de rustup, qui place `$CARGO_HOME/bin` devant `PATH` et compte le second
un de plus ; pour un crate d'un registre, `RUST_TARGET_PATH` est un dossier vide de Rusterpret, et
une bibliothèque locale le lit comme nativement sous Linux (voir Limites connues). Depuis la
0.1.20, dix flags
pour le compilateur sont repris comme `cargo run` les reprend, depuis `build.rustflags` ou
`target.<…>.rustflags` dans une configuration de cargo et depuis `RUSTFLAGS` et ses parents dans
l'environnement du serveur : `--cfg`, `--check-cfg`, les niveaux de lint `-A`, `-W`, `-D`, `-F` et
`--force-warn`, `--cap-lints`, `-C overflow-checks` et `-C debug-assertions`. Tout autre flag reçoit
un 501 qui nomme le réglage et le flag, de même qu'un `build.target` pour une autre machine et, tant
que l'interface est activée, tout flag dans l'environnement du serveur. Les niveaux de `[lints]`
dans le `Cargo.toml` du projet ou d'une bibliothèque qu'il compile s'appliquent comme `cargo run`
les applique. `[patch]` et `[replace]` dans un `Cargo.toml` ou une configuration de cargo sont
refusés avant que cargo n'ouvre l'endroit qu'ils nomment.

Une bibliothèque compilée auparavant et reprise apporte ses avertissements à chaque préparation,
dans `diagnostics` et dans le journal du serveur, comme `cargo run` les montre à chaque fois, et les
limites des diagnostics valent pour la page et ses bibliothèques ensemble. Depuis la 0.1.18, une
bibliothèque locale peut activer une fonctionnalité instable avec `#![feature]`, comme le peut une
page et comme en natif avec la nightly épinglée. Pour une crate de crates.io, le compilateur répond
`E0725`, et depuis la 0.1.44 la page répond 501 et nomme la crate, quelle que soit la
fonctionnalité et quoi que cette crate signale d'autre, et ne dit pas si elle se construit en
natif ; une erreur d'une autre crate à côté garde le 500. Auparavant, c'était le 500 d'un
diagnostic.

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

Ceci est la version 0.1.49. La 0.0.1 était le premier chemin complet d'un vrai fichier `.rs` à une
réponse dans le navigateur, pour une partie volontairement minuscule du langage. La 0.0.2 a rendu ce
chemin correct et fiable. La 0.0.3 a exécuté pour la première fois du Rust ordinaire : vos propres
types de données, des modules et la bibliothèque standard. La 0.1.0 était la première version avec
un jalon prouvé : son arithmétique a été comparée à Rust natif sur 25,456 cas limites, où rien ne
différait, et sur les 70 fichiers de test du compilateur lui-même pour l'arithmétique, dont 66 se
terminent comme les programmes natifs et quatre sont signalés comme non pris en charge. Depuis la
0.1.0, une panique déroule la pile comme en Rust natif : `catch_unwind` l'intercepte et les
destructeurs s'exécutent. La 0.1.1 a durci cette version. La 0.1.2 a ajouté une interface pour les
programmes : un serveur MCP et une API HTTP. La 0.1.3 corrige l'interpréteur là où il appelle des
fonctions, entre autres des erreurs qui renvoyaient des résultats faux, les pires avec une fermeture
utilisée comme pointeur de fonction et avec un objet trait converti vers son second supertrait. Elle
fait commencer et finir une requête comme un processus, et elle exécute des appels ordinaires à la
bibliothèque que la 0.1.2 refusait, comme `collect` vers un `Result` et une recherche dans un long
texte. La 0.1.4 envoie au serveur les fonctions de bibliothèque traduites d'une page une seule fois
au lieu de le faire à chaque préparation, compare 22,400 appels avec le Rust natif, et sait répondre
quand une page appelle `std::process::exit`, demande le numéro de processus ou le texte d'une erreur
du système. La 0.1.5 permet à une page de répondre à un formulaire avec son propre statut et une
redirection. La 0.1.6 permet à une page de garder des données dans des fichiers sous son dossier,
afin que ce qu'envoie un formulaire soit toujours là après un redémarrage du serveur. La 0.1.7
prépare une seconde plateforme : elle répond à ce que la bibliothèque standard de macOS demande au
système, entre autres ses appels pour les fichiers, et elle mesure une installation neuve étape par
étape. La 0.1.8 apporte des modifications pour ce qu'une vérification sur un Mac a trouvé : une
adresse ne trouve un fichier que dans la graphie que garde son dossier. La 0.1.9 permet à une page
de lister un dossier, de copier un fichier, de demander son dossier de travail et des chemins
canoniques, de modifier des permissions et de créer et lire des liens, le tout sous le dossier
servi, et elle met fin à l'attente d'un verrou de fichier après une limite. La 0.1.10 lit chaque
branche que prend la bibliothèque standard parce que Rusterpret la prépare sous la forme qu'elle a
pour Miri, et corrige celle qu'une page voyait sans erreur : la ligne que nomme une panique à
l'intérieur de certaines fonctions de la bibliothèque. Elle garde aussi chaque ligne qu'une page
affiche, là où depuis la 0.1.0 se perdait une ligne qui commençait comme une note du hook de
panique, et sous macOS elle donne à `remove_dir_all` le résultat natif quand un dossier est
remplacé. La 0.1.11 utilise chaque chemin d'une page là où il a été vérifié, par des dossiers
ouverts, de sorte qu'un dossier remplacé par un lien pendant qu'un appel s'exécute ne peut pas le
mener hors du dossier servi, ce qui, avec la 0.1.10, laissait sortir 20 des 22 appels. Elle permet à
une page de changer son dossier de travail et de fixer les dates d'un fichier. La 0.1.12 fait de
même pour les opérations de l'interface pour les programmes, pour les fichiers que le serveur livre,
pour la source d'une page et pour les fichiers à partir desquels une page est compilée tant que
l'interface est active, de sorte qu'une page peut de nouveau créer et déplacer des liens tant que
l'interface est active. La 0.1.13 ajoute un playground : un éditeur et un aperçu d'une page dans le
navigateur, avec une session à elle pour chaque onglet, sur la machine qui l'exécute. La 0.1.14
permet à Codex et à Claude Code de le piloter par MCP : une section en tête de ce README montre
comment, et le dépôt contient une entrée pour le MCP Registry et un plugin pour Claude Code. La
0.1.15 exécute des pages qui appellent une bibliothèque de crates.io : un dossier avec un
`Cargo.toml` et un `Cargo.lock` est un projet, cargo prépare ses dépendances sans rien exécuter de
leur code, et l'interpréteur les exécute. La 0.1.16 donne à un assistant les avertissements et les
diagnostics du compilateur sous forme de données et la règle des paramètres d'une page avant sa
première page. La 0.1.17 exécute des pages dont le projet nomme des bibliothèques à lui avec un
chemin : le changement d'une fonction d'une telle bibliothèque donne le nouveau résultat à la
requête suivante. Elle refuse aussi ce qu'un programme natif exécute hors des fonctions qu'il
appelle, comme une fonction dans `.init_array`, l'assembleur, un nom de symbole fixe ou une
bibliothèque native que la toolchain ne nomme pas. Elle reste un outil de développement pour une
seule machine, et la liste de ce qu'elle ne sait pas encore exécuter se trouve plus bas.

## Ce que la 0.1.49 sait exécuter

Rusterpret 0.1.49 interprète du Rust ordinaire. Une page est un fichier `.rs` avec les modules qu'il
déclare.

| Domaine | Pris en charge dans la 0.1.49 |
| --- | --- |
| Types | tous les types entiers, `f32`, `f64`, `bool`, `char`, tuples, tableaux, slices, `&str`, références, pointeurs bruts, pointeurs de fonction créés à partir de fonctions et de fermetures |
| Vos propres types | structures, énumérations avec données, unions, blocs `impl`, traits avec méthodes par défaut, types et constantes associés, génériques, objets trait (`dyn`), surcharge d'opérateurs, `Drop` |
| Expressions | tous les opérateurs, conversions `as`, `match` avec intervalles, gardes et liaisons, `if let`, `let else`, fermetures des trois sortes, `?` |
| Flux de contrôle | `if`, `loop`, `while`, `for` sur n'importe quel itérateur, `break` et `continue` avec étiquettes, `return` anticipé, `async fn` et `.await` avec un exécuteur écrit dans la page |
| Paniques | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` et `take_hook`, destructeurs pendant le déroulement de la pile, `std::thread::panicking()`, `#[track_caller]` et `Location::caller()` |
| Bibliothèque standard | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, y compris d'objets trait et de slices, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, itérateurs et leurs adaptateurs, `collect` vers `Result` et `Option`, tri, recherche, y compris dans de longs textes, analyse de nombres, les fonctions mathématiques de `f64` et de `f32`, `format!` avec toutes ses options, `print!` et `println!` (vers le journal du serveur), `Instant` avec une horloge qui lui est propre et qui ne recule jamais, `SystemTime`, variables statiques, `thread_local!` avec et sans destructeurs, `std::thread::current()`, `std::alloc::System`, un `#[global_allocator]` de la page, d'une bibliothèque locale ou d'une crate de crates.io, atomiques, `Mutex` et `OnceLock` sur un seul thread, `std::process::exit` (qui reçoit pour réponse un 500 et le code de sortie), `std::process::id()`, `is_terminal()`, `io::Error` avec le texte d'une erreur du système |
| Threads | sous Linux, depuis la 0.1.47 : `std::thread::spawn`, `Builder` avec un nom et une taille de pile, `scope`, `join`, `park` et `unpark`, `yield_now`, `Mutex` et `RwLock` entre threads avec empoisonnement, `Condvar`, `Barrier`, `Once` et `OnceLock`, les canaux de `std::sync::mpsc`, atomiques et valeurs `thread_local!` de chaque thread. Les threads d'une requête se relaient dans l'unique interpréteur, voir [Threads](#threads). Depuis la 0.1.48, aussi ce qui attend un temps, avec ou sans threads : `thread::sleep`, `park_timeout`, `recv_timeout`, `Condvar::wait_timeout` et `wait_timeout_while`, jusqu'à 10 secondes d'attente dans une requête, et `available_parallelism`, qui répond 1. Pas sous macOS |
| Fichiers | sous le dossier servi : lecture, écriture, ajout en fin de fichier, positionnement, copie, création et suppression de fichiers et de dossiers, listage de dossiers, renommage, métadonnées, chemins canoniques, le dossier de travail et son changement, permissions, les dates d'un fichier, liens symboliques et physiques (un lien que la page crée, aussi comme lien physique d'un lien, ne contient pas `..` dans sa cible), `sync_all`, `File::lock` avec une limite de l'attente, avec les erreurs du système, voir [Stocker des données](#stocker-des-données). Sous macOS, ils ont été vérifiés sur un Mac avec l'exemple de stockage et les tests de la 0.1.8 à la 0.1.10, et avec 86 des 90 tests de la 0.1.11, avant et après sa publication |
| Code unsafe | pointeurs bruts, `transmute`, unions, `Box::into_raw`, 22 fonctions de `std::arch::x86_64` pour SSE2. Le comportement indéfini n'est pas détecté |
| Plusieurs fichiers | `mod name;` à côté de la page, dossiers de modules imbriqués (`outer.rs` avec `outer/inner.rs`, ou `tree/mod.rs`), `include_str!` |
| Bibliothèques | les dépendances que nomment un `Cargo.toml` et un `Cargo.lock` du dossier servi, de crates.io et déjà présentes dans le dossier de cargo, sans scripts de build ni macros procédurales, voir [Une bibliothèque de crates.io](#une-bibliothèque-de-cratesio), et vos propres bibliothèques sous ce dossier, voir [Vos propres bibliothèques](#vos-propres-bibliothèques). Exécuté avec `strsim` 0.11.1 et avec des bibliothèques locales des éditions 2021 et 2024. Refusé avec 501 : une bibliothèque locale atteinte par un lien, un workspace avec des membres, `panic = "abort"` dans le profil ; `[lints]` dans un `Cargo.toml`, les flags pour le compilateur, `[patch]` et `[replace]` ; `#![feature]` dans une crate de crates.io donne `E0725` ; la crate `libc`, et avec elle toute crate qui l'utilise, est refusée pour son script de build |
| Point d'entrée | `pub fn run`, avec des paramètres de types entiers jusqu'à 128 bits, `bool`, `&str` ou `Option<&str>`, renvoyant un entier, `String`, `&'static str` ou une réponse de page, une structure avec `status`, `location` et `body`. `pub fn post` pour un formulaire, avec les mêmes règles |
| Résultats | un entier en texte brut, du texte en HTML, une réponse de page avec son propre statut et son `Location` |

Les résultats, le texte et les messages de panique sont comparés dans les tests avec les mêmes
fichiers compilés nativement. Chaque ligne de ce tableau est couverte par un tel test, dans les formes
qu'utilisent les programmes de test. Ce ne sont pas toutes les formes que le langage connaît : avant
la 0.1.3, les pointeurs de fonction étaient testés avec des fonctions et jamais avec des fermetures,
et une fermeture utilisée comme pointeur de fonction renvoyait des résultats faux, tout comme un objet
trait converti vers son second supertrait (voir le [journal des modifications](CHANGELOG.md)). Depuis
la 0.1.4, les appels sont comparés sous la forme d'un catalogue : 20 sortes d'appel avec 10 listes
d'arguments et 28 types.

Ce qu'un programme atteint et que Rusterpret ne sait pas exécuter est **signalé explicitement** au lieu
d'être exécuté de travers. La réponse est HTTP 501 et le nomme :

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::chown`, which is not supported yet
```

Pas encore pris en charge : les fichiers hors du
dossier servi, le propriétaire d'un fichier, l'environnement, les processus et les sockets, trois
choses sous macOS (les threads, tout ce qui attend un temps, c'est-à-dire `sleep`, `park_timeout`,
`recv_timeout` et `wait_timeout`, et `available_parallelism`), les fermetures `async`, les crates
avec un script de build ou une macro procédurale, les
workspaces sans paquet à leur racine, les crates de git ou d'un registre autre que crates.io, les fonctions
externes, l'assembleur en ligne, les opérations vectorielles au-delà de celles que la bibliothèque
utilise pour le texte, `f16`, `f128` et les intrinsèques fast-math. Refusé dès la préparation de la
page, dans la page, une bibliothèque locale ou une crate de crates.io de la même façon : une
fonction que le chargeur du système exécute avant ou après `main` parce qu'un static la place dans
`.preinit_array`, `.init_array` ou `.fini_array` (sur macOS `__mod_init_func` et `__mod_term_func`,
exécuté sur un Mac avec la 0.1.42 pour une page et une bibliothèque locale, pas pour une crate de
crates.io),
ou depuis la 0.1.30 dans `.ctors` ou `.dtors`, que seuls certains éditeurs de liens exécutent,
l'assembleur avec `global_asm!`, une fonction nue et un `asm!` où que ce soit dans le code, parce
que son texte n'est pas lu, et une fonction ou un static exportés sous un nom de symbole fixe avec
`#[no_mangle]` ou `#[export_name]`, qui en natif peuvent prendre la place d'une fonction de la
bibliothèque C, et une bibliothèque native nommée avec `#[link(name = …)]` qu'aucune crate de la
toolchain ne nomme, ou d'un autre genre ou avec un modificateur que ceux de la toolchain, dont le
chargeur exécuterait les initialiseurs, et un élément marqué à la main avec
`#[rustc_std_internal_symbol]` hors de `#[global_allocator]`. Sous macOS, `pthread` et `dl` sont
acceptées, comme sous Linux, et `util` est refusée avec 501, bien que cargo la lie nativement sur ce
système (exécuté sur un Mac avec la 0.1.42).

## Fonctionnement

1. Rusterpret lit le fichier de la page demandée et conserve un instantané de son contenu.
2. Le front-end du compilateur Rust s'exécute dans un processus d'analyse séparé que Rusterpret lance
   et conserve : analyse syntaxique, vérification des types, vérification des emprunts. Rusterpret lie
   le compilateur comme une bibliothèque (`rustc_driver`). Aucun code objet n'est généré.
3. En partant de `run`, et de `post` pour une page qui accepte un formulaire, le processus d'analyse
   demande au compilateur le MIR de chaque fonction que la page peut atteindre, avec ses arguments
   génériques renseignés. Cela inclut les fonctions de la bibliothèque standard, que Rusterpret a
   préparée avec son MIR à son premier démarrage.
4. Le MIR est traduit en instructions propres à Rusterpret. Elles travaillent sur des octets : les
   tailles, les décalages des champs et la disposition des énumérations sont ceux du compilateur. Le
   processus d'analyse conserve les fonctions traduites de la bibliothèque standard pour la prochaine
   préparation de la même page, et renvoie les instructions et les constantes au serveur. Les
   fonctions de bibliothèque conservées ne voyagent qu'une fois : après la première préparation d'une
   page, seules celles qui se sont ajoutées sont envoyées.
5. L'interpréteur de Rusterpret les exécute dans le serveur, dans un bloc de mémoire par requête avec
   des constantes, une pile et un tas.
6. Le résultat est envoyé comme réponse HTTP : un entier en texte brut, du texte en HTML, une réponse
   de page avec son statut, son `Location` et son corps en HTML.

Pour le code utilisateur, le serveur n'exécute jamais `cargo run`, ne lance jamais de programme natif
généré et n'utilise jamais Miri. La bibliothèque standard est interprétée comme le code utilisateur. Ce
que l'interpréteur fournit lui-même (l'allocation, y compris pour l'allocateur de la bibliothèque C,
le message d'une panique et le déroulement de la pile qui la suit, les intrinsèques, les fonctions
mathématiques, les octets aléatoires, la sortie standard, l'horloge, les fichiers sous le dossier
servi, et ce que le runtime de la
bibliothèque fait avant et après `main`) est listé dans le journal des modifications.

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
Si l'un d'eux change pendant que la page est en préparation, la requête qui a lancé la préparation
en reçoit le résultat, et les requêtes qui l'attendaient partagent une nouvelle préparation.

Six en-têtes de réponse rendent cela visible :

| En-tête | Signification |
| --- | --- |
| `X-Rusterpret-Version` | compteur des contenus de fichier préparés depuis le démarrage du serveur |
| `X-Rusterpret-Prepared` | `fresh` si cette requête a préparé le contenu, `shared` si elle a attendu la préparation d'une autre requête, `reused` sinon |
| `X-Rusterpret-Error` | le type d'échec : `diagnostic`, `unsupported`, `runtime` ou `compiler`. Absent en cas de succès |
| `X-Rusterpret-Error-Kind` | ce qui s'est passé, en cas d'échec : `panic`, `overflow`, `index` et les autres sortes du membre `error`, voir [Les opérations](#les-opérations). Depuis la 0.1.23 |
| `X-Rusterpret-Steps` | pas d'interprétation exécutés par cette requête |
| `X-Rusterpret-Hidden` | le fichier `.html` qu'un fichier `.rs` du même nom masque |

### Réponses

| Situation | Statut | Corps |
| --- | --- | --- |
| Nombre | 200 | le nombre en texte brut, par exemple `16` |
| Texte | 200 | le texte en HTML |
| Réponse de page | son statut | son corps en HTML, avec `Location` si elle en a un |
| Autre fichier d'un dossier | 200 | le fichier, avec le type de son extension |
| Dossier sans `/` final | 301 | `Location` avec le `/` |
| `x` répété ou qui n'est pas un `i32`, ou absent alors que `run` l'attend | 400 | ce qui ne va pas avec `x` |
| Aucune page ni aucun fichier pour l'adresse, une source `.rs`, un fichier ou un dossier dont le nom commence par un point | 404 | les fichiers recherchés |
| Autre méthode que `GET` et `POST` | 405 | `Allow: GET, POST` |
| Un formulaire pour une page sans `pub fn post`, ou pour un fichier | 405 | `Allow: GET` |
| Un formulaire venant d'un autre hôte ou d'une autre origine | 403 | court message |
| Un formulaire qui n'est pas `application/x-www-form-urlencoded` | 415 | court message |
| Un formulaire de plus de 64 KiB | 413 | court message |
| Un champ de formulaire manquant, répété ou qui n'est pas de son type | 400 | ce qui ne va pas avec le champ |
| En-tête de requête commencé mais incomplet après 5 secondes | 408 | court message |
| En-tête de requête de plus de 8 KiB | 431 | court message |
| Le fichier ne compile pas | 500 | le diagnostic du compilateur, inchangé jusqu'à 128 KiB tels que JSON les compte |
| Une panique que rien n'intercepte (dépassement de capacité, indice, `unwrap`, `panic!`), ou une limite atteinte | 500 | fonction, position et le message que le Rust natif afficherait |
| Le programme a atteint quelque chose que Rusterpret ne sait pas encore exécuter | 501 | ce qui a été atteint |
| Fichier illisible | 500 | la raison |
| Une crate de crates.io active `#![feature]`, ou un manifeste ou une configuration avec lesquels le projet est construit demande une fonctionnalité instable de cargo et cargo échoue (depuis la 0.1.44 ; un 500 auparavant) | 501 | la crate, ou le fichier qui la demande |
| Une page, un module ou une bibliothèque inclut un tube nommé, un socket ou un périphérique (depuis 0.1.28) | 501 | le fichier. Le compilateur y attendrait ou le lirait sans fin |
| Rust valide hors de la partie prise en charge | 501 | position et construction |
| Le processus d'analyse a échoué (panique du compilateur, arrêt brutal, processus tué) | 503 | ce qui s'est passé. La requête suivante lance un nouveau processus d'analyse |
| Un fichier de cargo que cargo lui-même ne peut pas lire : un dossier à la place d'une configuration ou de `Cargo.lock`, une erreur de syntaxe, un fichier sans droit de lecture | 500 | le chemin et la raison de cargo, comme `cargo run` échoue |
| Un fichier de cargo que Rusterpret ne prend pas à dessein : un tube nommé ou un autre fichier spécial, un fichier de plus de 16 MiB, `paths` dans une configuration, un fichier qu'une configuration intègre avec `include` et qui est un tube ou dépasse 16 MiB, plus de 64 tels fichiers, derrière l'interface un fichier intégré hors du dossier servi depuis une configuration qui s'y trouve et un fichier intégré qui s'y trouve et qui est atteint par un lien ou a un second nom, une valeur d'une configuration qui contient un saut de ligne, `resolver.lockfile-path` et `build.build-dir`, une source de répertoire contenant ce qui n'est pas un fichier | 501 | le fichier ou le réglage et la raison |
| Une configuration de cargo au-dessus du dossier de cache empêche de préparer la bibliothèque standard | 501 | le fichier ou la clé et l'issue, voir [Limites connues](#limites-connues-de-la-0149). La requête suivante la prépare de nouveau |
| Quelque chose dans le dossier d'un projet dans le dossier de cache est un lien ou d'un autre genre que ce que Rusterpret y pose, ou un lien ou un fichier se trouve là où doit être le dossier d'une exécution (depuis la 0.1.49) | 503 | le chemin, et que vous le supprimiez. Rien n'est écrit, voir [Limites connues](#limites-connues-de-la-0149) |
| Un appel de cargo a duré plus longtemps que `--cargo-limit` | 503 | la limite. La requête suivante prépare de nouveau |
| Un autre processus a tenu la préparation de la bibliothèque standard plus longtemps que `--cargo-limit` (depuis la 0.1.32) | 503 | la limite. La requête suivante réessaie et prend la bibliothèque que l'autre processus a préparée |
| La bibliothèque standard est encore en préparation après un démarrage sans elle, et la requête a attendu `--analysis-limit` (depuis la 0.1.32) | 503 | la limite. La préparation continue, et les requêtes la partagent |
| La préparation a duré plus longtemps que sa limite | 503 | la limite, combien de temps la requête a attendu un processus d'analyse libre et combien de temps l'analyse a duré, ou qu'aucun processus d'analyse ne s'est libéré, et comment modifier la limite. Un processus d'analyse arrêté est remplacé pour la requête suivante |

Une connexion qui n'envoie jamais rien est fermée sans réponse. Les navigateurs ouvrent de telles
connexions par anticipation.

Après une correction, la même adresse fonctionne de nouveau sans redémarrage. Un échec du processus
d'analyse ne met jamais fin au serveur : les pages préparées continuent de répondre, et le contenu en
échec est analysé de nouveau par la requête suivante.

Une préparation peut durer 30 secondes : l'attente d'un processus d'analyse libre, dont quatre au
plus tournent en même temps, et l'analyse ensemble. Si le processus d'analyse n'a pas répondu d'ici
là, Rusterpret l'arrête. La requête qui attendait et toutes celles qui attendaient avec elle
reçoivent le même 503, qui indique combien de temps la requête a attendu et combien de temps
l'analyse a duré. Les autres pages continuent de répondre, et la requête suivante lance une nouvelle
analyse. `--analysis-limit` fixe une autre limite. Les mesures qui justifient les 30 secondes se
trouvent dans [`BENCHMARKS.md`](BENCHMARKS.md).

Depuis 0.1.27, un processus d'analyse répond avant que le compilateur ait démonté sa session. La
requête suivante qui prend ce processus attend d'abord ce démontage, au plus une seconde ; un
processus qui n'a pas fini d'ici là est arrêté, la sortie du serveur nomme le démontage, et la
requête passe à un nouveau processus d'analyse. Avec un `--analysis-limit` de 1 seconde, cette
attente peut mener la requête au 503 de la limite.

Depuis 0.1.28, un crate que cargo compile de nouveau est traduit de nouveau : un processus d'analyse
note le hachage que le compilateur donne à chaque crate et abandonne ce qu'il gardait pour une page
quand un crate en a un autre. De 0.1.15 à 0.1.27, une telle page répondait avec l'ancien code du
crate jusqu'à ce que le serveur redémarre. Sans l'interface, un crate qui inclut un tube nommé
attend dans cargo, comme nativement, jusqu'à `--cargo-limit`, et reçoit son 503.

### Erreurs d'exécution et limites

L'arithmétique est vérifiée exactement comme dans un build debug de Rust, parce que les vérifications
sont le même code. Une panique que rien n'intercepte met fin à la requête, pas au serveur, après
l'exécution des destructeurs sur son chemin :

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Par l'interface la même erreur arrive sous forme de données, avec sa sorte, son lieu et la chaîne
des appels : le membre `error`, voir [Les opérations](#les-opérations).

Chaque requête peut exécuter au plus 100,000,000 pas, imbriquer au plus 1,000 appels, utiliser une
pile de 4 MiB et un tas de 64 MiB. Un programme qui s'emballe est arrêté avec un message clair et le
serveur reste disponible. Sur la machine de test Linux, la limite de pas est atteinte après environ
0.5 seconde.

Ce budget appartient à la page en cours d'exécution et se compte en pas. L'attente d'un verrou de
fichier ne compte aucun pas, parce que la page ne travaille pas pendant qu'elle attend, et elle a sa
propre limite en temps : 30 secondes, ou `--lock-limit`. L'attente d'un temps ne compte aucun pas
non plus et a une limite fixe, 10 secondes dans une requête, voir [Threads](#threads). La limite
d'une analyse appartient à la préparation de la page et se mesure en temps.

### Threads

Depuis la 0.1.47, une page peut démarrer des threads sous Linux. Ce sont des threads de
l'interpréteur, pas du système : tous les threads d'une requête tournent dans l'unique machine de
cette requête, un à la fois. Un thread tourne jusqu'à ce qu'il attende (un verrou, une `Condvar`,
un canal, un `join`, `park`), jusqu'à ce qu'il cède la main (`yield_now`, `spin_loop`) ou jusqu'à ce
qu'il se termine, puis le suivant qui peut tourner continue. Aucun thread n'est interrompu ailleurs.
Ainsi deux requêtes pour la même page avec la même entrée prennent le même chemin, avec le même
nombre de pas, et ce que calcule une page ne dépend d'aucune course.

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

Les pas de tous les threads comptent dans l'unique limite de la requête, et leur mémoire aussi : la
pile d'un thread démarré a 2 MiB, ou ce que demande `Builder::stack_size`, et est prise sur les
64 MiB du tas. Ainsi, avec la pile par défaut, une requête tient 31 threads à la fois, et seule une
page qui demande des piles plus petites atteint l'autre limite, 256 threads qui ne se sont pas
terminés. Là où la mémoire ou ce nombre est épuisé, `spawn` échoue comme sur un système à sa limite,
avec `Os { code: 11, kind: WouldBlock, .. }`. Un programme qui traite cette erreur continue avec
moins de threads, et un qui utilise `thread::spawn` panique : une page qui démarre 400 threads qui
attendent tous en compte 400 démarrés en natif et 31 ici. Les résultats sont comparés avec Rust
natif là où le programme les fixe : ce qu'un thread rend à `join`, ce que tient à la fin un verrou,
un canal ou un atomique.

Cinq choses diffèrent d'un programme natif, et chacune est une limite de cette version :

1. **Un thread qui attend sans le dire n'obtient jamais sa réponse.** Une boucle comme
   `while !flag.load(Ordering::SeqCst) {}` attend un autre thread sans appel du système, sans
   `yield_now` et sans `spin_loop`. En natif, l'autre thread met le drapeau entre-temps. Ici il ne
   tourne jamais, et la requête se termine à la limite de pas avec 500. Elle échoue ; elle ne
   calcule jamais une valeur fausse. Avec `std::hint::spin_loop()` ou `thread::yield_now()` dans la
   boucle, elle tourne comme en natif.
2. **Une limite de pile peut arriver plus tôt qu'en natif.** La pile d'un thread a la taille
   qu'elle a en natif, mais un cadre de l'interpréteur n'est pas le cadre de la fonction compilée.
   Une récursion profonde dans un thread peut se terminer par `stack limit of 2 MiB exceeded` là où
   le thread natif a encore de la place, jamais l'inverse.
3. **Quand le premier thread se termine, les autres sont abandonnés.** Après le retour de `run`,
   les threads démarrés ne continuent que tant que la fin de la requête attend l'un d'eux. Un thread
   que personne n'a joint s'arrête là où il était, et ce qu'il aurait fait plus tard n'a pas lieu,
   là où en natif il aurait pu continuer. Après `exit` dans n'importe quel thread et après une
   erreur dans le premier thread, les autres sont abandonnés aussitôt, et la réponse est cette
   sortie ou cette erreur. Le thread qui a appelé `exit` est fermé comme en natif : ses valeurs
   locales au thread sont abandonnées et ce qui se trouvait dans le tampon de la sortie standard est
   écrit. Là où la fin d'une requête a besoin d'un verrou que tient un thread abandonné, le
   programme natif reste bloqué, parce que ce thread ne le relâche jamais. Ici, une requête terminée
   par un retour finit en interblocage, et une qui s'est terminée par une panique ou par `exit`
   garde cette réponse.
4. **L'ordre de la sortie écrite par plusieurs threads à la fois n'est pas comparé.** Il suit
   l'ordre ci-dessus et est le même à chaque exécution, mais c'est l'un des ordres qu'un programme
   natif peut montrer, pas celui qu'il montre.
5. **Un thread démarré ne tourne pas avant que celui qui l'a démarré attende ou cède la main.** Une
   boucle qui démarre 40 threads et abandonne leurs handles tient 40 piles à la fois et échoue au
   32e avec `WouldBlock`, là où en natif chaque thread se termine avant que le suivant démarre :

   ```rust
   for round in 0..40 {
       drop(thread::spawn(move || round));
   }
   ```

   Avec un `join`, ou un `thread::yield_now()` après chaque démarrage, les 40 tournent.

Une page dont tous les threads attendent, sans qu'il en reste un qui pourrait en réveiller un autre,
resterait bloquée en natif. Ici elle se termine aussitôt avec 500, `X-Rusterpret-Error: runtime` et
`X-Rusterpret-Error-Kind: deadlock` : `every thread of the page waits and none can wake another`.
Ce n'est volontairement pas ce que fait le programme natif, qui attend indéfiniment ; `lock` reste
la sorte de l'attente d'un verrou de fichier qui a atteint sa limite en temps.

Depuis la 0.1.48, une page attend un temps sous Linux, avec ou sans threads : `thread::sleep`,
`park_timeout`, `recv_timeout`, `Condvar::wait_timeout` et `wait_timeout_while`. Le temps est
réellement attendu, sur l'horloge de la machine. Une attente réveillée à temps répond comme en
natif, et une qui ne l'est pas répond comme en natif quand son moment est venu. Des threads qui
dorment en même temps attendent ensemble : deux threads qui dorment chacun 6 secondes coûtent
6 secondes à la requête, pas 12, et la machine ne dort que tant qu'aucun thread ne peut tourner. Un
thread qui cède la main (`yield_now`, `spin_loop`) plus de 128 fois de suite alors qu'aucun autre ne
peut tourner et qu'au moins un dort fait aussi attendre la machine, jusqu'au plus proche moment et
1 ms au plus, si bien que `while !handle.is_finished() { thread::yield_now() }` à côté de threads
qui dorment répond comme en natif. Cette attente compte dans la limite ci-dessous, et après ses
128 premiers tours une telle boucle fait environ 1,000 tours par seconde ; sans thread qui dort,
rien n'a changé. Le battement suppose un thread qui cède la main seul : là où deux threads ou plus
cèdent la main à côté d'un thread qui dort, l'un d'eux peut toujours tourner, et ils tournent en
boucle sans pause jusqu'à ce qu'un moment soit venu ou que la limite de pas termine la requête,
comme tournent en boucle en natif deux threads de ce genre. Est comparé avec Rust natif qu'une page
dort au moins aussi longtemps qu'elle l'a demandé, dans quel ordre se réveillent les threads qui
dorment, et ce que rend une attente avec une limite de temps. De combien une attente dure plus
longtemps que demandé n'est pas comparé, pas plus que l'ordre là où un moment et un réveil arrivent
au même instant.

Deux choses ici ne sont volontairement pas ce que fait le programme natif :

- **Une requête attend un temps 10 secondes au plus,** comptées sur toute la requête sur l'horloge
  de la machine. La limite est fixe, comme la limite de pas, et aucune option ne la change. La
  machine ne dort jamais au-delà : une attente qui la dépasserait termine la requête aussitôt,
  avant cette attente, avec 500, `X-Rusterpret-Error: runtime` et
  `X-Rusterpret-Error-Kind: wait`. Ainsi `thread::sleep(Duration::from_millis(10_000))` revient
  après 10 secondes, et avec `10_001` la requête se termine en quelques millisecondes, là où le
  programme natif dort et continue. Cela vaut là où aucun thread ne peut tourner. Là où un thread
  cède la main à côté d'un thread qui dort au-delà de la limite, les battements se succèdent jusqu'à
  la limite et `wait` arrive après 10 secondes : le thread qui cède la main n'a pas à attendre le
  thread qui dort, et une page qui revient pendant qu'un thread qu'elle a laissé derrière elle dort
  encore répond aussitôt, comme en natif. Une attente sans temps, d'un verrou ou d'un canal, ne
  compte pas ; là où personne ne peut y mettre fin, c'est un `deadlock` comme avant.
- **`std::thread::available_parallelism()` répond 1,** quoi qu'ait la machine, parce que les
  threads d'une requête se relaient dans un seul interpréteur. Il est comparé avec un programme
  natif lié à un seul processeur (`taskset -c 0`).

Le serveur répond aux autres requêtes pendant qu'une page dort. Un client qui ferme la connexion ne
met pas fin à sa requête : la page continue de dormir jusqu'à sa fin ou jusqu'à la limite. Dans le
playground valent les mêmes 10 secondes. Les appels d'une session tournent l'un après l'autre, si
bien que trois appels qui dorment chacun s'attendent les uns les autres, pendant que les autres
sessions et le playground lui-même répondent ; `--call-limit` est surveillé de l'extérieur comme
avant et met fin à une session dont l'appel dure plus longtemps, ce qui, en dessous de 10 secondes,
arrive avant la limite de la page.

Une page qui fait à la main l'appel du système `clock_nanosleep` reçoit 501 pour chaque horloge
autre que `CLOCK_MONOTONIC` et pour d'autres flags, et `futex` avec `FUTEX_CLOCK_REALTIME`
reçoit 501. Sous macOS, `available_parallelism` et chaque attente d'un temps reçoivent 501 :
`thread::sleep`, `Condvar::wait_timeout`, et `park_timeout` et `recv_timeout` là où ils devraient
attendre. Une attente sans temps, et une qui n'a pas besoin d'attendre parce que le thread a été
réveillé ou qu'un message est là, répondent comme en natif. Jusqu'à la 0.1.47, `park_timeout` y
revenait aussitôt et `recv_timeout` occupait un processeur jusqu'à son temps ou la limite de pas.
Le refus de ces deux-là a été exécuté sur un Mac avec 20 ms, 3 s et 15 s.
Une page qui fait à la main l'appel du système `futex` reçoit 501 pour chaque opération sans
`FUTEX_PRIVATE_FLAG`, parce qu'ici aucun futex n'est partagé entre processus. Sous macOS, le
démarrage d'un thread reçoit 501 `the start of a thread` pour réponse, comme avant la 0.1.47.

Depuis la 0.1.48, les threads et les attentes d'un temps tournent aussi dans un crate de crates.io
et sous `--analysis-memory`. Pas encore vérifiés : Linux sur aarch64, macOS, et
`thread::sleep_until`, qui est instable.

## MCP et API

Tout ce que vous faites à la main avec Rusterpret, un programme peut le faire aussi : lister les
pages, lire et écrire les sources, exécuter une page avec des valeurs, lire les avertissements et les
diagnostics du compilateur sous forme de données et lire ce que le serveur a écrit dans son journal. Il y a deux voies d'accès, et toutes
deux offrent les mêmes onze opérations :

- un serveur MCP pour les assistants qui parlent le Model Context Protocol,
- une API HTTP en JSON pour les scripts et les éditeurs.

### Les opérations

| Opération | Ce qu'elle fait | Modifie des fichiers |
| --- | --- | --- |
| `about` | version, toolchain, ce qui est servi, où un navigateur atteint le site, les limites d'une requête, combien de pages sont gardées préparées | non |
| `pages` | chaque fichier du dossier avec l'adresse qui répond pour lui, s'il y en a une | non |
| `describe` | prépare une page comme le ferait une requête : les paramètres de `run` avec leurs types Rust, ce qu'elle renvoie, les paramètres de `post` pour une page qui accepte un formulaire, les fichiers à partir desquels elle a été construite, et les avertissements du compilateur ou son diagnostic | non |
| `run` | exécute une page avec des valeurs nommées, exactement comme le fait une requête `GET` avec ces paramètres, ou, avec `form`, envoie ces champs comme formulaire avec `POST`, auquel répond la `pub fn post` de la page | par la page qu'elle exécute |
| `get` | donne la réponse de n'importe quelle adresse telle qu'un navigateur la reçoit, page ou fichier | par la page qu'elle exécute |
| `evaluate` | analyse et exécute un texte source avec `pub fn run` sans écrire de fichier, ou, avec `form`, sa `pub fn post` | par la page qu'elle exécute |
| `read` | le contenu d'un fichier, sources Rust comprises | non |
| `write` | crée ou remplace un fichier, à partir de texte ou de base64, ainsi que les dossiers qui y mènent | oui |
| `move` | déplace ou renomme un fichier ou un dossier. Rien n'est remplacé : le nouveau chemin doit être libre | oui |
| `remove` | supprime un seul fichier ou un seul dossier vide | oui |
| `log` | des lignes du journal du serveur : préparations, requêtes et ce que les pages ont affiché, et avec une requête qui a échoué son `error` | non |

`run`, `get` et `evaluate` renvoient ce qu'un navigateur reçoit : `status`, `content_type`, `headers`
et `body`, et dans `printed` ce que la page a écrit sur la sortie standard et sur la sortie d'erreur
standard. Une page qui ne compile pas n'est pas une opération échouée. C'est une réponse avec le
statut 500 et le diagnostic dans `body`, comme dans le navigateur.

Une réponse qui vient d'une page porte aussi `diagnostics` : ce que le compilateur a signalé sur la
source qui a été exécutée, les avertissements d'une page qu'il a acceptée, et les erreurs et
avertissements d'une page qu'il n'a pas acceptée. Chaque entrée a `level`, `code` (le lint, comme
`unused_variables`, ou le code de l'erreur, comme `E0308`), `message`, `file`, `line`, `column`,
`end_line`, `end_column` et les `notes` du compilateur sous forme de texte. `version` nomme l'état
préparé auquel elles appartiennent, le compteur que portent `X-Rusterpret-Version` et `describe`,
afin qu'un avertissement sur une source qui a été remplacée ne soit jamais pris pour actuel. Une
requête qui trouve la page préparée reçoit les mêmes entrées sans seconde analyse. `describe` porte
la même chose, et `evaluate` porte les entrées sans version. Il vient au plus 1,000 entrées, avec au
plus 128 KiB en tout tels qu'ils sont écrits en JSON, échappements compris, et un message ou une
note de plus de 4,096 octets de JSON est coupé et se termine par le nombre d'octets laissés de côté ; `truncated` dit quand des entrées ont été laissées
de côté, et `omitted` combien. Les entrées viennent dans l'ordre où le compilateur les a signalées ;
entre des fonctions différentes, cet ordre peut changer d'une préparation à l'autre, comme avec
`rustc` lui-même, donc ne vous y fiez pas. Un fichier dans le dossier servi est nommé par son chemin
là-dedans, un fichier extérieur par un marqueur, `<toolchain>` pour la bibliothèque standard, et
aucun champ ne contient une ligne de source. Pour une erreur dans une macro d'une autre crate, les
entrées nomment l'endroit dans la macro, comme le fait `rustc --error-format=json`, et le texte nomme
l'endroit où la macro est appelée. Le texte de `body` et du navigateur est le texte du compilateur,
inchangé, jusqu'à 128 KiB tels que JSON les compte : un texte plus long est coupé, et sa dernière
ligne dit combien d'octets ont été laissés de côté. Ainsi une réponse avec les deux reste sous
1 MiB, aussi par MCP, qui écrit le résultat deux fois. La limite de 1,048,576 octets d'un corps
compte les octets tels qu'ils sont, comme depuis la 0.1.2.

Depuis la 0.1.23 une réponse qui n'est pas la réponse de la page elle-même porte aussi `error` : la
raison, sous forme de données. `class` est la valeur de `X-Rusterpret-Error`. `kind` dit ce qui
s'est passé : `panic`, `overflow`, `division`, `index`, `unwrap_none`, `expect_none` et `unwrap_err`
pour une panique ; `stack`, `steps`,
`memory` et `lock` pour une limite d'une requête ; depuis la 0.1.47 `deadlock` pour une page dont
tous les threads attendent ; depuis la 0.1.48 `wait` pour une requête qui aurait attendu un temps
plus long que 10 secondes ; `abort`, `exit` et `access` pour une fin ; `unsupported`, `outside`
et `hidden` pour ce qu'une page ne peut
pas faire ici ; `response` pour un statut ou une destination qu'une réponse ne peut pas porter ; et
`diagnostic`, `unsupported` et `compiler` pour une page qui n'a pas été exécutée. La sorte d'une
panique est lue dans la fonction de la bibliothèque standard qui l'a levée, pas dans le texte de son
message ; un chemin que cette version ne connaît pas est `panic`, et un client qui rencontre une
sorte qu'il ne connaît pas peut la traiter comme `panic`. `message` est le message sans son lieu,
`location` a `file`, `line` et `column`, pour une panique le lieu que nomme Rust natif, et
`function` est la fonction que le corps accuse. `trace` est la chaîne des appels, le plus interne
d'abord : une fonction de la page ou d'une bibliothèque locale avec le lieu où elle se trouvait, une
fonction de la bibliothèque standard ou d'une dépendance avec son nom seulement. `version` est
l'état préparé, comme dans `diagnostics`. Pour la page de [Une valeur tirée de
l'adresse](#une-valeur-tirée-de-ladresse) et `x=2000000000` :

```json
{"version":1,"class":"runtime","kind":"overflow","status":500,"message":"attempt to multiply with overflow","function":"double","location":{"file":"hello.rs","line":2,"column":5},"trace":[{"function":"double","file":"hello.rs","line":2,"column":5},{"function":"run","file":"hello.rs","line":6,"column":27}],"truncated":false,"omitted":0}
```

`describe` porte le même membre pour une page refusée, `evaluate` le porte sans version, et `log` le
porte à la ligne de la requête, de sorte qu'un programme qui lit le journal obtient l'erreur d'une
requête faite par un navigateur. Un message a au plus 4,096 octets de JSON et est coupé comme dans
`diagnostics`, le nom d'une fonction au plus 256 octets, et `trace` au plus 32 appels : d'une chaîne
plus longue les 24 plus internes et les 8 plus externes, avec `truncated` et avec `omitted` pour les
appels laissés de côté entre eux. Un fichier hors du dossier servi est nommé par un substitut, comme
dans `diagnostics`. Pour une page refusée, `message` est le texte du corps et rien de plus. Le corps
et les autres en-têtes sont ce qu'ils étaient dans la 0.1.22. Une erreur de l'interpréteur lui-même
ne porte pas `error` ; son statut, son en-tête et son corps le disent. La sorte suit le chemin que
la bibliothèque standard a pris, non l'intention du code source : `map[key]` avec une clé absente
est `expect_none`, parce que la bibliothèque y appelle `expect`. Tant que l'interface est activée,
le corps d'une erreur à l'exécution, `printed` et le journal nomment un fichier hors du dossier
servi par les mêmes substituts, depuis la 0.1.23 ; avant, ils nommaient le chemin entier d'un crate
dans le cargo home. Depuis la 0.1.24 le programme lui-même porte le substitut : le lieu d'une
panique qu'une page a attrapée, `file!()` d'un crate et le dossier de son manifeste sont
`<cargo-home>/…`, `<toolchain>/…` ou `<outside>/…` déjà comme valeurs, sous quelque forme qu'une
page les donne, et le texte d'un diagnostic du compilateur les nomme ainsi lui aussi ; voir
[Ce qu'une page peut lire tant que l'interface est active](#ce-quune-page-peut-lire-tant-que-linterface-est-active).
Une opération qui est refusée elle-même, comme `read` d'un chemin hors du dossier, répond comme
avant avec un statut HTTP propre et un objet `error` fait de `kind` et `message` : c'est la réponse
de l'opération et non un membre d'un résultat.

Les instructions du serveur MCP, le prompt `new-page` et les descriptions de `describe` et `run`
disent quels types peuvent avoir les paramètres de `pub fn run` et `pub fn post`, dans les termes de
la réponse 501 qui refuse un autre type, si bien qu'un assistant connaît la règle avant sa première
page.

Une page est du Rust ordinaire et peut écrire, déplacer et supprimer des fichiers dans le dossier
servi, si bien que `run`, `get` et `evaluate`, qui exécutent des pages, peuvent aussi modifier des
fichiers. MCP les marque, comme `write`, `move` et `remove`, comme des outils qui peuvent modifier
quelque chose (`readOnlyHint` false, `destructiveHint` true), et `GET /.rusterpret/api` les liste avec
`runs_pages`. Une page n'atteint aucun autre ordinateur : un socket et la résolution d'un nom
terminent la requête par 501, car l'interpréteur n'exécute pas ces appels. C'est pourquoi chaque
outil indique `openWorldHint` false.

Un fichier est désigné par son chemin à l'intérieur du dossier servi, par exemple `blog/post.rs`.
Sont refusés un chemin qui sort du dossier, un nom qui commence par un point, et un lien qui mène
au-dehors ou vers un tel nom. Quand Rusterpret sert un fichier au lieu d'un dossier, seul ce fichier
peut être lu et écrit. `pages` et `describe` nomment les fichiers sous la forme que `read` accepte.
`pages` n'entre pas dans un dossier qui est un lien. D'un lien, `remove` supprime le lien lui-même et
jamais ce vers quoi il mène, et `move` ne déplace aucun lien. Chaque opération parcourt son chemin
depuis un descripteur ouvert du dossier servi et utilise le dernier nom relativement au dossier
ouvert qui le contient, comme le font les appels d'une page : un dossier remplacé par un lien entre
la vérification d'un chemin et son utilisation ne peut donc pas mener une opération au-dehors.

Une réponse transporte au plus 1,048,576 octets d'un corps, d'un fichier et de ce qu'une page a
affiché. Un corps plus long est coupé et `truncated` le dit, un fichier plus long est refusé par
`read`, et `printed_bytes` dit combien une page a affiché en tout. `write` accepte autant que `read`
renvoie. Le texte arrive sous forme de texte. Un contenu qui n'est pas de l'UTF-8, ou qui contient
des caractères de contrôle autres que la tabulation, le saut de ligne et le retour chariot, arrive en
base64, et `encoding` dit de laquelle des deux formes il s'agit. `write` accepte les deux de la même
façon, une image peut donc être lue à un endroit et écrite à un autre.

`pages` liste au plus 5,000 fichiers et dit dans `truncated` quand il y en a davantage. `log` renvoie
les 200 lignes les plus récentes des 2,000 dernières que le serveur conserve, ou, avec `after`, les
lignes qui suivent un numéro de ligne. Les lignes conservées contiennent au plus 512 KiB de texte,
il y en a donc moins quand les lignes sont longues. Une ligne de plus de 1,024 octets y est coupée
et se termine par sa longueur totale.

### MCP pour un assistant

```console
$ rusterpret mcp ./site
```

Cette commande parle MCP sur l'entrée standard et la sortie standard. C'est ainsi qu'un client MCP
lance un serveur local, la ligne ci-dessus est donc la commande à donner à votre client. La plupart
des clients l'acceptent sous cette forme :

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

Pour Claude Code, la même chose tient en une commande. Elle suit l'aide de ce client et n'a pas été
exécutée pour cette version :

```console
$ claude mcp add rusterpret -- rusterpret mcp /path/to/site
```

Le dépôt est aussi une marketplace pour Claude Code. Son plugin lance `rusterpret mcp` sur le
dossier dans lequel Claude Code travaille, avec un port que le système choisit :

```console
$ claude plugin marketplace add LEVOGNE/rusterpret
$ claude plugin install rusterpret@rusterpret
```

Le plugin ne contient aucun programme, donc `rusterpret` doit se trouver dans le `PATH`. Le
2026-12-04, Claude Code 2.1.336 l'a installé sur le MacBook avec ces deux commandes, avec une copie
de travail de cette version à la place de `LEVOGNE/rusterpret`. Installé avec `--scope local` pour
un dossier, il a listé ses 11 outils dans `/mcp` et a créé une page par son intermédiaire. Depuis
GitHub, il n'a pas encore été installé. La page a d'abord répondu 501, parce que son paramètre
était un `Option<String>`, et l'assistant l'a corrigé en `Option<&str>` à partir du message.

Dans ce mode, rien n'écoute sur un port et il n'y a pas de jeton : seul le programme qui a lancé
Rusterpret peut lui parler. Le journal va sur la sortie d'erreur standard.

Avec un port, l'assistant et vous regardez le même site. L'assistant travaille par MCP, et vous
ouvrez les pages dans le navigateur. `about` indique l'adresse à l'assistant :

```console
$ rusterpret mcp ./site --port 8787
```

Ce qu'offre le serveur MCP :

| Partie de MCP | Ce qu'offre Rusterpret |
| --- | --- |
| Outils | les onze opérations. Chacune a un schéma d'entrée et un schéma de sortie. Un résultat arrive sous forme de `structuredContent` et sous forme du même JSON dans un bloc de texte |
| Ressources | chaque fichier du dossier servi sous son adresse `file://`, et un modèle pour un fichier désigné par son chemin |
| Prompts | `new-page`, `fix-page` et `explain-page` : trois consignes qui guident un assistant à travers les outils |
| Révisions du protocole | `2026-07-28` sans poignée de main, et `2025-11-25`, `2025-06-18`, `2025-03-26` et `2024-11-05` avec `initialize`. Jusqu'à 16 messages dans un seul tableau JSON, ce que permet la révision `2025-03-26`, reçoivent leurs réponses dans un seul tableau |
| Transports | l'entrée et la sortie standard, et, avec `--api` et le jeton, HTTP sous `/.rusterpret/mcp` : une réponse JSON pour chaque requête, et le statut 202 sans corps pour un message qui n'en demande pas |

Une opération refusée, par exemple pour un chemin hors du dossier, est un résultat d'outil avec
`isError` et la raison. Un outil inconnu et une requête mal formée sont des erreurs de protocole.

Rusterpret n'envoie pas de notifications. Un client apprend qu'un fichier a changé quand il redemande.
L'échantillonnage, l'élicitation, la complétion et les tâches sont absents.

Le MCP Registry officiel relie une entrée à une crate par une ligne dans le README de cette crate.
Voici la ligne de Rusterpret :

`mcp-name: io.github.LEVOGNE/rusterpret`

Rusterpret figure aussi dans le [répertoire MCP de Glama](https://glama.ai/mcp/servers/LEVOGNE/rusterpret). On peut y parcourir ses outils, consulter sa note de qualité et l’essayer avec le [MCP Inspector](https://glama.ai/mcp/inspector) avant de l’installer.

### L'API HTTP

L'API est désactivée tant que vous ne l'activez pas :

```console
$ RUSTERPRET_TOKEN=my-secret rusterpret serve ./site --api
rusterpret 0.1.49 serving /home/you/site
http://127.0.0.1:8787/
api http://127.0.0.1:8787/.rusterpret/api and mcp http://127.0.0.1:8787/.rusterpret/mcp, token from RUSTERPRET_TOKEN
```

Sans `RUSTERPRET_TOKEN`, Rusterpret crée un nouveau jeton à chaque démarrage, 16 octets tirés de la
source d'aléa du système, et l'affiche dans cette ligne.

Une opération qui n'écrit, ne déplace ni ne supprime elle-même aucun fichier accepte `GET` avec une
chaîne de requête ou `POST` avec un objet JSON, `run`, `get` et `evaluate` compris. Une opération qui
modifie elle-même des fichiers n'accepte que `POST` :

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

`GET /.rusterpret/api` liste les opérations avec leurs schémas.

| Situation | Statut | Corps |
| --- | --- | --- |
| L'opération a été effectuée | 200 | son résultat en JSON |
| Un argument manque ou est incorrect, ou l'opération demande `POST` | 400 | `{"error":{"kind":"invalid","message":…}}` |
| Aucun jeton, ou un mauvais jeton | 401 | type `unauthorized` |
| Un chemin auquel le serveur n'a pas le droit de toucher, ou une requête venant d'une autre origine | 403 | type `denied` |
| Aucun fichier ni aucune opération de ce nom | 404 | type `missing` |
| Autre méthode que `GET` et `POST` | 405 | type `invalid` |
| Un corps de plus de 4 MiB, dans une requête qui porte le jeton | 413 | court message |
| Un corps de `POST` qui n'est pas déclaré comme `application/json` | 415 | type `invalid` |
| Le système de fichiers a refusé | 500 | type `failed` |

### Qui peut l'atteindre

Le serveur n'écoute que sur `127.0.0.1`, avec ou sans `--api`. L'interface ne répond à une requête
que si elle porte le jeton, s'adresse à `127.0.0.1` ou à `localhost` avec le port du serveur, et ne
nomme aucune autre origine. Une page web ouverte dans votre navigateur ne peut donc pas l'appeler,
bien qu'elle s'exécute sur le même ordinateur.

Tant que l'interface est active, avec `--api` ou avec `rusterpret mcp --port`, le serveur ne répond
aussi à une page et à un fichier que si la requête s'adresse à `127.0.0.1` ou à `localhost` avec le
port du serveur. Une requête qui nomme un autre hôte dans son en-tête `Host` reçoit 403 et le nom
qu'elle a demandé. Cela vise une page web dont le propre nom a été amené à mener à `127.0.0.1` : ses
requêtes portent toujours ce nom. Aucun navigateur n'a été essayé contre cela. `--host <name>` ajoute
un nom, écrit exactement comme la requête écrit l'en-tête `Host`, par exemple
`--host dev.example:8787`. L'interface elle-même ne répond toujours qu'à `127.0.0.1` et à
`localhost`. Sans l'interface, `rusterpret serve` répond comme avant à tous les noms, pour qu'un
tunnel ou un proxy devant votre propre site continue de fonctionner.

Quiconque a le jeton peut écrire et supprimer des fichiers à l'intérieur du dossier servi, et rien en
dehors. Rusterpret écrit dans son journal le jeton qu'il a créé lui-même : gardez donc ce journal
pour vous, ou définissez `RUSTERPRET_TOKEN`.

### Ce qu'une page peut lire tant que l'interface est active

Une page est du code source Rust, et du code source Rust peut faire entrer d'autres fichiers et
l'environnement pendant sa compilation : `include_str!("../notes.txt")`,
`#[path = "/somewhere/else.rs"]`, `option_env!("HOME")`. Pour les pages que vous écrivez vous-même,
c'est du Rust ordinaire. Un programme qui écrit des pages pour vous pourrait s'en servir pour lire ce
que vous ne lui avez jamais montré. Donc, tant que l'interface est active, avec `--api` ou avec
`rusterpret mcp` :

- une page n'est compilée qu'à partir de fichiers que l'interface elle-même peut lire : les fichiers
  à l'intérieur du dossier servi dont le nom ne commence pas par un point, et, quand un seul fichier
  est servi, ce fichier seul. Servez donc le dossier quand une page a des modules. Pour tout autre
  fichier, le compilateur signale qu'il n'a pas pu le lire, même quand un lien à l'intérieur du
  dossier y mène, et le diagnostic se termine par les fichiers qui n'ont pas été lus, tels que la
  page les a écrits. Les sources de la bibliothèque standard restent lisibles, parce que les
  diagnostics les citent,
- depuis la 0.1.25 le compilateur ne lit lui-même aucun fichier qui lui a été refusé. Pour
  `include!` et `#[path]` il reçoit à la place un texte source avec `compile_error!`, le même que le
  fichier existe, manque, soit un dossier ou ne soit pas du texte ; le diagnostic nomme ce fichier à
  la ligne 1. Jusqu'à la 0.1.24 l'analyseur syntaxique du compilateur relisait de lui-même un fichier
  refusé et en citait une ligne quand il n'était pas en UTF-8, et il résolvait un chemin relatif
  depuis le dossier où le serveur avait été démarré, dont il nommait des fichiers dans une
  indication. L'analyse travaille maintenant dans un dossier vide du cache, si bien que l'indication
  « use `mod x` » pour un module utilisé et non déclaré n'apparaît plus tant que l'interface est
  active, et le lieu d'un diagnostic est formé à partir de son nom, jamais en suivant un lien,
- l'analyse d'un fichier seul s'exécute avec un environnement vide, `option_env!` ne trouve donc
  rien et `env!` ne compile pas. Dans un projet elle s'exécute avec les variables que cargo donne au
  paquet, comme `CARGO_PKG_NAME`, et rien d'autre de l'environnement : une configuration de cargo
  qui définit `[env]` fait refuser le projet par un 501,
- tant que l'interface est active, un projet est compilé et exécuté dans un environnement vide, et
  la mesure est `cargo run` dans un environnement vide, non dans celui du serveur. Une variable que
  cargo fixe lui-même pour l'unité est transmise comme nativement ou, sinon, refusée avec 501 et son
  nom. Un réglage de cargo dans l'environnement du serveur refuse le projet avec 501 sans nom, quoi
  que demande la page. Toute autre variable du serveur, comme `HOME`, est absente, et la réponse est
  la même que le serveur l'ait ou non, si bien qu'aucune page ne peut apprendre quels noms vous avez
  fixés,
- une page en cours d'exécution n'atteint avec `std::fs` que ces mêmes fichiers : le fichier servi
  seul quand un seul fichier est servi, et sinon aucun chemin dont une partie commence par un point.
  Un autre chemin met fin à la requête avec un 501, comme le fait un chemin hors du dossier, et il
  en va de même pour un listage qui atteint un tel nom, et pour un lien vers un tel nom. Une page
  déplace des liens comme en natif, parce que chaque chemin que le serveur, l'interface et le
  compilateur vérifient est utilisé là où il a été vérifié, et elle en crée comme en natif, sauf
  qu'une cible avec `..` met fin à la requête avec un 501.
- Dans un projet avec un `Cargo.toml`, cargo lit les manifestes que nomme le projet, et une
  dépendance de chemin ou `package.workspace` peut nommer un dossier hors du dossier servi. Aucune
  réponse et aucune ligne du journal ne montre une ligne d'un tel fichier ni le nom de son paquet.
  Le type d'échec dit encore à un programme si un chemin qu'il a choisi contient un `Cargo.toml` que
  cargo peut lire, un qu'il ne peut pas lire, ou aucun ; cela reste ainsi, voir [Une bibliothèque de
  crates.io](#une-bibliothèque-de-cratesio).
- dans un workspace, `members = ["crates/*"]` répond 501 tant que l'interface est active, de même
  que tout motif avec une partie qui commence par `*`, `?` ou un ensemble qui contient le point. Un
  tel motif rencontre des noms qui commencent par un point, comme dans cargo, et sa réponse dirait à
  un programme si un fichier comme `.env` est là. Écrivez `members = ["crates/[a-z]*"]`, qui tourne
  avec et sans l'interface, ou nommez les membres un par un ; voir [Vos propres
  bibliothèques](#vos-propres-bibliothèques).
- depuis la 0.1.24 un programme n'apprend par ses propres valeurs aucun lieu hors du dossier servi.
  Le lieu d'une panique à l'intérieur de la bibliothèque standard est
  `<toolchain>/lib/rustlib/src/rust/library/…`, et un crate est compilé de sorte que `file!()`,
  chaque lieu d'une panique en lui et `env!("CARGO_MANIFEST_DIR")` commencent par `<cargo-home>/`
  pour un crate sous le cargo home et soient `<outside>/` et le nom de son dossier pour un crate
  d'une source ailleurs. La réponse est les mêmes octets où que se trouve le cargo home. Le texte
  d'un diagnostic nomme ces lieux par les mêmes substituts, avec les lignes de code source qu'il
  citait avant ; de la 0.1.16 à la 0.1.23 ce texte contenait le chemin de la toolchain et du cargo
  home, tandis que les données à côté portaient les substituts,
- depuis la 0.1.24 `option_env!` et `env!` dans le code d'un crate ne trouvent aucune des variables
  du serveur : de l'environnement, le compilateur d'un crate reçoit `CARGO_PKG_…`,
  `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` et les deux chemins de son manifeste comme
  substituts. Jusqu'à la 0.1.23 un crate lisait `PATH`, `HOME`, `TMPDIR` et les chemins que cargo
  et Rusterpret fixent, avec `option_env!`. Un crate qui inclut un fichier par
  `concat!(env!("CARGO_MANIFEST_DIR"), "/…")` ne compilait pas derrière l'interface dans la 0.1.24
  et la 0.1.25 ; depuis la 0.1.26 il compile, parce que le compilateur trouve le fichier derrière
  le substitut,
- depuis la 0.1.26 un crate est compilé à l'intérieur de Rusterpret tant que l'interface est active,
  à partir des seuls fichiers de son propre dossier : le dossier de son manifeste, par un parcours
  qui ne suit aucun lien hors de lui, et les sources de la bibliothèque standard. Un crate qui
  inclut un autre fichier, par un chemin absolu ou avec `..`, ne compile pas, la page répond 500,
  et aucun octet de ce fichier n'atteint une réponse ou le journal. Jusqu'à la 0.1.25 le vrai
  compilateur compilait un crate avec vos droits, et un crate écrit pour cela pouvait inclure tout
  fichier que vous pouvez lire, aussi l'environnement du serveur par `/proc`. Un crate qui inclut
  de bonne foi un fichier hors de son dossier cesse de compiler derrière l'interface ; sans
  l'interface il compile comme avec cargo,
- depuis la 0.1.26 une page et une bibliothèque locale n'incluent aucun fichier par un chemin
  absolu tant que l'interface est active. Nommez un fichier du dossier servi par un chemin relatif
  et un fichier d'un crate par son substitut, `<cargo-home>/…` ou `<outside>/…` ; le refus le dit.
  Seuls `include_str!` et `include_bytes!` d'un fichier du dossier servi acceptent encore son
  chemin absolu. Jusqu'à la 0.1.25 un module nommé par un chemin absolu laissait le compilateur
  chercher à côté de lui, par un lien que vous aviez posé, des fichiers hors du dossier servi, et
  un vrai chemin vers un crate distinguait une supposition juste d'une fausse,
- depuis la 0.1.26 ce qu'une page imprime et le texte d'une erreur d'exécution reviennent tels que
  le programme les a écrits. De la 0.1.23 à la 0.1.25 un chemin du cargo home, de la toolchain ou
  du dossier du cache dans ce texte était remplacé par son substitut, ce qui confirmait une
  supposition,
- **le chemin du dossier servi n'est pas caché.** Un programme derrière l'interface sait où se
  trouve le dossier : `env!("CARGO_MANIFEST_DIR")` de la page, `std::env::current_dir()`,
  `std::fs::canonicalize` et `std::path::absolute` donnent son chemin absolu, et de même un
  message sur le projet,
- depuis la 0.1.31 **aucun texte n'est remplacé derrière l'interface.** Un chemin du cargo home, du
  dossier du cache ou de la toolchain qu'un programme a écrit lui-même, dans un `compile_error!`,
  sur une ligne que le compilateur cite, dans un drapeau pour le compilateur ou comme nom d'un
  fichier, revient tel qu'il a été écrit, juste ou faux, et un fichier hors du dossier servi qu'une
  page a nommé elle-même est `<outside>` dans les données. Les substituts `<cargo-home>/…`,
  `<cache>/…`, `<copy>/…` et `<toolchain>/…` ne se trouvent que là où le compilateur ou Rusterpret
  nomme un chemin qui lui est propre : un crate est compilé de sorte que le compilateur affiche
  lui-même `<cargo-home>/…`, et un message de Rusterpret nomme un chemin là où il l'écrit. Jusqu'à
  la 0.1.30 le texte d'un diagnostic était remplacé pour le cargo home et le dossier du cache, ce
  qui confirmait une supposition juste ; jusqu'à la 0.1.28 aussi pour la toolchain. Depuis la
  0.1.29 la bibliothèque standard derrière l'interface est préparée de sorte que ses fichiers
  s'appellent `<toolchain>/…`, et le compilateur l'affiche lui-même.
  Une page atteint les sources de la bibliothèque standard par ce substitut, comme le fait le
  compilateur, et `include!`, `#[path]`, `include_str!` et `include_bytes!` avec le vrai chemin de
  la toolchain sont refusés comme tout chemin absolu, donc une supposition juste reçoit la même
  réponse qu'une fausse. Jusqu'à la 0.1.28, `include!` ou `#[path]` avec un chemin deviné vers ces
  sources ne compilait que si la supposition était juste,
- **le numéro du processus du serveur est connu d'un programme,** comme nativement :
  `std::process::id()` le donne, et le texte d'une panique que personne n'a attrapée nomme le
  thread.

Sans l'interface, rien ne change : `rusterpret serve` compile ce que vous avez écrit, avec les
fichiers et l'environnement que vous lui avez donnés, et une page en cours d'exécution atteint tout
fichier sous le dossier, même un fichier dont le nom commence par un point. Une page en cours
d'exécution n'atteint l'environnement dans aucun mode, parce que l'interpréteur n'exécute pas encore
cet appel.

## Un playground dans le navigateur

`rusterpret playground` sert un éditeur et un aperçu : `index.rs` à gauche, ce que la page répond à
droite. **Save** écrit le fichier et recharge l'aperçu, et une page qui ne compile pas affiche le
diagnostic du compilateur à la place de l'aperçu. Le navigateur ne fait qu'afficher cela. Le
front-end du compilateur et l'interpréteur travaillent sur la machine qui exécute la commande,
comme pour `serve`.

```console
$ rusterpret playground
rusterpret 0.1.49 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

Chaque onglet qui ouvre l'adresse reçoit sa propre session : un dossier avec un `index.rs` neuf, et
un Rusterpret qui sert ce dossier et rien d'autre. La page avec laquelle une session commence est
une liste de trois dossiers à traiter, chacun avec un bouton :

- Appuyez sur « Erledigt » à côté d'un dossier. La page l'enregistre dans un fichier de sa session.
- Changez `const KNOPF: &str = "Erledigt";` en un autre libellé et enregistrez. Les boutons portent
  le nouveau libellé, et le dossier que vous avez clos reste clos. La session a continué, seule sa
  page est nouvelle.
- Ouvrez l'adresse dans un deuxième onglet. Il commence avec la page intacte et ne voit rien du
  premier.
- **Reset** termine la session et en démarre une nouvelle.

Une session se termine d'elle-même après 600 secondes sans usage, au plus tard après 3,600
secondes, et quand un appel à elle prend plus de 120 secondes, et son dossier est supprimé avec
elle. Le playground tient 8 sessions à la fois et demande à un neuvième visiteur de revenir plus
tard. Une session occupe environ 128 MiB de mémoire dans ses deux processus après son premier
aperçu, donc 8 sessions occupent environ 1 GiB ; les chiffres se trouvent dans
[`BENCHMARKS.md`](BENCHMARKS.md).

Les aperçus viennent d'un deuxième port : pour le navigateur, la page que vous modifiez a donc une
autre origine que l'éditeur qui l'entoure, et chaque réponse d'un aperçu porte une
`Content-Security-Policy` avec `sandbox`. Une page y vit sous `/.rusterpret/preview/<key>/` et non
à `/`, elle fait donc des liens relatifs vers ses propres adresses, comme l'exemple avec
`<form method="post">`. Un `Location` par lequel une page répond est transmis avec ce préfixe.

Un programme atteint une session comme il atteint un serveur lancé avec `--api` : les mêmes onze
opérations sous `/.rusterpret/api/`, et MCP à `/.rusterpret/mcp`, avec la session comme jeton :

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

La session et la clé d'un aperçu font chacune 32 chiffres hexadécimaux et sont raccourcies ici.

### Ce qui sépare une session et ce qui ne la sépare pas

Lisez ceci avant de montrer un playground à quelqu'un d'autre.

Dans la 0.1.49, **le système d'exploitation ne sépare rien**. Chaque session est un processus de
l'utilisateur qui a démarré le playground, avec les droits de cet utilisateur. Ce qui garde une
page dans sa session, c'est Rusterpret lui-même, avec les vérifications de
[l'interface](#ce-quune-page-peut-lire-tant-que-linterface-est-active) : une page n'est compilée
qu'à partir des fichiers de son dossier et avec un environnement vide, et une page en cours
d'exécution atteint les fichiers sous son dossier et ni l'environnement, ni un socket, ni un autre
processus. Un test écrit onze tentatives de ce genre dans la page d'un visiteur, parmi lesquelles
un fichier extérieur à la compilation et à l'exécution, la source de la session voisine, un lien
qui mène dehors, une connexion sortante, une boucle et une allocation sans fin, et vérifie
qu'aucune n'obtient quoi que ce soit de l'extérieur et que la voisine et le fichier extérieur
restent intacts.

Ces vérifications ont été faites pour un programme qui écrit des pages pour vous. Elles ne sont pas
une frontière contre un inconnu. Une erreur dans l'interpréteur ou dans le compilateur serait une
erreur avec les droits de votre utilisateur, et si l'exécution d'une page est bornée en pas et en
mémoire, son analyse n'est bornée qu'en temps. C'est pourquoi le playground n'écoute que sur
`127.0.0.1`, ne répond qu'aux requêtes adressées à `127.0.0.1` ou à `localhost` avec son port, ou
à un nom donné avec `--host`, et **il n'existe ni playground public ni lien vers un playground**.

Une deuxième frontière est écrite et n'a jamais tourné. Avec `--machine`, `--kernel` et `--image`,
chaque session est sa propre machine virtuelle, démarrée par Firecracker sans périphérique réseau,
avec une image en lecture seule de l'environnement d'exécution et avec son dossier en mémoire. La
machine de test Linux ne peut pas démarrer de machines virtuelles, donc seul le démarrage a été
vérifié, contre un substitut de Firecracker. Savoir si la machine démarre, ce qu'elle coûte et si
elle tient reste ouvert, voir [Limites connues](#limites-connues-de-la-0149).

## Ligne de commande

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>] [--api [--host <name>]]
rusterpret mcp [<folder> | <file.rs>] [--port <port> [--api] [--host <name>]] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>]
rusterpret playground [--port <port>] [--preview-port <port> | --one-address] [--sessions <number>] [--idle <seconds>] [--lifetime <seconds>] [--call-limit <seconds>] [--host <name>] [--machine <program> --kernel <file> --image <file> [--memory <MiB>] [--processors <number>]]
rusterpret cache [prune [--all] [--dry-run]]
```

Sans dossier ni fichier, c'est le dossier courant qui est servi. Depuis la 0.1.35, le dossier ou le
fichier peut se trouver avant, entre ou après les options : `rusterpret serve --api ./site --port 0`
sert `./site`.

Une option et sa valeur peuvent aussi former un seul argument avec `=` entre les deux : `--port=8787`
signifie `--port 8787`. Une option sans valeur n'en prend pas non plus ainsi : `--api=true` se
termine par l'aide d'utilisation et le code de sortie 2.

`serve` répond aux navigateurs. Le serveur n'écoute que sur `127.0.0.1`. Le port par défaut est
`8787`. Avec `--port 0`, le système choisit un port libre et Rusterpret l'affiche.

`mcp` répond à un client MCP sur l'entrée standard et la sortie standard et n'écoute sur aucun port.
Avec `--port`, il sert aussi le site à un navigateur.

`--api` active l'API HTTP et MCP sur HTTP sous `/.rusterpret/`, voir [MCP et API](#mcp-et-api).

`--host` ajoute un nom sous lequel le serveur répond tant que l'interface est active, voir
[Qui peut l'atteindre](#qui-peut-latteindre).

`--analysis-limit` est le temps que peut durer une préparation, attente d'un processus d'analyse
libre comprise, en secondes entières de 1 à 3600. La valeur par défaut est 30. Depuis la 0.1.32,
c'est aussi le plus longtemps qu'une requête attend la bibliothèque standard quand un serveur qui a
démarré sans elle la prépare.

`--analysis-memory` (depuis la 0.1.41) est le plus grand espace d'adressage que reçoit un processus
d'analyse d'une page, en MiB de 1024 à 1048576. Sans elle, il n'y a pas de telle limite, comme
avant : une source qui fait construire au compilateur quelque chose d'énorme prend ce que le système
donne jusqu'à la limite de temps. Avec elle, le processus d'analyse est démarré par `/bin/sh` avec
`ulimit -v` ; le nombre est vérifié comme nombre et remis comme argument, jamais comme texte du
shell. Une source que la limite arrête reçoit la réponse que lui donne le compilateur, avec son
diagnostic là où il en a un (« tried to allocate more memory than available to compiler ») et sinon
avec 503 et la phrase que le processus d'analyse s'est terminé et a peut-être atteint sa limite ; la
requête suivante est servie par un nouveau processus. Si le système refuse la limite, le serveur ne
démarre pas (code de sortie 2). `about` de l'interface la montre comme `analysis_memory_mib`. Trois
choses qu'elle ne fait pas : elle borne l'espace d'adressage, qui est plus que la mémoire utilisée,
si bien qu'une limite en dessous d'environ 2048 peut arrêter une analyse ordinaire ; elle protège
contre une analyse qui devient énorme et non contre la mémoire qu'un processus d'analyse garde au
fil de nombreuses préparations, qui sous Linux se situait entre 37 et 113 MiB pour une page de 196
lignes et dépend des arènes de l'allocateur de mémoire (voir
[`BENCHMARKS.md`](BENCHMARKS.md), 0.1.44). Depuis la 0.1.47, le serveur démarre son processus
d'analyse sous Linux avec `MALLOC_ARENA_MAX=2` quand cette variable n'est pas fixée dans son propre
environnement, et un processus d'analyse a alors tenu au plus 56.9 MiB de mémoire anonyme sur
100,000 préparations là où il tenait jusqu'à 124.0 MiB sans (mesuré avec la 0.1.46 et la variable
fixée à la main, voir [`BENCHMARKS.md`](BENCHMARKS.md), 0.1.47) ; une valeur que vous fixez
vous-même pour le serveur parvient inchangée au processus d'analyse, et Rusterpret ne fixe alors
rien ;
et sur macOS, qui n'a pas de limite d'espace d'adressage à fixer, l'option est acceptée
et ne borne rien, ce que le démarrage dit dans une ligne et `about` de l'interface comme
`analysis_memory_enforced` (exécuté sur un Mac pour la 0.1.42, voir le journal des modifications). Dans la 0.1.41, cela était promis et n'était pas le cas : sur macOS, le
serveur se terminait à son démarrage avec le code de sortie 2 quand l'option était donnée (corrigé
dans la 0.1.42).

Depuis la 0.1.46, la même limite borne cargo et chaque compilateur que cargo démarre, pour les
dépendances d'un projet et pour la préparation de la bibliothèque standard ; auparavant, ceux-ci
avaient une limite de temps et aucune de mémoire. La valeur parvient aussi comme argument au shell
qui démarre cargo. Chaque appel de cargo qui échoue sous l'option termine sa réponse par la phrase
« It may have reached its limit of N MiB of address space (`--analysis-memory`). », après le message
de cargo, et l'interface porte le nombre comme `memory_limit_mib` dans `error`. La phrase dit
« may » parce que rien ne distingue un compilateur qui a atteint la limite d'un compilateur qui a
échoué pour une autre raison : elle figure après chaque échec de cargo sous l'option, aussi après
une erreur ordinaire dans un crate. Le type de la réponse n'en change pas, si bien qu'un projet qui
se construit en natif peut recevoir sous l'option 500 avec un diagnostic du compilateur, là où 503
serait plus exact. Sans l'option, aucune réponse ne change. Sur la machine de test, avec 32
processeurs, la bibliothèque standard a été préparée avec 2304 MiB et pas avec 2176, où le
compilateur ne pouvait pas démarrer ses threads ; un crate a été vérifié avec 512 MiB et pas
avec 448. En dessous de 2304, le démarrage dit dans une ligne que la préparation de la bibliothèque
standard peut échouer, à moins qu'elle ne soit déjà préparée, et le serveur démarre quand même. Le
nombre a été mesuré sur cette seule machine et dépend du nombre de processeurs. Cela change une
mise à jour depuis la 0.1.45, où l'option ne bornait pas cargo : un serveur démarré avec une valeur
en dessous de 2304 et un dossier de cache vide y préparait la bibliothèque standard et répondait
200, et la 0.1.46 répond 503 jusqu'à ce que la bibliothèque ait été préparée une fois avec une
limite plus haute ou sans limite. Exécuté avec 1024 après la publication, le compilateur s'est
terminé par « memory allocation of 22020112 bytes failed », et le même dossier de cache a répondu
200 après un démarrage avec 4096. Une préparation que
la limite a arrêtée ne laisse rien qu'un démarrage ultérieur prenne pour préparé : le démarrage
suivant avec une limite plus haute ou sans limite prépare la bibliothèque standard et répond. Les
scripts de build et les macros procédurales sont refusés avant que cargo s'exécute, si bien que la
limite ne les atteint pas ; elle les atteindrait dès qu'ils s'exécuteraient.

`--cargo-limit` est le temps que peut durer un appel de cargo, pour les dépendances d'un projet et
pour la bibliothèque standard, en secondes entières de 1 à 3600. La valeur par défaut est 600.
Ensuite l'appel est arrêté, les requêtes qui attendaient reçoivent 503, et la requête suivante
prépare de nouveau. Depuis la 0.1.32, c'est aussi le plus longtemps qu'un démarrage ou une requête
attend un autre processus qui prépare la bibliothèque standard dans le même dossier du cache.

`--lock-limit` est le temps pendant lequel une requête attend un verrou de fichier, en secondes
entières de 1 à 3600. La valeur par défaut est 30.

`playground` sert l'éditeur de [Un playground dans le navigateur](#un-playground-dans-le-navigateur)
sur `--port` et ne prend pas de dossier : chaque session reçoit le sien sous le dossier temporaire
du système, et les dossiers d'un playground antérieur sur le même port sont supprimés au démarrage.

`--preview-port` est le port d'où viennent les aperçus. Sans lui, le système en choisit un libre et
Rusterpret l'affiche. `--one-address` sert au contraire les aperçus sur le port de l'éditeur, pour
un endroit qui n'offre qu'un seul port. Alors seule la sandbox du navigateur sépare un aperçu de
l'éditeur, et le journal le dit.

`--sessions` est le nombre de sessions à la fois, de 1 à 1000. La valeur par défaut est 8. `--idle`
est le temps après lequel se termine une session qui n'a pas servi, `--lifetime` le temps après
lequel elle se termine dans tous les cas, et `--call-limit` le temps qu'un appel à une session peut
prendre avant que la session soit terminée, chacun en secondes entières de 1 à 86400. Les valeurs
par défaut sont 600, 3600 et 120.

`--host` nomme une adresse de plus à laquelle le playground répond, par exemple
`play.example:8080` derrière un proxy qui transmet le nom. L'option peut être donnée plusieurs
fois. Le playground n'écoute toujours que sur `127.0.0.1`.

`--machine`, `--kernel` et `--image` démarrent chaque session dans une machine virtuelle : le
programme Firecracker, le noyau de l'invité et l'image avec l'environnement d'exécution, sous Linux
avec KVM. `--memory` est la mémoire d'une machine en MiB, de 128 à 65536, 1024 par défaut, et
`--processors` son nombre de processeurs, de 1 à 32, 1 par défaut. Ces options n'ont jamais démarré
de vraie machine, voir
[Ce qui sépare une session et ce qui ne la sépare pas](#ce-qui-sépare-une-session-et-ce-qui-ne-la-sépare-pas).

`cache` liste les bibliothèques standard préparées dans le dossier de cache, d'environ 100 MB
chacune comme plus haut, avec la version qui l'a créée et si elle est utilisée. Chaque version
prépare la sienne et laisse les autres ; depuis la 0.1.35, le démarrage d'un serveur indique combien
il y en a et la place que prennent leurs bibliothèques, sans le reste de ce que contient un tel
dossier, que `cache` additionne. `cache prune` supprime les dossiers des autres versions qu'aucun
serveur n'utilise et qu'aucun démarrage ne prépare :

```console
$ rusterpret cache prune --dry-run
would remove 0.1.33-2-nightly-2026-11-14-x86_64-unknown-linux-gnu (106 MB)
kept 0.1.34-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: another process holds its file in-use: a server of that version, or another prune
kept 0.1.49-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: this version
would free 106 MB
```

Il compte les tailles en millions d'octets, une bibliothèque y apparaît donc avec 106 MB. Depuis
la 0.1.48, un dossier gardé est nommé sans sa taille : `cache prune` n'additionne que ce qu'il
supprime ou supprimerait, et `cache` additionne tout. `cache prune` ne touche que des dossiers du
dossier de cache dont le nom et les fichiers sont ceux que crée
Rusterpret, ne suit aucun lien et laisse la bibliothèque de la version qui l'exécute. Depuis la
0.1.35, chaque serveur et chaque processus d'analyse tient un verrou partagé sur le fichier `in-use`
de la bibliothèque qu'il utilise, et un démarrage qui en prépare une tient `lock` ; `prune` ne
supprime un dossier que lorsqu'il obtient les deux à la fois pour lui seul, et le garde lorsque le
système de fichiers ne verrouille pas. Un serveur d'une version antérieure à la 0.1.35 ne tient pas
un tel verrou, son dossier est donc gardé et listé avec ce motif. `--all` le supprime aussi ; un
serveur de cette version encore en marche ne prend alors plus en compte aucune modification d'une
page jusqu'à son redémarrage. `--dry-run` montre ce qui serait supprimé et ne supprime rien. Un
dossier qu'il supprime est d'abord renommé en un nom caché puis supprimé, de sorte qu'un second
`prune` au même moment ne le trouve plus ; un tel dossier caché, laissé par un `prune` qui s'est
arrêté brutalement, est listé par `cache` et supprimé par le `prune` suivant. Depuis la 0.1.48, une
ligne `removing` nomme un dossier avant qu'il soit additionné et supprimé, parce que les deux
peuvent prendre longtemps sur un disque qui n'a pas lu le dossier récemment ; la taille figure dans
la ligne `removed`. Un `prune` interrompu à ce moment-là laisse un tel dossier caché. Depuis la
0.1.37, un
`prune` tient un verrou à lui pendant qu'il travaille, et un dossier caché qu'un autre `prune` est
en train de supprimer à ce moment-là lui est laissé ; la 0.1.35 et la 0.1.36 pouvaient le prendre et
le compter deux fois. `RUSTERPRET_CACHE` désigne le dossier dans lequel il travaille : un dossier qui s'y trouve et dont le nom et les
fichiers suivent le schéma est pris pour un dossier de Rusterpret, ne désignez donc aucun dossier
qui contient autre chose. L'interface pour les programmes n'a pas une telle opération : un programme
ne supprime rien dans le dossier de cache de l'utilisateur qui exécute le serveur.

Un serveur de la 0.1.35 ou ultérieure dont la bibliothèque est supprimée pendant qu'il tourne la
prépare de nouveau à la modification suivante d'une page, qui prend alors une fois environ 15
secondes ; une page qui n'a pas changé répond comme avant.

## Prérequis en détail

Rusterpret utilise les mécanismes internes du compilateur, il lui faut donc une toolchain nightly
précise avec trois composants supplémentaires. L'installeur s'en charge. Les détails :

| Prérequis | Valeur |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Composants | `rustc-dev` (le compilateur sous forme de bibliothèque), `llvm-tools` (sans lui, l'édition de liens échoue avec `ld: library 'LLVM' not found`), `rust-src` (les sources de la bibliothèque standard, préparées au premier démarrage) |
| Espace disque | 1.0 GB pour la toolchain sous macOS, 1.5 GB sous Linux, et 100 MB pour la bibliothèque standard préparée, 200 MB quand le serveur sans l'interface et l'interface pour les programmes sont tous deux utilisés (depuis la 0.1.29) |
| Dossier de cache | `~/.cache/rusterpret` sous Linux, `~/Library/Caches/rusterpret` sous macOS, ou le dossier indiqué dans `RUSTERPRET_CACHE` |
| Éditeur de liens | celui du système : sous macOS celui des Command Line Tools de Xcode (`xcode-select --install`), sous Linux un compilateur C `cc` (sous Debian et Ubuntu, celui de `build-essential`) |
| Plateforme testée | 0.0.2 à 0.1.49 : Ubuntu 26.04 sur x86_64 (`x86_64-unknown-linux-gnu`). Depuis la 0.1.7, les tests y tournent aussi avec la bibliothèque standard de `aarch64-apple-darwin`, interprétée sous Linux. 0.1.7 à 0.1.11, le code de la 0.1.12 et de la 0.1.13 avant leur publication, et la section pour les assistants de la 0.1.14 avant sa fusion avec le playground : vérifiés à la main sous macOS 27.0.1 sur Apple M5 Max (`aarch64-apple-darwin`). 0.0.1 : macOS 27 sur Apple Silicon |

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

Les commandes de ce tableau ont été exécutées sur la machine de test Linux pour la 0.1.34 sur le
code de `b995b12`, avant sa publication (`research/2026-12-22-0.1.34/readme-table/`) ; les lignes de
la compilation, de l'installation, du paquet et du premier démarrage ont tourné sur `9980ad0`, dont
le programme est le même, et les quatre dernières lignes avec `testctl.py full` sur `7a8e228` et
avec la mesure de la version. Pour la 0.1.35, les lignes de la compilation, de l'installation, du
paquet et du premier démarrage ont tourné de nouveau sur le code de son tag, et `testctl.py full`
sur `169a037` ; les autres lignes n'ont pas été relancées pour elle, et les commandes de
`rusterpret cache` figurent sous [Ligne de commande](#ligne-de-commande). Pour la 0.1.40, dont la
compilation release est une seule unité, les lignes de la compilation, de l'installation, du paquet
et du premier démarrage ont tourné de nouveau sur `c674ffa8`, le premier démarrage en 14.9 s. Pour
la 0.1.46, les lignes de la compilation, de l'installation, du paquet, du premier démarrage,
`hello.rs`, `examples/calculator.rs`, la page avec `run(x: i32)`, `examples/site`,
`examples/vorgaenge` et le premier formulaire de `examples/ablage` ont tourné de nouveau sur
`eef2dcd1`, le premier démarrage en 14.6 s. Pour la 0.1.47, les mêmes lignes ont tourné de
nouveau sur `c394852e`, le premier démarrage en 16.9 s sur une machine sous la charge d'un autre
utilisateur, et avec elles une page qui démarre un thread et le joint, qui répond `42`. Pour la
0.1.48, les mêmes lignes ont tourné de nouveau sur `22dcf2f1`, le premier démarrage en 17.3 s sous
la même charge, et avec elles une page qui dort 50 ms, qui a répondu au bout de 78 ms. Pour la
0.1.49, les mêmes lignes ont tourné de nouveau sur `189364d7`, le premier démarrage en 15.3 s
pendant qu'une vérification de la machine chargeait le disque, et avec elles un lien posé à
`calls` dans le dossier d'un projet dans le cache, qui a été refusé avec 503. Jusqu'à
la 0.1.33, cette phrase nommait chaque nouvelle version, alors que le journal des modifications
consigne la dernière exécution de ces commandes pour la 0.1.22. Cette machine garde le port 8787
libre pour d'autres travaux, chaque `serve` et chaque `mcp` avec un port y ont donc été lancés
avec un autre port, et chaque `curl` a interrogé ce port :

| Commande | Résultat |
| --- | --- |
| `rustup toolchain install` dans la copie de travail | installe `nightly-2026-11-14` avec les composants de `rust-toolchain.toml` |
| `cargo build --release` | 23.5 s depuis un répertoire cible vide, mesuré pour la 0.1.40, dont la compilation release est une seule unité ; 16.9 s pour la 0.1.39, découpée en 16 unités ; binaire de 2,705,688 octets |
| `cargo run --release -- serve ./examples/calculator.rs` | sert sur `127.0.0.1` et répond `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | idem, sans cargo |
| `cargo install --path . --root <directory>`, puis `rusterpret serve ./examples/calculator.rs` | la commande installée sert sur `127.0.0.1` et répond `16` |
| `cargo package`, puis hors de la copie de travail `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | la crate telle qu'elle est publiée s'installe et sert |
| la même installation avec la toolchain stable | échoue comme décrit plus haut |
| le premier démarrage de la commande installée avec un dossier de cache vide | prépare la bibliothèque standard dans 101 MB, puis sert : en 14.8 à 19.2 s dans la mesure de la 0.1.24, et pour la 0.1.35 en 31.8 s une fois pendant que le système vérifiait ses fichiers, puis en 14.7 et 15.2 s, à côté de 14.8 et 15.1 s avec la 0.1.34 à tour de rôle |
| `rusterpret serve hello.rs`, puis `curl http://127.0.0.1:8787/` | `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8` |
| `curl http://127.0.0.1:8787/` avec `examples/calculator.rs` | `16`, puis `18` après avoir remplacé `let x = 8;` par `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, sans `x` et avec `?x=2000000000`, avec `run(x: i32)` | `14`, `0`, la phrase sur le paramètre manquant avec le statut 400, et le message de dépassement de capacité avec le statut 500 |
| `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` avec la page qui prend trois paramètres | `HOHOHO` |
| `rusterpret serve ./examples/site`, puis `curl` sur `/`, `/about`, `/double?x=21` et `/index.rs` | la page d'accueil avec `21 doubled is 42.`, la page statique en HTML, `42`, et le statut 404 pour la source |
| `let x = 21;` remplacé par `let x = 50;` dans `index.rs` | `50 doubled is 100.` à la requête suivante |
| `rusterpret serve ./examples/vorgaenge`, puis `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 et A-103, puis A-101 seul après avoir changé le statut de A-103 dans `records.rs` |
| `rusterpret serve ./examples/formular`, puis `curl -i http://127.0.0.1:8787/vorgang` | 200 et le formulaire avec le bouton « Erledigt » |
| `curl -i -d id=A-101 http://127.0.0.1:8787/vorgang`, puis deux fois `curl -i` sur le `Location` | `303 See Other` avec `Location: /vorgang?erledigt=A-101`, puis deux fois la confirmation, et le journal montre un seul `POST` |
| `curl -i -d id=B-7`, `curl -i -X POST` et `curl -i -H 'Origin: http://example.com' -d id=A-101` sur la même adresse | 400 avec le message de la page, 400 avec `Form field id is missing`, et 403 |
| un texte modifié dans `vorgang.rs` pendant que le serveur tourne | la requête suivante affiche le nouveau texte |
| `rusterpret serve ./examples/formular --api` avec `RUSTERPRET_TOKEN=my-secret`, puis la ligne `curl` de la section « Formulaires » qui envoie le formulaire par l'API HTTP | la réponse qui y est montrée, avec le statut 303 et le `Location` |
| `rusterpret serve` dans une copie de `examples/ablage`, puis `curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge`, puis `GET /vorgaenge` | `303 See Other` avec `Location: /vorgaenge?erledigt=A-101`, `.daten/erledigt.txt` contient `A-101`, et la liste montre A-101 comme réglée |
| le même serveur arrêté avec Ctrl+C et relancé, puis `GET /vorgaenge` | A-101 est toujours réglée |
| `chmod 555 .daten`, puis `curl -i -d id=A-102` sur la même adresse, puis `GET /vorgaenge` | 500 avec `Nicht gespeichert` et `Permission denied (os error 13)`, puis la liste comme avant |
| une page qui change le propriétaire d'un fichier et une qui lit l'environnement | statut 501 avec le nom de la fonction atteinte |
| une page qui copie un fichier, liste son dossier et demande son dossier de travail | le nombre d'octets copiés, les noms triés du dossier et le dossier servi comme dossier de travail |
| une page qui change son dossier de travail, y lit un fichier et fixe sa date de modification | `true`, le contenu du fichier et la date qu'elle a fixée |
| une page qui lit `../outside.txt` | statut 501 et `which lies outside the served folder` |
| un dossier avec `about.rs` et un fichier `about`, puis `curl -i http://127.0.0.1:8787/about` | le programme répond, avec `X-Rusterpret-Hidden: about` |
| `rusterpret serve` dans `research/2026-12-04-first-crate/project`, avec `strsim` dans le dossier de cargo, puis `curl http://127.0.0.1:8787/` | prépare les dépendances avec cargo en 235 à 653 ms en quatre démarrages sous une charge de 0.5 à 1.4 avant d'afficher son adresse, puis `1`, et `3` après la copie de `index-two.rs` sur `index.rs`, sans redémarrage ; `cargo run` dans le même projet affiche `1` et `3` |
| le même projet avec `--api`, avec `RUSTERPRET_CACHE` sur son dossier `cache/rusterpret`, puis sur `.cache/rusterpret` | le premier se termine avec le code de sortie 2 et nomme le dossier de cache dans le dossier servi ; le second sert `1`, et `read` d'un fichier sous `.cache` répond 403 |
| `rusterpret serve` dans une copie de `research/2026-12-05-local-library/project`, puis `curl http://127.0.0.1:8787/`, puis `self.start + 1` remplacé par `self.start + 2` dans `mylib/src/lib.rs` | `1`, et `2` à la requête suivante, la page restant intacte et sans redémarrage ; `cargo run` dans le même projet affiche `1` et `2` |
| `RUSTERPRET_TOKEN=my-secret rusterpret serve <copy of examples/site> --api`, puis les quatre lignes `curl` de la section « L'API HTTP » | les réponses qui y sont montrées : la description de `/double`, `42` pour `x=21`, le nouveau fichier `triple.rs`, et `42` depuis `/triple?x=14` |
| la première de ces lignes `curl` sans le jeton, puis avec le jeton et `Origin: http://example.com` | statut 401, et statut 403 |
| avec `--api`, une page qui crée un lien symbolique vers un fichier du dossier et le déplace | `Ok(())` pour les deux, et le fichier lu par le lien déplacé |
| avec `--api`, une page qui crée un lien avec la cible `x/../about.html` | 501 avec la phrase sur `..` dans la cible d'un lien, et aucun lien n'a été créé |
| avec `--api`, `describe` et `run` par l'API HTTP et `GET` d'une page avec une variable inutilisée | les deux portent dans `diagnostics` l'avertissement `unused_variables` à la ligne 2, colonne 9, de la préparation de version 1, et `run` le corps `42` ; `GET` répond `42` seul |
| `rusterpret mcp <copy of examples/site>`, interrogé par le client TypeScript officiel pour MCP | onze outils, trois prompts, les fichiers du dossier comme ressources, et `42` de l'outil `run` pour `/double` avec `x=21` |
| `rusterpret mcp <copy of examples/site> --port 8787`, puis `curl 'http://127.0.0.1:8787/double?x=21'` pendant que le client est connecté | `42`, et l'outil `about` nomme cette adresse |
| `rusterpret mcp <copy of examples/site> --port 0`, interrogé par l'entrée standard | l'outil `about` nomme un port que le système a choisi ; `/double?x=21` répond `42` avec `Host` `127.0.0.1:<port>` et `localhost:<port>`, et 403 avec `Host: rebound.example` ; `tools/list` donne à `run`, `get` et `evaluate` `readOnlyHint` false |
| la même chose avec `--port <port> --host rebound.example` | `42` avec `Host: rebound.example`, 403 avec `Host: other.example` |
| `rusterpret serve <copy of examples/site> --api`, puis `GET /about.html` avec `Host: rebound.example` | 403, et 200 avec l'adresse du serveur ; sans `--api`, 200 sous n'importe quel nom ; `--host` sans `--api` se termine par l'aide d'utilisation et le code de sortie 2 |
| `claude plugin validate ./claude-plugin` et `claude plugin validate .` avec Claude Code 2.1.332 | `✔ Validation passed` pour les deux, et « These checks found nothing to report » pour le plugin |
| `mcp-publisher validate server.json` du MCP Registry, version 1.8.33 | `server.json is valid` |
| la ligne de commande de l'entrée pour le MCP Registry, interrogée par l'entrée standard : `rusterpret mcp <copy of examples/site> --port 0`, et `rusterpret mcp . --port=0` dans ce dossier | les deux fois, `about` nomme le dossier et une adresse avec un port choisi par le système, et `/double?x=21` répond `42` ; `rusterpret serve <copy of examples/site> --api=true` se termine par l'aide d'utilisation et le code de sortie 2 |
| les deux commandes de la section « Utiliser avec Codex ou Claude Code » | pas sur la machine de test Linux, où aucun des deux clients n'est connecté à un compte. Elles ont tourné sur un MacBook, comme le dit cette section |
| ouverture de l'adresse dans un navigateur, modification du fichier, rechargement | non répété depuis la 0.0.1, parce que le navigateur de la machine de test n'a pas le droit d'ouvrir des adresses locales. Dernière exécution avec la 0.0.1 sur un Mac |
| `rusterpret playground`, puis les quatre lignes `curl` de la section « Un playground dans le navigateur » | les réponses qui y sont montrées : une session avec son aperçu, la description de sa page, `303` avec l'adresse de l'aperçu, et A-102 comme fait |
| dans cette session, `read` et `write` par l'API, avec `"Erledigt"` changé en `"Abhaken"`, puis `GET` de l'aperçu | deux boutons « Abhaken », aucun « Erledigt », et A-102 toujours fait |
| un deuxième `POST` à `/.rusterpret/playground/session`, puis `GET` de son aperçu | trois boutons « Erledigt » et aucun dossier fait |
| `POST /.rusterpret/playground/reset` avec la première session | l'ancien aperçu répond 404 et l'ancienne session 401, et le nouvel aperçu montre trois boutons « Erledigt » et aucun dossier fait |
| une page avec une erreur de type écrite dans une session, puis `GET` de l'aperçu | 500 avec `X-Rusterpret-Error: diagnostic` et `error[E0308]: mismatched types` |
| `GET /` et `GET /about` sur le port des aperçus, et un aperçu demandé sur le port de l'éditeur | 404 chacun |
| `POST` à `/.rusterpret/playground/session` avec `Origin: http://example.com`, puis avec `Host: example.com` | 403 chacun |
| `rusterpret playground --sessions 1`, puis deux sessions | la deuxième répond 503 avec le type `busy` |
| `rusterpret playground --idle 2`, une session, et son aperçu tout de suite et après 3.5 secondes | 200, puis 404 |
| `rusterpret playground --one-address`, une session et son aperçu | l'aperçu est l'adresse relative `.rusterpret/preview/<key>/`, et sa réponse porte `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'` |
| `node tests/playground/page.mjs`, qui exécute le script de la page contre deux vrais playgrounds et un substitut du document | 40 vérifications réussies |
| la page du playground dans un navigateur | pas sur la machine de test Linux, qui n'a pas de navigateur pour cela. L'agent de vérification l'a ouverte dans Chromium 158 sur macOS 27.0.1 avec le code de la 0.1.13, commit `aa1e014` : 19 vérifications d'un visiteur et 2 de l'historique du navigateur réussies. Les fichiers de la page n'ont pas changé après la 0.1.13 |
| une session dans une machine virtuelle (`--machine`, `--kernel`, `--image`) | non exécutée. La machine de test Linux n'a pas accès à `/dev/kvm`. Un test démarre le playground avec un substitut de Firecracker et vérifie le plan de la machine et le chemin vers son socket |
| `cargo test` | 435 tests réussis, 8 ignorés : le benchmark, l'exécution d'endurance, les cinq tests du démarrage à froid et un assistant que les tests démarrent comme processus à eux |
| `RUSTERPRET_TARGET=aarch64-apple-darwin cargo test`, qui exécute chaque test avec la bibliothèque standard de macOS sur Apple Silicon, interprétée sous Linux | chaque test a réussi, sauf deux qui sont laissés de côté à dessein : l'un compare du code vectoriel de x86_64, et l'autre compare les arguments d'une bibliothèque locale avec `cargo check -v` pour cette cible, pour laquelle la toolchain de l'hôte n'a pas de bibliothèque standard |
| `uv run --no-project measure.py <results> <program of 0.1.33> <port> benchmarks crates`, qui exécute six fois `cargo test --release --test acceptance benchmark -- --ignored --nocapture` ; chacune de ses phases a tourné pour la dernière fois pour la 0.1.30 | les mesures de `BENCHMARKS.md` |
| `RUSTERPRET_REFERENCE=<folder with the TypeScript SDK for MCP> uv run --no-project testctl.py full` | formatage, lint, le paquet de fuzzing, tests, la vérification avec le client de référence, exécution aléatoire approfondie, trois minutes de fuzzing pour chacune des quatre cibles, démarrage à froid et paquet réussis |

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

L'interface pour les programmes est testée de la même façon. Les mêmes appels passent par l'API HTTP,
par MCP sur HTTP et par MCP sur l'entrée standard et doivent renvoyer la même chose, et chaque
résultat est vérifié par rapport au schéma que son outil annonce.

[`CONTRIBUTING.md`](../../CONTRIBUTING.md) explique comment préparer une copie de travail, comment les
tests sont organisés, quelles règles suit le code et comment une version est publiée.

## Documents

- [`CHANGELOG.md`](CHANGELOG.md) : ce que contient chaque version, les décisions qui la sous-tendent et les leçons tirées
- [`BENCHMARKS.md`](BENCHMARKS.md) : toutes les mesures, avec la méthode et la machine
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md) : développement, tests, règles, publications (en anglais uniquement)

Ce README, le journal des modifications et les benchmarks sont tenus à jour en six langues : anglais,
allemand, espagnol, français, turc et arabe. Les messages du programme et les diagnostics du
compilateur sont en anglais.

## Limites connues de la 0.1.49

- **Depuis la 0.1.49 : un lien dans le dossier d'un projet dans le dossier de cache est refusé, et
  trois choses restent ouvertes.** Avant son premier accès, une préparation vérifie que
  `crates/<project>` dans le dossier de cache et `calls`, `manifests`, `shared` et
  `no-target-specifications` qu'il contient sont des dossiers, et `message-of-cargo.txt` un fichier,
  là où ils existent, et qu'aucune entrée directement dans `crates/<project>` ou directement dans
  son `shared` n'est un lien. Le dossier de chaque exécution, `calls/<number>-<run>` et les copies
  dans `manifests`, est créé à neuf et jamais à travers ce qui se trouve sous son nom : un dossier
  laissé là est d'abord supprimé, et un lien ou un fichier termine la requête. Tout cela termine la
  requête avec 503 et le chemin, et rien n'est écrit. Jusqu'à la 0.1.48, Rusterpret suivait un tel
  lien : il écrivait et supprimait ses propres fichiers derrière lui, et par un lien sous le nom
  d'une exécution il écrivait l'instantané de la configuration de cargo, qui peut contenir un jeton.
  Seul qui peut écrire dans votre dossier de cache peut en poser un. Ce qui reste ouvert : la
  fenêtre entre la vérification et l'usage, si bien qu'un lien posé après la vérification, pendant
  que cargo tourne, n'est pas remarqué ; les dossiers que cargo crée plus profondément dans le
  dossier de build ne sont pas vérifiés ; et un lien au-dessus de `crates/<project>` reste permis,
  parce qu'un dossier de cache atteint par un lien est un cas ordinaire.
- **Depuis la 0.1.48 : les requêtes qui attendent un temps ne sont bornées que par le système.** Le
  serveur n'a pas de nombre de requêtes qui peuvent attendre à la fois : 300 requêtes qui ont dormi
  chacune 5 secondes l'ont porté à 301 threads et 80 MiB, dont 74 MiB sont restés ensuite (une
  exécution sous Linux sous une autre charge). Une requête dont le client a fermé la connexion n'est
  pas terminée ; elle continue d'attendre jusqu'à son moment ou jusqu'à la limite de 10 secondes.
  Ensemble, un client avec des connexions courtes peut laisser derrière lui beaucoup de requêtes en
  attente. Ce n'est pas pire qu'une requête qui calcule jusqu'à la limite de pas, mais moins cher à
  provoquer. Ne servez pas de pages qui dorment à des clients auxquels vous ne faites pas confiance.
- **Sous macOS, `fs::copy` est fait par le système lui-même depuis la 0.1.43, par un dossier à
  lui,** afin que les attributs étendus, les flags et la resource fork d'un fichier suivent comme en
  natif. Ce qui découle de la façon dont c'est construit : une page sous macOS ne peut pas utiliser
  un nom qui commence par `.rusterpret-copy-`, avec ses lettres dans n'importe quelle casse (501).
  Si le serveur est tué au milieu d'une copie, un dossier de ce nom reste dans le dossier de la
  cible ; une page le voit dans un listage et ne peut ni le nommer ni le supprimer,
  `fs::remove_dir_all` du dossier au-dessus se termine par 501, et vous le supprimez à la main,
  parce que Rusterpret ne le fait jamais. Ne laissez pas deux serveurs de versions différentes
  servir le même dossier sous macOS : un serveur de la 0.1.42 ou plus ancien ne tient pas ses pages
  à l'écart de ce dossier. L'interpréteur ne compare pas le propriétaire du dossier qu'il a créé ;
  il vérifie que le dossier est celui qu'il a ouvert et qu'il est vide. Là où le système de fichiers
  ne nomme aucun fichier par son identité ou n'accepte aucun lien physique, une copie reçoit 501.
  Qu'aucune page n'atteigne le dossier d'une copie sous aucun nom a été exécuté sous Linux avec la
  bibliothèque standard de macOS interprétée, et non sous macOS ; une copie d'un volume à un autre
  a été exécutée sur un Mac après la publication et donne ce que donne la copie native. Un chemin
  par plus de 32 liens symboliques, ou de 1,024 octets et plus, se termine sous macOS comme en natif
  depuis la 0.1.43 (exécuté sur un Mac).
- Tant que l'interface est active, un crate est compilé à partir des seuls fichiers de son propre
  dossier, donc un crate qui inclut un fichier hors de celui-ci n'y compile pas, et une page ou une
  bibliothèque locale inclut un fichier par un chemin relatif ou par le substitut d'un crate, non
  par un chemin absolu. Un cargo home qui se trouve à l'intérieur du dossier servi est refusé comme
  dossier du projet ; une toolchain à l'intérieur n'a pas été essayée avec l'interface. Un programme
  derrière l'interface connaît le chemin du dossier servi et le numéro du processus du serveur ; et
  l'indication « use `mod x` » du compilateur n'y apparaît pas, voir
  [Ce qu'une page peut lire tant que l'interface est active](#ce-quune-page-peut-lire-tant-que-linterface-est-active).
- Un argument qui n'est pas de l'UTF-8 valide, comme un dossier nommé en d'autres octets, est refusé
  au démarrage avec le code de sortie 2 (depuis la 0.1.34 ; auparavant, il était ignoré et le
  dossier du démarrage servi). Un serveur lancé à l'intérieur d'un tel dossier sans le nommer le
  sert.
- Deux points d'entrée par page, `run` pour `GET` et `post` pour un formulaire. Une page choisit son
  statut et un `Location`, pas d'autres en-têtes ni de cookies. Un formulaire est lu comme
  `application/x-www-form-urlencoded` de 64 KiB au plus, sans fichiers.
- Une panique n'a pas de trace d'appels. Le texte du hook de panique par défaut va dans le journal du
  serveur, sans sa note sur les traces d'appels.
- Un lien qu'une page crée ne peut pas contenir `..` dans sa cible, même quand la cible est dans le
  dossier, pas plus qu'un lien physique qu'une page crée d'un lien : la requête se termine par un 501,
  là où Rust natif crée le lien. Une cible relative sans
  `..` et une cible absolue restent à l'intérieur après tout déplacement. Un lien que vous posez
  vous-même peut contenir `..`, et chaque accès par lui est vérifié.
- Dans un diagnostic, Rusterpret nomme les types avec leur chemin complet, `std::string::String` là
  où `rustc` écrit `String`, et un type long en entier, là où `rustc` l'écrit dans un fichier. Le
  texte des diagnostics d'une préparation s'arrête après 128 KiB, tels que JSON les compte, par une
  ligne qui dit combien a été laissé de côté.
- Un paramètre de `run` ou `post` de type `&mut str` met fin à la requête avec un 501. Les entiers
  de 128 bits sont des paramètres depuis la 0.1.35.
- Le dossier de cache garde les bibliothèques des versions antérieures jusqu'à ce que
  `rusterpret cache prune` les supprime ; rien ne les supprime de lui-même.
- La page d'un projet et ses bibliothèques locales sont compilées par Rusterpret, pas par cargo,
  avec les réglages que cargo leur donne dans ses propres appels du compilateur. Des flags pour le
  compilateur, dix sont repris, voir [Vos propres bibliothèques](#vos-propres-bibliothèques) ; un
  projet qui en définit un autre reçoit un 501 qui le nomme, et de même tout flag dans
  l'environnement du serveur tant que l'interface est active.
- Une page n'atteint que les fichiers sous le dossier servi, et, tant que l'interface pour les
  programmes est active, seulement ceux que l'interface atteint. Chaque chemin est utilisé par des
  dossiers ouverts, par les appels d'une page, par les opérations de l'interface, par la livraison
  d'un fichier et par le compilateur tant que l'interface est active, de sorte qu'un dossier
  remplacé par un lien entre la vérification d'un chemin et son utilisation ne peut pas le mener
  au-dehors. Un fichier dont le chemin a changé à ce moment-là n'est pas livré (404). Sur un système
  de fichiers qui ne sait pas nommer un fichier relativement à un dossier ouvert (ni `/proc/self/fd`
  ni `/.vol`), une modification des permissions, un dossier avec un mode, les liens et un chemin qui
  passe par un lien se terminent par un 501, et l'interface n'y lit ni n'écrit par un lien. Un
  dossier qu'un autre programme déplace hors du dossier servi pendant qu'une page y travaille reste
  utilisable pour cette requête par les noms qui se trouvent sous lui, comme nativement, mais une
  page ne peut pas en remonter. Le propriétaire d'un fichier ne peut pas encore être changé. L'accès
  aux fichiers sous macOS a été vérifié sur un Mac avec l'exemple de stockage et les tests de la
  0.1.8 à la 0.1.11 ; les tests qui remplacent un dossier pendant qu'un appel s'exécute n'ont pas
  tourné sur un Mac.
- Une requête qui attend un verrou de fichier réessaie toutes les 1 à 16 ms : elle peut donc obtenir
  un verrou relâché jusqu'à 16 ms plus tard qu'un programme natif, et son attente n'apparaît pas dans
  `/proc/locks`. Au bout de 30 secondes, ou de `--lock-limit`, elle se termine avec une erreur.
- L'environnement et les fonctions externes ne sont pas encore pris en charge, et l'entrée
  standard ne l'est pas non plus. Depuis la 0.1.47, les threads tournent sous Linux, un à la fois
  et avec les cinq limites énumérées sous [Threads](#threads) ; sous macOS, le démarrage d'un
  thread reçoit 501 pour réponse. Le journal des modifications de la 0.1.3 liste ce que sa relecture
  a encore trouvé de non pris en charge, et
  celui de la 0.1.4 ce qui en fonctionne désormais.
- À quelques endroits, une page montre autre chose que le même fichier compilé en programme natif :
  `std::any::type_name` et `module_path!` nomment la crate d'une page `rusterpret_source`, sauf si
  la page est le fichier d'une cible de son paquet (depuis la 0.1.33) : `src/lib.rs`, `src/main.rs`,
  un fichier sous `src/bin` ou un fichier que nomme un `[[bin]]` ou `[lib]` porte le nom que cargo
  donne à cette cible. Rusterpret compile chaque page comme la racine d'une crate à elle, si bien
  qu'une page qui est nativement un module de la bibliothèque, comme `src/foo.rs` derrière
  `mod foo;`, reste `rusterpret_source` là où le programme natif dit `my_pack::foo`, et de même un
  fichier sous `examples`, `tests` ou `benches` ou dans un dossier plus profond sous `src/bin` que
  cargo trouve de lui-même. Quand deux cibles partagent un fichier, la page porte le nom de la
  bibliothèque, ou sinon celui de la cible que le manifeste nomme en premier. Une panique à
  l'intérieur de la bibliothèque nomme toujours le fichier dans le dossier de la toolchain,
  sur x86_64 une `HashMap` avec un hacheur fixe est parcourue dans un autre ordre à partir de 100
  entrées et un `HashSet` de 1 à 7 éléments a une capacité de 7 au lieu de 14 (Rust ne promet ni
  l'un ni l'autre ; la bibliothèque est préparée avec `--cfg miri`, sous lequel la table prend un
  groupe plus étroit), `Backtrace::force_capture()` ne capture rien, et
  `is_x86_feature_detected!` et `is_aarch64_feature_detected!` ne signalent que les fonctionnalités
  que la cible active à la compilation. Les journaux des modifications de la 0.1.3 et de la 0.1.10
  en donnent la liste.
- Un `static` démarre avec sa valeur initiale à chaque requête. Ce qu'une page garde au-delà d'une
  requête, elle l'écrit dans un fichier.
- Le comportement indéfini dans du code `unsafe` n'est pas détecté.
- Chaque fichier `.rs` d'un dossier est une page, un fichier de module aussi. Interrogé directement,
  un module répond que son point d'entrée manque.
- Un fichier est vérifié à l'arrivée d'une requête. Il n'y a pas de surveillance en arrière-plan.
- Une analyse arrêtée à sa limite n'est pas expliquée. La réponse ne dit pas ce que faisait le
  compilateur.
- Seul le contenu le plus récent de chaque page est conservé. Revenir à un contenu antérieur le fait
  préparer à nouveau.
- Un thread par connexion, pas de keep-alive. C'est un serveur de développement pour une seule machine.
- Quand l'interpréteur arrête lui-même une page, à une limite ou devant quelque chose qu'il ne sait
  pas exécuter, la sortie qui se trouvait encore dans le tampon de la sortie standard est écrite
  dans le journal depuis la 0.1.41 ; jusqu'à la 0.1.40, elle était perdue après le dernier saut de
  ligne. Depuis la 0.1.45, aussi quand la page est arrêtée pendant que la bibliothèque standard
  écrit dans ce tampon ou prend le verrou de la sortie standard. Quand la page a été arrêtée
  pendant que le tampon sortait, il est laissé de côté et le message le dit, afin qu'aucun octet ne
  soit écrit deux fois. La sortie reste plus courte qu'en natif, où aucune limite n'arrête le
  programme. Sauf si la page a été arrêtée à l'intérieur d'une écriture, la fermeture de la
  bibliothèque standard tourne elle aussi après l'arrêt, avec une marge de 1,000,000 pas. Un
  allocateur global de la page peut y tourner quand le tampon est libéré, et ce qu'il y fait se
  produit : il peut écrire un fichier dans le dossier servi ou afficher un second message. La
  réponse reste celle de l'arrêt.
- Une page peut ouvrir à la fois autant de fichiers que le programme natif sous la même limite
  souple, et au plus 1,021 : au-dessus d'une limite souple de 1,024, le programme natif continue
  jusqu'à sa limite (4,093 sous 4,096) et la page s'arrête à 1,021. Pour les descripteurs qu'il
  garde lui-même, le serveur relève de 64 la limite souple de son propre processus au démarrage,
  dans la limite stricte, si bien qu'une requête qui arrive pendant qu'une page garde tous ses
  fichiers reçoit une réponse comme d'habitude (mesuré sous Linux avec les limites souples 64, 256,
  1,024, 4,096 et 16,384). Les processus d'analyse et cargo héritent de cette limite, la limite
  souple du démarrage plus 64. Là où la limite stricte laisse au serveur moins de 64, il le dit
  dans une ligne au démarrage, et une page se heurte alors d'abord à la limite du serveur, plus tôt
  que le programme natif. Les pages qui s'exécutent en même temps se partagent la réserve du
  processus.
- Le serveur MCP n'envoie aucune notification. Un client apprend qu'un fichier a changé quand il
  redemande. Il a été vérifié avec le client TypeScript officiel pour MCP, et sur un Mac avec
  Codex CLI 0.174.0 et Claude Code 2.1.336 (0.1.14) ; aucun assistant ne l'a piloté sous Linux.
- L'interface ne peut ni démarrer ni arrêter un serveur. Elle ne donne un corps à une page que sous
  forme de formulaire, avec `run` et `evaluate`, comme le fait un navigateur.
- Le playground sépare ses sessions avec les vérifications de l'interface et avec rien du système
  d'exploitation. Il est fait pour votre propre machine, et il n'écoute que sur `127.0.0.1`. Une
  machine virtuelle pour chaque session est écrite : les options, le premier processus de l'invité
  et un script qui construit l'image. Rien de cela n'a tourné dans une machine, parce que la
  machine de test Linux n'a pas accès à `/dev/kvm` : ni le démarrage, ni les limites, ni une seule
  attaque contre elle. Le test des onze tentatives de sortir d'une session n'a tourné que sous
  Linux. Un playground qu'on tue laisse les dossiers de ses sessions jusqu'à ce que le suivant
  démarre sur ce port. `about` indique à une session le chemin de son dossier sur la machine, et
  `current_dir`, `canonicalize` et `path::absolute` l'indiquent de même à une page de cette session.
- La page du playground a été ouverte dans un seul navigateur, Chromium 158 sur macOS. Firefox et
  Safari ne l'ont pas affichée. L'éditeur est un simple champ de texte pour l'unique fichier
  `index.rs`, sans coloration et sans complétion, et un fichier de plus de 1 MiB n'est pas accepté.
  La page dans l'aperçu est l'exemple tel quel, sans styles à lui.
- Une page dans un aperçu vit sous `/.rusterpret/preview/<key>/`. Un lien ou un formulaire qui
  nomme une adresse depuis la racine, comme `href="/about"`, quitte l'aperçu et reçoit 404.
- La première requête après une modification prend 6 à 38 ms sur la machine de test Linux, selon la
  page. Une requête qui arrive au moment où le serveur a démarré prend environ 36 ms, et une requête
  qui arrive 0.2 seconde plus tard 28 ms. Les chiffres se trouvent dans
  [`BENCHMARKS.md`](BENCHMARKS.md).
- Un projet ne peut dépendre que de crates de crates.io et de ses propres bibliothèques sous son
  dossier, sans script de build et sans macro procédurale. Une crate de crates.io ne peut pas
  activer `#![feature]`, parce que Rusterpret lance cargo avec `-Zallow-features=` ; la réponse est
  501 depuis la 0.1.44 et nomme la crate. Une
  bibliothèque locale atteinte par un lien, un crate de git ou d'un autre registre et un workspace sans paquet à sa racine sont refusés, et tant que l'interface est active aussi `members = ["crates/*"]`, là où `crates/[a-z]*` tourne. Cargo tourne hors ligne : ce qui n'est pas dans le
  dossier de cargo, vous le téléchargez avec `cargo fetch`. Une préparation qui a échoué est
  conservée jusqu'à ce que `Cargo.toml`, `Cargo.lock` ou un fichier de configuration de cargo
  change, ou que le serveur démarre. Un serveur qui sert un seul fichier ne lit aucun `Cargo.toml`.
  Avec l'interface active, le serveur ne démarre pas quand le dossier de cache se trouve dans le
  dossier servi sous un premier nom sans point, comme `~/Library/Caches/rusterpret` sur macOS quand
  on sert son propre dossier personnel (exécuté sur un Mac avec la 0.1.42, avec un dossier personnel créé pour la vérification) ; `RUSTERPRET_CACHE` nomme alors un autre dossier. Ce que
  cargo a vérifié reste dans le dossier de cache, dans un dossier par projet.
- Depuis la 0.1.20, une page et une bibliothèque locale reçoivent des propres appels du compilateur
  par cargo ce que cargo donne nativement à un paquet : les niveaux de `[lints]` dans `Cargo.toml`,
  dix flags pour le compilateur d'une configuration de cargo et de l'environnement, et
  l'environnement que cargo définit pour un paquet, comme `CARGO_PKG_NAME`. Un nom de `[env]` de sa
  configuration atteint le code sans l'interface ; tant qu'elle est active, une configuration qui
  définit `[env]` fait refuser le projet par un 501. Un flag hors des dix fait refuser le projet par
  un 501 avec son nom.
- Quand `Cargo.lock` manque ou ne correspond pas à `Cargo.toml`, par exemple après le changement
  de version d'une bibliothèque locale, Rusterpret l'écrit comme `cargo run`, sans le réseau. Quand
  le lockfile demande un paquet absent du cargo home, il répond 500, nomme
  `cargo generate-lockfile` et n'écrit rien. Une session du playground n'en écrit jamais. Ce qui
  garde cargo dans le dossier servi est vérifié avant l'écriture du fichier ; un projet refusé
  ensuite pour quelque chose que Rusterpret ne sait pas encore exécuter garde le lockfile écrit,
  parce que `cargo run` l'écrit là aussi. On n'écrit pas à travers un `Cargo.lock` qui est un lien
  et on ne le remplace pas (501, là où cargo écrit à travers lui), et un fichier sans droit
  d'écriture est laissé tel quel (500, comme nativement). Rusterpret ne tient pas de verrou du
  paquet pendant qu'il écrit : un éditeur qui enregistre `Cargo.lock` au même instant peut perdre
  sa modification.
- Un paquet du projet avec un autre `overflow-checks` que la page, fixé avec
  `[profile.dev.package.<name>]` ou `[profile.release.package.<name>]`, s'exécute depuis la 0.1.38 :
  chaque fonction suit le crate dont le code l'exécute, comme dans le programme que cargo construit,
  comparé avec `cargo run`. Depuis la 0.1.39, cela vaut aussi là où deux crates aux réglages
  différents exportent la même fonction : Rusterpret demande à cargo les noms que les crates portent
  dans le programme de `cargo run` et prend la copie que prend rustc. Reçoivent encore 501 : des
  vérifications de dépassement différentes à côté d'opt-levels différents ; un tel projet analysé
  pour une autre cible ; deux versions d'un même crate, ou deux crates de même nom, parmi les
  paquets ; une fonction qu'un crate de la bibliothèque standard et un crate du projet exportent
  tous deux avec des réglages différents ; et un cas où cargo ne nomme pas chaque crate de ce
  programme. Donner à chaque paquet le réglage de la page fonctionne toujours. Un tel projet paie
  pour cette question : environ 113 ms de plus pour chaque préparation des dépendances, au démarrage
  et après une modification de `Cargo.toml`, mesuré pour la 0.1.39 avec une dépendance
  (`BENCHMARKS.md`) ; une modification d'une page ne paie rien. De la 0.1.36 à la
  0.1.37, chaque projet de ce genre recevait 501, et avant la 0.1.36 les fonctions de la
  bibliothèque standard étaient vérifiées dans chaque page.
- Depuis la 0.1.36, `include` dans une configuration de cargo est pris comme cargo le prend, aussi
  imbriqué et avec `optional` : Rusterpret suit les fichiers avant que cargo tourne, les surveille,
  et chaque règle pour une configuration vaut aussi pour eux. Sont refusés avec 501 un fichier
  inclus qui est un tube nommé ou qui dépasse 16 MiB, plus de 64 fichiers inclus et, tant que
  l'interface pour les programmes est activée, un fichier inclus hors du dossier servi depuis une
  configuration qui s'y trouve et un fichier inclus qui s'y trouve et qu'on atteint par un lien ou
  qui a un second nom. Dans la 0.1.36, derrière l'interface, chaque `include` dans le dossier servi
  ou vers lui était refusé ; depuis la 0.1.37, l'instantané décrit ci-dessous le laisse passer. Un
  cycle d'inclusions se termine par 500, comme cargo se termine.
- Depuis la 0.1.37, cargo lit la configuration d'un projet une seule fois : Rusterpret prend ce que
  donne `cargo config get` dans un instantané, vérifie l'instantané et exécute avec lui chaque appel
  ultérieur de cargo dans un dossier vide à lui, de sorte qu'une configuration modifiée après la
  vérification n'atteint aucun appel. Il en découle quatre choses. Une valeur de la configuration
  qui contient un saut de ligne reçoit la réponse 501, parce que l'instantané ne peut pas la
  distinguer ; la 0.1.36 répondait comme `cargo run`. Une configuration de cargo
  au-dessus du dossier de cache qui n'est pas au-dessus du projet reçoit la réponse 501, parce que
  cargo la prendrait là ; fixez `RUSTERPRET_CACHE` à un autre dossier. Une liste comme
  `build.rustflags` que fixent à la fois une configuration et l'environnement du serveur reçoit la
  réponse 501, là où cargo réunit les deux. Et la configuration du cargo home est toujours lue par
  cargo lui-même à chaque appel.
- Sur un système de fichiers qui ne distingue pas les majuscules des minuscules ni les deux formes
  Unicode d'une lettre (APFS), un membre ou une bibliothèque locale dont le nom est écrit sous une
  autre forme que son dossier est pris depuis la 0.1.36, comme cargo le prend ; auparavant, il
  répondait 501.
- Tant que l'interface pour les programmes est activée, un nom qui commence par un point lui est
  caché, et depuis la 0.1.36 aussi un nom dont le point se trouve derrière un espace, un caractère
  ignorable, un caractère de format ou un signe combinant, ou est un point d'une autre largeur.
  Sur un système de fichiers qui prend plusieurs graphies pour un seul nom (APFS sur macOS),
  `.Cargo/config.toml` est la configuration de cargo elle-même. Là, la protection de la
  configuration de cargo derrière l'interface est montrée par cette seule règle des noms et non par
  une exécution : le test des 23 graphies a tourné sous Linux, où les graphies sont des noms
  différents, et n'a pas tourné sur un Mac.
- Depuis la 0.1.37, `include` dans le dossier servi est pris derrière l'interface, et un fichier de
  la configuration échangé contre un lien avant que cargo le lise est refusé. Le test de cet échange
  (`behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused`)
  a tourné sous Linux et n'a pas tourné sous macOS : l'agent de vérification sur le Mac l'a refusé.
  Il en va de même du test d'un fichier intégré qui commence dans cette fenêtre à intégrer un
  fichier extérieur (`behind_the_interface_an_included_file_that_starts_to_include_outside_before_cargo_reads_it_is_refused`).
- Depuis la 0.1.36, `resolver.lockfile-path` et `build.build-dir` dans une configuration de cargo,
  et `CARGO_RESOLVER_LOCKFILE_PATH` et `CARGO_BUILD_BUILD_DIR` dans l'environnement du serveur,
  reçoivent 501, et chaque appel de cargo reçoit le lockfile et le dossier de build que Rusterpret
  lui donne. Auparavant, cargo lisait et écrivait un lockfile ou un dossier de build là où un tel
  réglage le nommait, aussi hors du dossier servi et aussi tant que l'interface pour les programmes
  était activée. Les flags pour le compilateur que Rusterpret a vérifiés atteignent cargo sous la
  forme `CARGO_ENCODED_RUSTFLAGS`, donc une configuration modifiée après la vérification n'apporte
  pas d'autres flags, et le wrapper de Rusterpret ne démarre aucun autre programme que le
  compilateur de sa toolchain. Un fichier de configuration ou un `Cargo.lock` qui est un tube nommé ou qui dépasse 16 MiB reçoit 501 lui
  aussi, de même qu'une source de répertoire dont les paquets contiennent ce qui n'est pas un
  fichier. Depuis la 0.1.22, le `Cargo.toml` d'une bibliothèque locale de plus de 16 MiB reçoit
  501 lui aussi ; les versions 0.1.19 à 0.1.21 le lisaient et n'y voyaient pas un changement.
- La bibliothèque standard est préparée avec cargo dans le dossier de cache, et cargo lit chaque
  `.cargo/config.toml` d'un dossier situé au-dessus, y compris `~/.cargo/config.toml` quand le
  cache est à son emplacement habituel. Depuis la 0.1.19, ce qu'une telle configuration fixe
  n'atteint pas la bibliothèque : un wrapper et un éditeur de liens nommés là ne tournent pas, et
  un profil, des flags, un dossier cible et une source qui remplace crates.io sont supplantés,
  comme les variables de l'environnement du serveur. Ce qui ne peut pas être supplanté refuse la
  préparation avec 501, le fichier ou la clé et la raison : `[env]`, `paths`, `[patch]`,
  `include`, un éditeur de liens dans une table `target.'cfg(..)'`, une surcharge d'un paquet dans
  `[profile.release]`, une table que Rusterpret ne connaît pas, et un fichier qui est un dossier,
  un tube, qui dépasse 16 MiB ou qui n'est pas du TOML valide. Le serveur écoute quand même et
  prépare la bibliothèque à la requête suivante une fois le fichier réparé ; le playground
  s'arrête à son démarrage avec la raison. Pour garder un tel réglage, donnez à `RUSTERPRET_CACHE`
  un dossier au-dessus duquel il n'y a aucune configuration de cargo. Un `Cargo.toml` au-dessus du
  cache ne décide de rien non plus : le projet auxiliaire de la préparation est un workspace à
  lui, et un projet dont un workspace au-dessus prendrait la copie dans le cache comme membre
  reçoit 501.
- `[patch]` et `[replace]` sont trouvés par les en-têtes des tables et les clés du `Cargo.toml`,
  sous toutes les graphies, et non par une recherche du mot : une dépendance qui s'appelle elle-même
  `patch`, `replace` ou `lints` tourne. Un `Cargo.toml` dont Rusterpret ne peut pas suivre la forme
  est refusé.
- Un crate lit `PATH` et `RUST_RECURSION_COUNT` tels que les donne le cargo de la toolchain épinglée
  lancé par son chemin, ce qui est la mesure depuis la 0.1.47 et comparé ainsi, et non comme le fait
  `cargo run` par le proxy de rustup, qui place `$CARGO_HOME/bin` devant `PATH` et compte un de
  plus. Un crate d'un registre lit `RUST_TARGET_PATH` comme un dossier vide de Rusterpret là où
  `cargo run` ne lit rien, parce que le compilateur lit lui-même ce même nom pour chercher la
  description d'une cible, et sans lui chercherait dans la copie du projet ; une bibliothèque locale
  le lit comme nativement, exécutée sous Linux. Linux et macOS de même ; la comparaison de tout
  l'environnement avec `cargo run` ne tourne que sous Linux, parce qu'elle lit `/proc`.
- Un projet dont le `Cargo.toml` nomme son workspace avec `package.workspace` reçoit un 501, « a
  project that belongs to a workspace named so is not supported yet », aussi là où il tourne en
  natif.
- Sur macOS, du Rust compilé en natif dans le profil release répond pour `sin` et `cos` d'une même
  valeur jusqu'à 1 ULP d'écart avec les mêmes fonctions demandées seules, parce que le compilateur
  les réunit en `__sincos_stret` d'Apple. Rusterpret répond comme la compilation de débogage et
  comme les fonctions demandées seules.
- `panic = "abort"` dans un profil reçoit un 501. La page prend `overflow-checks` et
  `debug-assertions` du profil de son paquet, comme une bibliothèque locale.
- L'installation nécessite le gestionnaire de toolchains de Rust, 1.0 à 1.5 GB pour la toolchain
  épinglée, et 15 secondes au premier démarrage.
- Chaque version prépare sa propre bibliothèque standard. Après une mise à jour, le dossier de
  l'ancienne version reste dans le dossier de cache jusqu'à ce que vous le supprimiez.
- Le serveur garde environ 1.3 MiB de mémoire pour chaque page préparée (3 MiB jusqu'à la 0.1.26).
  Chacun de ses processus d'analyse, quatre au plus, occupe 30 MiB avant sa première préparation
  et 98 à 140 MiB ensuite.
- Le serveur n'envoie aucun signal à ses processus d'analyse quand il se termine. Chacun d'eux se
  termine quand il lit la fin de son tube. Depuis la 0.1.49, le serveur remet son numéro de
  processus à chacun d'eux, et celui qui démarre quand son serveur a déjà disparu se termine avant
  de prendre sa graine : 0.015 s après son démarrage en médiane de 11 démarrages avec le build de
  release, là où la 0.1.48 prenait 0.021 s, et 0.014 s au lieu de 0.627 s avec le build de
  développement, qui lit ses 98.8 MB une fois à son démarrage (une exécution sous Linux sous une
  autre charge ; un ordre de grandeur, pas une mesure de la version). Ce qui reste : un processus
  dont le serveur meurt pendant qu'il prend sa graine ne se termine qu'après, et un processus qu'un
  serveur vivant a démarré a besoin du temps de son démarrage avant de voir que son serveur a
  disparu ; rien ne raccourcit le temps dont le système a besoin pour charger le programme. Sous 700
  boucles qui ne font que calculer, à une charge de 230 à 725, un tel processus a disparu 36.41 s
  après son serveur dans une exécution sur 7 avec le build de développement, et aucun ne restait au
  bout de 0.56 à 1.70 s dans les 6 autres. Pas exécuté sous macOS.

## Licence

Rusterpret est distribué sous l'une ou l'autre des licences suivantes

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

à votre choix.

Sauf mention contraire explicite de votre part, toute contribution que vous soumettez
intentionnellement pour inclusion dans Rusterpret, au sens de la licence Apache-2.0, est placée sous la
double licence ci-dessus, sans conditions ni clauses supplémentaires.
