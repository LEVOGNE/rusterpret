# Journal des modifications

[English](../../CHANGELOG.md) · [Deutsch](../de/CHANGELOG.md) · [Español](../es/CHANGELOG.md) · **Français** · [Türkçe](../tr/CHANGELOG.md) · [العربية](../ar/CHANGELOG.md)

La mémoire du développement de Rusterpret. Elle consigne ce que contient chaque version, mais aussi
pourquoi elle est construite ainsi : les décisions et leurs raisons, les mesures de sécurité, les
erreurs commises en chemin et les leçons qui en ont été tirées. La version la plus récente d'abord.
Les dates sont au format `YYYY-MM-DD`.

Les mesures ont leur place dans [`BENCHMARKS.md`](BENCHMARKS.md).

---

## Prochaine version (non publiée)

### Un logo

Rusterpret a un logo : une couronne dentée rouge autour de la lettre R, avec une invite de terminal à
l'intérieur de la lettre. Le fichier est `docs/logo.png`, 512 × 512 pixels sur fond transparent, et il
figure en tête du README dans les six langues. GitHub l'affiche depuis le dépôt. crates.io n'a pas de
logo propre à un crate : il affiche le README d'une version publiée et charge l'image depuis le
dépôt. La page de la 0.0.2 est figée, le logo y apparaît donc avec la prochaine version publiée.

---

## 0.0.2 (2026-11-28)

La 0.0.2 rend le chemin de la 0.0.1 correct et fiable. Elle corrige une réponse fausse, permet de
préparer les pages indépendamment les unes des autres et déplace le compilateur dans un processus à
part, de sorte qu'un compilateur défaillant ne met plus fin au serveur. La partie prise en charge du
langage est la même que dans la 0.0.1. Le travail sur le langage lui-même est la prochaine version.

La 0.0.2 a été développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). La 0.0.1
n'avait tourné que sur un seul Mac, et la 0.0.2 n'a pas encore tourné sur un Mac.

### Une paire d'un nombre et d'un indicateur a une seule représentation

Une relecture de la 0.0.1 a formulé un soupçon précis : l'interpréteur pourrait confondre un tuple
ordinaire de type `(i32, bool)` avec le résultat interne d'un calcul vérifié. Le soupçon était fondé.
Ce programme est du Rust valide et renvoie `21` pour `x = 21` lorsqu'il est compilé nativement :

```rust
fn wert(paar: (i32, bool)) -> i32 {
    paar.0
}

pub fn run(x: i32) -> i32 {
    wert((x, true))
}
```

Rusterpret 0.0.1 répondait à `/?x=21` par un HTTP 500 :

```console
$ curl 'http://127.0.0.1:8787/?x=21'
rusterpret: runtime error in `wert`: internal interpreter error: result read from a non-checked local
```

**Cause.** Dans le MIR, un `+`, un `-` ou un `*` vérifié a le type `(i32, bool)` : le résultat et
l'indicateur de dépassement. L'interpréteur gardait une telle valeur sous une forme compacte qui lui
était propre, et tout autre tuple comme un groupe sur son tas. La traduction décidait à partir du seul
type comment un champ est lu, si bien que `paar.0` sur un `(i32, bool)` attendait toujours la forme
compacte, alors que `(x, true)` avait construit un groupe. Un type avait deux représentations, et le
lecteur n'en connaissait qu'une.

**Correctif.** Le type décide de la représentation, et rien d'autre. Tout `(i32, bool)` est la paire
compacte, qu'il soit produit par un calcul ou par une expression de tuple ordinaire. Les noms dans le
code suivent : la valeur est un `Pair`, ses champs sont lus comme `Number` et `Flag`.

**Test.** Le programme ci-dessus est `tests/programs/pair.rs`, inchangé, compilé nativement et
interprété. Trois autres programmes couvrent le second champ avec `true`, `false` et un indicateur
calculé qui traverse une frontière de fonction, un vrai `x + 1` vérifié à côté d'une paire ordinaire
(il déborde à `i32::MAX` en natif comme dans Rusterpret), et des paires en variable locale, en copie,
en valeur de retour, derrière une référence et imbriquées dans un autre tuple. Le test échouait avant
le correctif et réussit après. Aucun test de la 0.0.1 ne contenait de tuple de type `(i32, bool)`.

### Les pages ne s'attendent plus les unes les autres

Dans la 0.0.1, un seul verrou protégeait tout le cache, et il était tenu pendant que le compilateur
analysait un fichier. Pendant l'analyse de `a.rs`, une requête pour `b.rs`, déjà préparé, devait
attendre.

- **Chaque page a son propre emplacement.** Le verrou du cache entier n'est tenu que pour trouver
  l'emplacement. Le verrou d'un emplacement n'est tenu que pour lire le fichier et le comparer. Aucun
  verrou n'est tenu pendant l'analyse.
- **Les requêtes portant sur le même nouveau contenu partagent une seule préparation.** Une requête
  qui trouve son contenu déjà en cours de préparation attend cette préparation et en reçoit le
  résultat. Une telle réponse porte `X-Rusterpret-Prepared: shared`, et le journal nomme la version que
  la requête attend.
- **Un résultat plus ancien ne remplace jamais un plus récent.** Chaque préparation reçoit son numéro
  au moment où le fichier est lu, sous le verrou de sa page. Une préparation terminée n'est conservée
  que si son numéro est supérieur à celui de la préparation conservée. Une préparation plus ancienne
  qui se termine tard répond encore aux requêtes qui l'attendent, et ne change rien d'autre.

**Comment c'est testé.** Un temps d'attente fixe ne prouverait rien, les tests arrêtent donc l'analyse
à un point exact. Lorsque la variable d'environnement `RUSTERPRET_GATE` contient une adresse, chaque
analyse s'y connecte après la vérification des types, dit quelle page elle analyse et attend la
réponse. Le test est l'autre extrémité : il sait que `a.rs` se trouve dans le compilateur, envoie de
vraies requêtes à `b.rs`, à un fichier statique, à une page manquante et à une troisième page qui a
besoin de sa propre analyse, et seulement ensuite laisse `a.rs` continuer. Le test d'ordre retient une
préparation plus ancienne, laisse une plus récente se terminer et libère la plus ancienne en dernier.
Sans la comparaison des numéros, ce test échoue, ce qui a été essayé une fois. La barrière existe pour
les tests et ne fait rien lorsque la variable n'est pas définie.

### Le compilateur s'exécute dans un processus à part

La 0.0.1 exécutait le compilateur dans le processus du serveur et interceptait ses paniques avec
`catch_unwind`. Cela n'intercepte que les paniques qui déroulent la pile. Un arrêt brutal, un
débordement de pile, une allocation échouée ou un signal auraient mis fin au serveur entier.

L'analyse s'exécute désormais dans un processus séparé, à longue durée de vie : le même programme,
lancé par le serveur avec `--worker`. Le serveur envoie le nom et le contenu d'un fichier et reçoit
soit le programme traduit, soit un rapport. Un processus d'analyse est lancé en même temps que le
serveur, d'autres le sont lorsque plusieurs pages sont analysées en même temps, quatre au plus.
L'interpréteur reste dans le processus du serveur, une requête pour une page préparée ne touche donc
jamais le processus d'analyse.

Ce qui est prouvé par des tests, chacun avec de vraies requêtes :

| Ce qui se passe pendant l'analyse | Réponse à la requête en attente | Ensuite |
| --- | --- | --- |
| Le compilateur signale une erreur dans le fichier | 500 avec le diagnostic, `X-Rusterpret-Error: diagnostic` | la réponse est conservée jusqu'à ce que le fichier change |
| Le fichier est du Rust valide hors de la partie prise en charge | 501 avec position et construction, `X-Rusterpret-Error: unsupported` | la réponse est conservée jusqu'à ce que le fichier change |
| Le compilateur panique et déroule la pile | 503, `X-Rusterpret-Error: compiler` | ce processus est retiré, la requête suivante en lance un nouveau et est servie |
| Le processus d'analyse s'arrête brutalement dans le compilateur (`abort`, signal 6) | 503 avec le statut de sortie, `X-Rusterpret-Error: compiler` | la requête suivante lance un nouveau processus et est servie |
| Le processus d'analyse est tué de l'extérieur (signal 9) | 503 avec le statut de sortie, `X-Rusterpret-Error: compiler` | la requête suivante lance un nouveau processus et est servie |
| Le processus d'analyse meurt alors qu'il est inactif | au plus une requête reçoit le 503 | la requête suivante est servie |
| Le programme échoue pendant son exécution (dépassement de capacité, une limite) | 500 avec fonction et cause, `X-Rusterpret-Error: runtime` | rien à réparer, le programme préparé est conservé |

Les pages préparées continuent de répondre pendant tout cela. Un échec du processus du compilateur
n'est pas conservé : le même contenu est analysé de nouveau par la requête suivante, parce que l'échec
n'avait peut-être rien à voir avec le fichier.

**Non garanti.** Une analyse qui ne se termine jamais n'est pas arrêtée. La requête qui l'a lancée
attend, de même que les requêtes portant sur le même contenu. Les autres pages sont servies. Une
défaillance dans l'interpréteur lui-même mettrait fin au thread de cette seule requête, sans réponse.
Les limites de pas, de profondeur d'appel et de mémoire existent pour qu'un programme ne puisse pas
provoquer cela.

**Le coût, mesuré.** Sur la machine de test Linux, la première requête après une modification du
programme de 7 lignes prenait 6.1 à 6.3 ms (médiane sur 300, trois exécutions) avec le compilateur
dans le serveur, et 4.7 à 4.9 ms avec le processus séparé. Envoyer le fichier et recevoir le programme
coûte moins que ce que fait gagner l'analyse sur un thread qui reste, au lieu d'un nouveau thread pour
chaque connexion. La toute première requête après le démarrage du serveur est devenue plus lente,
13.2 à 14.0 ms au lieu de 8.4 à 8.6 ms, parce que le processus d'analyse est encore en train de charger
la bibliothèque du compilateur à ce moment-là. Tous les chiffres sont dans
[`BENCHMARKS.md`](BENCHMARKS.md).

### L'installeur sous Linux

La 0.0.1 n'avait été installée que sur un Mac, et l'installeur savait une chose du système : sous
macOS, il s'arrête avant tout téléchargement lorsque les Command Line Tools de Xcode manquent, parce
que sans eux rien ne peut être lié. Sous Linux, le même problème porte un autre nom. Rust fait
l'édition de liens avec le compilateur C `cc`, et un système fraîchement installé n'en a pas toujours
un. La compilation échouerait alors après le téléchargement de la toolchain. L'installeur vérifie
désormais d'abord la présence de `cc` sous Linux et nomme le paquet à installer. La toolchain occupe
1.4 GB sous Linux et 1.0 GB sous macOS, et l'installeur comme le README le disent.

### Vérification de la 0.0.2

- 29 tests dans `tests/acceptance.rs`, tous sous Linux. 28 d'entre eux s'exécutent sur le vrai serveur,
  en vrai HTTP, un maintient en phase les six langues et l'installeur. Six tests sont nouveaux : des
  paires comparées avec le Rust natif, une page préparée qui répond pendant qu'une autre page est dans
  le compilateur, une seule préparation partagée par plusieurs requêtes, une préparation plus ancienne
  qui se termine après une plus récente, les trois façons dont un processus d'analyse peut échouer, et
  un processus d'analyse tué alors qu'il est inactif.
- Les trois types d'échec qui sont conservés ou reçoivent une réponse immédiate (`diagnostic`,
  `unsupported`, `runtime`) sont vérifiés par leur en-tête dans les tests qui existaient déjà pour eux.
- `uv run --no-project testctl.py full` a réussi sur le code final : formatage, lint, les tests,
  l'exécution aléatoire approfondie avec une nouvelle graine (20,000 tours chacun pour la comparaison
  avec le Rust natif et pour les requêtes aléatoires, rien trouvé dans ce budget) et `cargo package`.
- Le benchmark a été exécuté trois fois sur le code final. Chaque chiffre que les documents citent
  pour la 0.0.2 vient de ces exécutions.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur la
  machine Linux, avec la crate empaquetée installée hors de la copie de travail. Une ligne n'a pas été
  répétée : l'ouverture d'une page dans un navigateur. Le navigateur de cette machine n'a pas le droit
  d'ouvrir des adresses locales.
- Non exécuté : quoi que ce soit sous macOS, et quoi que ce soit sous Windows.

### Publication de la 0.0.2

Publié le 2026-11-28 après l'accord du propriétaire : le commit `c424a05` avec l'étiquette `v0.0.2` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.0.2 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un nouvel utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.0.2 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 2.9 secondes, la compilation 2.4 secondes. La commande installée a servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/site/` : la page d'accueil avec `21 doubled is 42.`, et `42` pour `/double?x=21`.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain (1.4 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.0.2. 21 secondes au total, 2.5 secondes pour la compilation. L'installeur de rustup a signalé que le répertoire personnel n'était pas celui de l'utilisateur, ce qui est exactement ce que fait la simulation, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Avant la publication, l'installeur a aussi été exécuté sans compilateur C dans son chemin. Il s'est arrêté avant tout téléchargement et a nommé le paquet à installer.
- Un clone neuf du dépôt a passé `cargo test` avec 29 tests.

Rien n'a été remplacé sur la machine. La même vérification sur un Mac reste à faire.

### Limites connues de la 0.0.2

- Le langage est celui de la 0.0.1. Tout ce qui figure dans les « Limites connues » de la 0.0.1, plus
  bas, reste valable.
- Une analyse qui ne se termine jamais n'est pas arrêtée.
- Chaque processus d'analyse garde le compilateur en mémoire. Un relevé montrait 198 MiB pour un
  processus, et il peut en exister jusqu'à quatre. La croissance éventuelle d'un processus au fil de
  nombreuses préparations n'est pas mesurée.
- Une page dont le `run` attend `x` cite l'exemple `/?x=7` quand `x` manque, même lorsque la page a
  une autre adresse, comme `/double`.

### Erreurs de la 0.0.2 et leurs enseignements

- **Un type, deux représentations.** L'erreur de la paire ci-dessus venait d'une optimisation : une
  valeur compacte pour le résultat de l'arithmétique vérifiée, à côté du tuple général. Règle : la
  représentation d'une valeur découle de son seul type. Là où deux représentations d'un même type
  semblent utiles, il faut montrer par un test que chaque endroit qui lit la valeur accepte les deux.
- **Un test a attendu une analyse qui n'a jamais démarré.** La première version
  du test d'un processus du compilateur défaillant restaurait le même contenu de fichier entre ses
  tours. Le serveur réutilisait à juste titre le résultat conservé, aucune analyse ne démarrait, et le
  test en attendait une. Règle : un test qui a besoin d'une préparation fraîche doit changer le
  contenu, parce que le cache fonctionne par contenu.
- **Une commande qui termine des processus d'après leur ligne de commande a terminé le shell qui
  l'exécutait.** Pendant la vérification de la publication, un serveur resté en marche devait être
  arrêté avec `pkill -f` et une partie de son chemin. Le shell qui exécutait la commande portait le
  même texte dans sa propre ligne de commande et a été terminé lui aussi. Règle : terminer un
  processus par son numéro, connu dès l'instant où il a été lancé.
- **Une commande en arrière-plan a masqué le processus qu'elle avait lancé.** La vérification de
  `hello.rs` lançait le serveur à la fin d'une chaîne de commandes reliées par `&&` et mettait toute la
  chaîne en arrière-plan. Le numéro renvoyé par le shell appartenait à la chaîne, pas au serveur. Le
  serveur est resté en vie sur son port, la vérification suivante n'a pas pu ouvrir le port, et ses
  requêtes ont reçu les réponses de l'ancien serveur avec l'ancien fichier. Les réponses avaient l'air
  plausibles et étaient fausses. Règle : mettre le serveur seul en arrière-plan, et faire lire à
  chaque vérification la première ligne du journal du serveur pour voir quel fichier il sert.

## 0.0.1 (2026-11-28)

Le premier chemin complet : un vrai fichier `.rs` passe par le front-end du compilateur Rust, devient
du MIR, est traduit en instructions propres à Rusterpret, est exécuté par l'interpréteur de Rusterpret et
répond en HTTP. Le fichier peut être modifié pendant que le serveur tourne. Un dossier de tels fichiers
forme un petit site web : des pages écrites en Rust qui répondent en HTML, à côté de fichiers
ordinaires.

Le nom réunit Rust et interpréter. Avant le choix, crates.io et GitHub ont été vérifiés : `rusti`,
`irust` et `rustint` sont pris, `rusterpret` était libre sur les deux.

### Pages et sites

- `rusterpret serve <folder>` sert un dossier comme site web. Chaque fichier `.rs` est une page : `/`
  est `index.rs`, `/about` est `about.rs`, `/blog/` est `blog/index.rs`. Là où il n'y a pas de fichier
  `.rs`, c'est le fichier `.html` du même nom qui répond. Tout autre fichier est livré tel quel, avec
  un type de contenu qui suit son extension. Sans cible, c'est le dossier courant qui est servi, et le
  mot `serve` peut être omis.
- `run` peut renvoyer `String` ou `&str`. Le texte est envoyé en `text/html; charset=utf-8`, si bien
  qu'une page écrite en Rust répond en HTML. Un `i32` est toujours envoyé en texte brut.
- Le langage pris en charge s'est enrichi du texte et de ce dont les pages ont besoin : `&str` et
  `String`, `String::new`, `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` sur
  `i32`, `bool` et du texte, `+ &str`, `==` et `!=` sur du texte, `format!` avec `{}`, des arguments
  nommés (`{x}`) et numérotés (`{0}`) et `{{ }}`, les tuples, les références à des variables locales et
  `*`.
- Chaque page est préparée et mise en cache séparément. La modification d'une page laisse les autres
  intactes.
- `examples/site/` est un petit site : une page d'accueil en Rust construite avec `format!`, une page
  qui renvoie un nombre, une page HTML statique, une icône et un manifeste web.

**L'adresse nomme la page, pas le fichier.** `/about`, pas `/about.rs`. Un fichier `.rs` n'est jamais
livré comme fichier, sous aucune graphie (`.RS`, `.r%73`), si bien que la source d'une page ne peut pas
être lue à travers le serveur. Le 404 pour `/about.rs` indique la bonne adresse.

**Un programme l'emporte sur un fichier HTML du même nom.** Les deux coexistent un temps lorsqu'une
page statique devient une page Rust. La réponse porte alors `X-Rusterpret-Hidden` avec le fichier
masqué, et le journal indique quel fichier a la priorité, si bien que le masquage est visible.

**Seul ce qui se trouve visiblement dans le dossier est livré.** Chaque chemin est décodé, résolu avec
`canonicalize` et doit toujours se trouver dans le dossier. Les noms qui commencent par un point
(`.env`, `.git`) sont refusés à tous les niveaux, tout comme les barres obliques inverses et les octets
NUL. Un lien symbolique qui mène hors du dossier ou vers un fichier `.rs` n'est pas suivi.

**Une adresse de dossier sans barre oblique est redirigée.** `/blog` répond 301 vers `/blog/`, en
conservant la chaîne de requête, afin que les liens relatifs dans `blog/index.html` restent dans le
dossier.

**Les fichiers sont transmis en flux.** Un fichier est envoyé depuis son descripteur ouvert avec sa
longueur et n'est pas lu en mémoire au préalable. Un test envoie un fichier de 24 MiB.

**Le HTML reçoit sa propre politique de sécurité du contenu.** Le texte d'une page et les fichiers
`.html` sont envoyés avec `default-src 'self'; frame-ancestors 'none'` : une page peut charger des
styles, des scripts et des images depuis le même serveur et rien d'autre, et aucun autre site ne peut
l'intégrer dans un cadre. Toute autre réponse garde `default-src 'none'`.

**`format!` est lu dans le modèle propre au compilateur.** Au commit épinglé, `format!` devient un
appel de `Arguments::new` avec un modèle encodé en octets : des morceaux de texte littéral avec leur
longueur (un octet jusqu'à 127, deux octets au-delà), des marqueurs pour l'argument suivant et pour un
argument par numéro, et un octet de fin. Rusterpret décode ce modèle une seule fois pendant la
préparation du fichier et le remplit à l'exécution. Tout le reste (`{:?}`, `{:x}`, largeur, précision,
alignement) est signalé avec sa position.

**Le texte a une limite de mémoire.** Le texte et les tuples d'une requête sont décomptés sur 64 MiB,
plus un coût fixe par morceau. Une page qui double un texte dans une boucle sans fin se termine par
`memory limit of 64 MiB for text and tuples exceeded`, et le serveur reste disponible.

### Installation en une seule commande

Le README demandait deux commandes : l'installeur de Rust, puis celui de Rusterpret. Le propriétaire a demandé une seule ligne. `install.sh` fait désormais les deux :

- Si `rustup` manque, le script lance sans questions l'installeur officiel de rustup.rs : `sh -s -- -y --default-toolchain none`. Sans toolchain par défaut, seule la nightly fixée est téléchargée, pas une stable en plus. rustup ajoute `~/.cargo/bin` au PATH des nouveaux terminaux, comme toujours. Le profil par défaut de rustup n'est pas modifié.
- Sous macOS, le script vérifie d'abord `xcode-select -p`. Tout programme Rust a besoin de l'éditeur de liens du système, fourni par les Command Line Tools. Sans elles, `cargo install` n'échouerait qu'après le téléchargement de 1 GB. Désormais le script s'arrête aussitôt et indique `xcode-select --install`.
- Si rustup reste introuvable après son installeur (sans réseau, par exemple), le script s'arrête avec un message clair au lieu d'échouer plus tard sur `rustup: not found`.
- Le README commence par une seule commande. Les deux commandes à saisir soi-même restent, et l'éditeur de liens du système figure dans les prérequis.

Vérifié avant la publication :

- Sans les Command Line Tools (simulé par un `xcode-select` qui échoue) : le script s'est arrêté avec le code de sortie 1 avant tout téléchargement et n'a créé aucun fichier.
- Sans Rust, dans un répertoire personnel vide : rustup s'est installé, puis la toolchain épinglée (1.0 GB), et a fait de cette toolchain celle par défaut, comme le fait rustup quand aucune n'est définie. Le README le dit, avec `rustup default stable` pour le changer. Une phrase sur ce qu'un installeur laisse derrière lui n'est écrite qu'après avoir lancé l'installeur dans un répertoire personnel vide.

L'exécution de la version publiée depuis crates.io est consignée sous « Publication ».

### Ce que fait la 0.0.1

- `rusterpret serve <folder>` sert un dossier comme site web, `rusterpret serve <file.rs>` sert un
  seul fichier source Rust, les deux sur `127.0.0.1`, port `8787` par défaut. `--port 0` laisse le
  système choisir un port libre.
- Avec un seul fichier, `GET /` appelle `pub fn run()` de ce fichier. Avec un dossier, c'est l'adresse
  qui choisit la page. Un `i32` renvoyé est envoyé en texte brut, un texte renvoyé en HTML.
- Si le point d'entrée est `pub fn run(x: i32)`, la valeur vient de l'adresse : `GET /?x=7`. Avec un
  seul fichier, `/run` est un second nom pour `/`.
- L'analyse syntaxique, la vérification des types et la vérification des emprunts sont faites par le
  vrai front-end du compilateur, dans le même processus, via `rustc_driver`. Les diagnostics du
  compilateur sont renvoyés tels quels.
- Langage pris en charge : fonctions (y compris imbriquées et récursives), `i32`, `bool`, littéraux,
  éléments `const`, variables locales avec `mut` et masquage, `+`, `-`, `*`, les six comparaisons,
  `&&`, `||`, `if`/`else`, `return` anticipé, appels directs à des fonctions non génériques du même
  fichier, et pour les pages le texte, les tuples, les références et `format!` (voir « Pages et
  sites »).
- Fonctionnent aussi et sont testés, parce qu'ils produisent les mêmes opérations MIR : `while`,
  `loop` avec `break`, `match` sur `i32` et `bool`, fonctions sans valeur de retour.
- Un dépassement de capacité `i32` est une erreur d'exécution qui nomme la fonction, l'opération et
  les deux opérandes.
- Le Rust valide hors de cette partie est signalé avec ligne, colonne et construction (HTTP 501) au
  lieu d'être exécuté de travers.
- Le contenu d'un fichier de page est comparé à chaque requête. Seul un contenu nouveau est préparé.
  Les instructions préparées sont réutilisées pour toutes les requêtes suivantes. Les échecs sont
  mémorisés de la même façon.
- Chaque requête est limitée à 10,000,000 pas d'interprétation, 1,000 appels imbriqués et 64 MiB de
  texte et de tuples.
- Les en-têtes de réponse `X-Rusterpret-Version`, `X-Rusterpret-Prepared` (`fresh` ou `reused`),
  `X-Rusterpret-Steps` et `X-Rusterpret-Hidden` montrent ce qui s'est passé.
- `install.sh` installe la toolchain épinglée et la commande `rusterpret` en une ligne.
- Le README, le journal des modifications et les benchmarks existent en six langues : anglais,
  allemand, espagnol, français, turc et arabe.
- Distribué sous licence `MIT OR Apache-2.0`.

### Recette

Tous les points ont été démontrés par de vrais appels HTTP adressés au build release lancé par
`cargo run --release -- serve ./examples/calculator.rs`. Le processus du serveur est resté le même du
premier au dernier appel. À ce moment-là, l'exemple prenait sa valeur dans l'adresse (`run(x: i32)`,
`x * 2`) et était appelé par `/run?x=`. Ce programme est conservé sous `tests/programs/doubled.rs`.

| Étape | Requête | Réponse |
| --- | --- | --- |
| Fichier d'origine, `x * 2` | `/run?x=7` | `14` |
| | `/run?x=-1` | `0` |
| Fichier modifié en `x * 3` pendant que le serveur tourne | `/run?x=7` | `21`, version 2, `fresh` |
| | `/run?x=8` | `24`, version 2, `reused` |
| Fichier modifié en `x * true` | `/run?x=7` | HTTP 500 avec `error[E0277]: cannot multiply i32 by bool`, version 3 |
| Fichier corrigé en `x * 2` | `/run?x=7` | `14`, version 4, sans redémarrage |
| `x` invalide | `/run?x=abc`, `/run?x=2147483648`, `/run?` | HTTP 400 à chaque fois |

Le journal du serveur de cette session montre une préparation par contenu de fichier : version 1 en
6 ms, version 2 en 3 ms, version 3 (rejetée) en 8 ms, version 4 en 3 ms.

### Première utilisation dans un navigateur, et ce qu'elle a changé

La première personne à utiliser Rusterpret dans un navigateur a modifié l'exemple en `x * 4` et a obtenu
`32` pour `x=8`. Deux choses ont découlé de cette session.

**L'adresse est devenue `/` et la valeur est passée dans le fichier.** Taper `/run?x=...` n'est pas le
rythme que vise Rusterpret. L'exemple s'écrit désormais `pub fn run() -> i32` avec `let x = 8;` à
l'intérieur, et l'adresse est le simple `http://127.0.0.1:8787/`. Démontré par de vrais appels :

| Étape | Requête | Réponse |
| --- | --- | --- |
| Exemple tel que livré (`let x = 8;`, `x * 4`) | `/` | `32` |
| `let x = 8;` remplacé par `let x = 9;` | `/` | `36` |
| Point d'entrée changé en `run(x: i32)` | `/?x=7`, `/?x=-1` | `28`, `0` |
| | `/` | HTTP 400, `Parameter x is missing: run takes x: i32` |
| | `/?x=2000000000` | HTTP 500, `i32 overflow: 2000000000 * 4 does not fit in i32` |
| | `/run?x=7` | `28` |

**Les connexions inutilisées du navigateur étaient traitées comme des requêtes cassées.** Voir
« Erreurs » plus bas.

L'exemple a ensuite été remis à `x * 2`, de sorte que le `examples/calculator.rs` livré répond `16`, et
`18` avec `let x = 9;`.

### Décisions avant la publication

**L'installation doit être aussi simple que pour les langages de script.** Rusterpret a besoin d'une
toolchain nightly précise avec deux composants supplémentaires, et personne ne devrait avoir à le
savoir. `install.sh` s'en charge en une ligne : il installe cette toolchain à côté du Rust déjà
présent, quel qu'il soit, et compile la commande. Le README commence par l'installation et une
première page, pas par les rouages internes. Il reste un prérequis, annoncé franchement : `rustup`,
l'installeur propre à Rust, et environ 1 GB pour la toolchain. Une version qui ne demanderait aucun
Rust sur la machine devrait embarquer elle-même les bibliothèques du compilateur. Cela ne fait pas
partie de la 0.0.1.

**L'installeur nomme sa version et sa toolchain.** `install.sh` installe `rusterpret@0.0.1` avec
`nightly-2026-11-14`, pas « la plus récente ». Une version plus récente de la crate peut exiger une
toolchain plus récente, et les deux ne doivent jamais diverger. Un test compare les deux valeurs avec
`Cargo.toml` et `rust-toolchain.toml`.

**Six langues, maintenues en phase par un test.** Les documents publics sont rédigés en anglais et
tenus à jour en allemand, espagnol, français, turc et arabe sous `docs/<language>/`. Les traductions
deviennent obsolètes sans bruit, un test compare donc chaque traduction avec l'original anglais : les
mêmes blocs de code à l'octet près, les mêmes titres par niveau et en nombre, le même nombre de lignes
de tableau. Une modification dans une langue fait échouer le test tant que les autres n'ont pas suivi.
Les messages du programme restent en anglais dans la 0.0.1, tout comme les diagnostics du compilateur.

**Un seul document en anglais pour tous ceux qui veulent tester ou contribuer.** Les notes de travail
du premier jour (notes de projet, plan de test, liste de tâches, leçons) sont devenues
`CONTRIBUTING.md`. Les erreurs et leurs règles restent dans ce journal des modifications. Rien n'est
conservé uniquement sur la machine de l'auteur : le dépôt et le dossier de travail ne font qu'un.

**Double licence `MIT OR Apache-2.0`.** C'est la licence de Rust lui-même et de la majeure partie de
son écosystème. Les utilisateurs choisissent : MIT est courte et compatible avec presque tout,
Apache-2.0 ajoute une concession de brevets explicite.

**Des noms anglais dans l'exemple.** Le dossier de l'exemple, son fichier et sa fonction s'appelaient `beispiele/rechner.rs` et `doppelt` le premier jour et ont été renommés en `examples/calculator.rs` et `double` avant la publication. Les commandes et les sorties de ce journal des modifications montrent les nouveaux noms. Cargo traiterait les fichiers de `examples/` comme des programmes à part entière, c'est pourquoi `autoexamples = false` est défini.

### Décisions d'architecture

**Le front-end du compilateur est lié, pas appelé.** Rusterpret est un programme `rustc_private`. Il
appelle `rustc_driver::compiler_entrypoint` avec ses propres `Callbacks`, laisse le compilateur
tourner jusqu'à la fin de l'analyse, puis l'arrête (`Compilation::Stop`). Pas de génération de code,
pas d'éditeur de liens, pas de fichiers de sortie. C'est ce qui fait qu'une préparation coûte 2 à 4 ms
au lieu des secondes que prend une compilation.

**Le MIR après vérification des emprunts, sans optimisations.** Rusterpret lit `optimized_mir` avec
`-Zmir-opt-level=0`. Ce MIR a passé la vérification des types et celle des emprunts, et reste une
image directe du code source : l'interpréteur effectue donc lui-même chaque opération et rien n'est
précalculé par le compilateur. `-Coverflow-checks=on` est imposé, l'arithmétique a donc la sémantique
d'un build debug, quelle que soit la façon dont Rusterpret lui-même a été compilé.

**Une petite représentation propre.** Le MIR est traduit une seule fois en `Program`, `Function`,
`Block`, `Assign`, `Rvalue`, `Terminator` et `Operand`. Cette représentation n'a ni durées de vie ni
référence vers le compilateur, elle survit donc à la session du compilateur et est partagée entre les
requêtes. Elle connaît exactement ce que la 0.0.1 prend en charge : `Use`, arithmétique vérifiée,
comparaison, tuples, emprunts de variables locales, `Goto`, `Switch`, `Call`, `Assert`, `Return`,
`Unreachable`. Un appel va soit vers une fonction du même fichier, soit vers l'une d'un ensemble fixe
de fonctions de bibliothèque pour le texte et le formatage. Les textes littéraux et les modèles de
`format!` sont conservés dans des tables du programme, le texte créé à l'exécution vit dans la machine
de la requête.

**L'arithmétique vérifiée suit le MIR à la lettre.** Le compilateur transforme `x * 2` en une
multiplication qui produit une paire formée du résultat et d'un indicateur de dépassement, suivie
d'une assertion sur cet indicateur. Rusterpret conserve cette forme : `Value::Checked(i32, bool)`, des
opérandes qui lisent le résultat ou l'indicateur, et un terminateur `Assert` qui porte l'opération et
les deux opérandes pour le message d'erreur. L'erreur d'exécution est donc levée à l'endroit même où
le Rust natif paniquerait.

**L'interpréteur a une pile d'appels explicite.** Un `Frame` par appel, avec la fonction, le bloc
courant, la base de ses variables locales et l'emplacement où l'appelant attend le résultat. Toutes
les variables locales de tous les cadres vivent dans un seul vecteur. Un appel l'étend et un retour le
tronque, un appel n'alloue donc que lorsque le vecteur doit grandir. L'interpréteur ne fait jamais de
récursion sur la pile de l'hôte, une récursion profonde dans le code utilisateur ne peut donc pas
faire déborder la pile du serveur.

**Les limites sont comptées par bloc de base.** Un pas est une affectation ou un terminateur. Le
compteur est augmenté une fois par bloc du nombre de ses affectations plus un, et comparé une fois. La
limite de profondeur est vérifiée à l'empilement d'un cadre.

**La détection des changements compare le contenu, pas les horodatages.** Chaque requête lit le
fichier et compare le texte avec le texte préparé. Les horodatages peuvent être identiques pour des
contenus différents et différents pour des contenus identiques. Le fichier est petit et le lire coûte
bien moins qu'une requête.

**Le compilateur reçoit exactement le texte qui a été comparé.** Un `FileLoader` sur mesure remet au
compilateur l'instantané lu pour la comparaison. Sinon, le fichier pourrait changer entre la
comparaison et la compilation, et le cache contiendrait des instructions qui ne correspondent pas au
texte mémorisé.

**Un seul fichier source par page est imposé, pas supposé.** Le même chargeur refuse tout autre
fichier. `mod other;` et `include!` échouent donc avec le message
`rusterpret 0.0.1 reads exactly one source file`. Sans cela, un second fichier pourrait changer sans que
le serveur s'en aperçoive.

**Un emplacement de cache par fichier de page, et les échecs sont mis en cache eux aussi.** `Workshop`
garde le dernier contenu préparé de chaque fichier de page derrière un seul mutex. Un fichier qui ne
compile pas ou qui n'est pas pris en charge est stocké comme un programme, un fichier cassé n'est donc
pas analysé de nouveau à chaque rechargement. Le mutex est tenu pendant la préparation, des requêtes
parallèles portant sur un nouveau contenu ne le préparent donc qu'une fois. Les requêtes interprètent
hors du verrou.

**Le Rust non pris en charge est détecté pendant la traduction.** Chaque instruction MIR, valeur,
opérande, terminateur et type de variable locale que Rusterpret ne connaît pas produit un constat
assorti d'une position dans le code source. Chaque constat a un poids. Une division produit des
vérifications auxiliaires à la même position, qui apparaîtraient sinon comme des constats distincts et
déroutants. Le constat le plus lourd (« division ») masque les plus légers à la même position. Tout ce
qui provient d'une macro ou d'un désucrage est signalé une seule fois, sous le nom de cette macro ou
de cette construction, à l'endroit où l'utilisateur l'a écrit.

**Les catégories d'éléments sont vérifiées elles aussi.** Structures, énumérations, traits, blocs
impl, modules, variables statiques, macros et fermetures sont signalés même si `run` ne les utilise
jamais, les limites de la version sont ainsi visibles d'emblée.

**Le point d'entrée décide si l'adresse porte une valeur.** `run()` n'a besoin de rien, `run(x: i32)`
a besoin de `?x=`. Un `x` présent doit toujours être un `i32` valide, et cela est vérifié avant même
de regarder le fichier : un `x` mal formé donne donc un 400 même quand le fichier est cassé. Savoir si
un `x` absent est une erreur n'est possible qu'après la préparation du fichier. Un `x` fourni à un
`run()` sans paramètre est ignoré.

**HTTP est écrit à la main sur `std::net`.** Rusterpret gère HTTP lui-même, comme l'exige l'objectif, et
n'a aucune dépendance venant de crates.io. Un thread par connexion, des délais de lecture et
d'écriture de 5 secondes, un en-tête de requête d'au plus 8 KiB, `Connection: close`. Après avoir
répondu, le serveur ferme son côté émission et vide ce que le client envoie encore, afin qu'une
réponse d'erreur précoce (par exemple 431) ne soit pas perdue à cause d'une réinitialisation de la
connexion.

**Les codes de statut séparent les causes.** 301 pour une adresse de dossier sans barre oblique, 400
pour un `x` incorrect, 404 pour une adresse sans page ni fichier, 500 pour un fichier qui ne compile
pas et pour les erreurs d'exécution, 501 pour du Rust valide que cette version ne sait pas exécuter.

**Un fichier par sujet.** Tout le programme tient dans `src/main.rs`, toute la suite de tests dans
`tests/acceptance.rs`. La structure vient des types : `Machine`, `Lowering`, `Frontend`, `Workshop`,
`Site`, `MediaType`, `Request`, `Response`, `Server`, `Cli`. Le code n'a pas de commentaires. Les noms
portent le sens.

**Le benchmark vit à côté des tests.** Il a besoin du même harnais de serveur. Une cible de benchmark
séparée l'aurait dupliqué. C'est un test ignoré, qui ne s'exécute que sur demande.

### Toolchain

- Épinglée à `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`, 2026-11-13) dans
  `rust-toolchain.toml`, profil `minimal`, composants `rustc-dev`, `llvm-tools`, `rustfmt`, `clippy`.
- `rustc-dev` fournit les crates du compilateur. La nécessité de `llvm-tools` a été vérifiée par un
  essai : sans lui, la compilation échoue à l'édition de liens avec `ld: library 'LLVM' not found`.
- `build.rs` demande au compilateur son sysroot et ajoute son répertoire `lib` comme rpath, le
  programme trouve donc `librustc_driver` sans variables d'environnement, y compris lorsqu'il est
  lancé sans cargo et lorsqu'il est installé.
- Les interfaces du compilateur ont été lues dans les sources du compilateur, exactement au commit
  épinglé, et non de mémoire. Cela a compté : à ce commit, le point d'entrée du driver est
  `compiler_entrypoint` (et non `run_compiler`), `Rvalue::Use` porte un second champ,
  `TerminatorKind::Goto` porte des indications de boucle, l'émetteur de diagnostics est
  `AnnotateSnippetEmitter`, qui écrit dans un `AutoStream`, et `DefKind` n'a pas de `InlineConst`.
- Appeler le compilateur de nombreuses fois dans un même processus fonctionne. 2,000 préparations
  d'affilée n'ont montré aucune croissance mémoire notable (voir `BENCHMARKS.md`).

### Sécurité

- Le serveur se lie uniquement à `127.0.0.1`.
- Toutes les réponses portent `X-Content-Type-Options: nosniff`, `Cache-Control: no-store` et
  `Referrer-Policy: no-referrer`, définis en un seul endroit. Les nombres, les diagnostics du
  compilateur, les messages d'erreur et les entrées renvoyées en écho sont en `text/plain` avec
  `Content-Security-Policy: default-src 'none'; frame-ancestors 'none'`, un navigateur ne peut donc
  pas les interpréter comme du balisage. Seuls le texte renvoyé par une page et les fichiers `.html`
  sont du HTML, avec `default-src 'self'; frame-ancestors 'none'`.
- Les en-têtes de requête sont limités en taille et en durée. Les lignes de requête sont débarrassées
  de leurs caractères de contrôle avant d'être écrites dans le journal.
- Le code utilisateur ne peut pas bloquer le serveur : limite de pas, limite de profondeur, pas de
  récursion sur l'hôte.
- Le code utilisateur ne peut pas faire lire d'autres fichiers au serveur : chargeur à fichier unique
  par page.
- Le serveur ne livre que des fichiers qui se trouvent dans le dossier servi, jamais de sources `.rs`,
  jamais de noms qui commencent par un point et jamais la cible d'un lien qui sort du dossier (voir
  « Pages et sites »).
- Un plantage à l'intérieur du compilateur est intercepté et donne lieu à une réponse d'erreur, le
  serveur continue donc de tourner. Ce chemin est implémenté mais n'est couvert par aucun test, faute
  de moyen fiable de faire planter le compilateur volontairement.
- Rusterpret ne contient aucun code `unsafe`.

### Vérification

- 23 tests dans `tests/acceptance.rs`. 22 d'entre eux s'exécutent sur le vrai serveur, en vrai HTTP,
  un maintient en phase les six langues et l'installeur.
- Les résultats sont comparés avec du Rust exécuté nativement. L'exemple et six programmes de test
  sont compilés dans le programme de test (modules `#[path]`) et interprétés par Rusterpret à partir du
  même texte. Les deux doivent concorder de -150 à 150, pour des valeurs limites autour de `i32::MIN`,
  de `i32::MAX` et de la frontière de dépassement, et pour des entrées aléatoires issues d'une graine.
  Là où le Rust natif panique sur un dépassement de capacité, Rusterpret doit répondre par une erreur de
  dépassement.
- Les pages qui renvoient du texte sont comparées avec le Rust natif caractère par caractère :
  `tests/programs/page.rs` de -20 à 20, valeurs limites et entrées aléatoires issues d'une graine, un
  tableau de 20,000 lignes construit avec `format!`, une page qui renvoie `&'static str`, et la limite
  de mémoire.
- Dossiers : adresses de pages, de fichiers HTML et d'autres fichiers avec leurs types de contenu et
  leurs politiques, redirections, un fichier de 24 MiB, 18 adresses qui doivent répondre 404 (sources
  sous toutes les graphies, fichiers cachés, liens hors du dossier, `..` encodé de plusieurs façons,
  NUL, barre oblique inverse), pages mises en cache séparément, une page supprimée puis restaurée, un
  fichier HTML modifié, et une page cassée dont le diagnostic ne révèle pas l'emplacement du dossier
  sur le disque.
- Autres tests : l'adresse racine avec et sans paramètre, la modification à chaud et la réutilisation,
  l'erreur de type et le rétablissement, l'erreur d'emprunt, 18 formes invalides de `x`, 22 sortes de
  Rust non pris en charge avec leurs messages exacts, les seconds fichiers source, les deux limites,
  les cas limites HTTP, un client lent, un client silencieux, des requêtes aléatoires et mal formées,
  des requêtes parallèles avant et après une modification, un fichier illisible, la ligne de commande.
- Chaque test vérifie d'abord que le programme testé n'est pas plus ancien que `src/main.rs`.
- `cargo fmt --check` et `cargo clippy --all-targets -- -D warnings` ne signalent rien.
- `testctl.py` consigne quelles vérifications ont tourné sur quel état des entrées. Voir
  `CONTRIBUTING.md`.

### Publication

Publié le 2026-11-28 après l'accord du propriétaire : le dépôt https://github.com/LEVOGNE/rusterpret avec l'étiquette `v0.0.1`, et le crate `rusterpret` 0.0.1 sur crates.io.

Ensuite, l'installation a été exécutée comme un nouvel utilisateur l'exécute, en dehors du checkout :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.0.1 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 7 secondes, la compilation 5,4 secondes. La commande installée a servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/site/` : la page d'accueil avec `21 doubled is 42.`, et `42` pour `/double?x=21`.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain (1,0 Go), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.0.1. 113 secondes au total, surtout le téléchargement, 6,1 secondes pour la compilation. Un nouveau zsh dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, dont l'historique commence avec cette version, a passé `cargo test` avec 23 tests.

Rien n'a été remplacé sur la machine.

### Erreurs et leurs enseignements

- **Les tests ont tourné sur un programme périmé, et cargo n'a rien dit.** `cargo package` vérifie la
  crate en compilant une copie sous `target/package/`. Avec le cargo de la nightly épinglée, cette
  compilation partage son emplacement dans le répertoire cible avec la compilation normale du
  programme. Ensuite, cargo surveillait la copie intacte au lieu de `src/main.rs` et déclarait le
  programme `Fresh` après chaque modification. L'exécution suivante des tests a lancé l'ancien
  programme, et presque tous les tests ont échoué avec des réponses de l'ancienne version. Avec une
  modification plus petite, des tests auraient pu réussir sur du code qui n'existait plus. Cela a été
  reproduit volontairement : `cargo package`, `touch src/main.rs`, `cargo build -v` affiche `Fresh`.
  Avec `cargo package --target-dir target/verify`, il affiche `Dirty` et recompile. Règles : la
  vérification du paquet reçoit toujours son propre répertoire cible, y compris pour `cargo publish`.
  Et chaque test refuse de lancer un programme plus ancien que son code source.
- **Les connexions inutilisées du navigateur étaient traitées comme des requêtes cassées.** Les
  navigateurs ouvrent une seconde connexion par anticipation et, souvent, ne l'utilisent jamais. Au
  bout de 5 secondes, Rusterpret lui répondait par un 408 et écrivait
  `unreadable request -> 408 Request Timeout` dans son journal, une fois par chargement de page. Aucun
  test ne couvrait une connexion qui n'envoie rien, parce que `curl` ne fait jamais cela. Le défaut a
  été repéré dans le journal de la première session dans un navigateur, reproduit par un test et
  corrigé : une connexion qui n'envoie jamais un seul octet est fermée en silence. Une requête
  commencée mais non terminée continue de recevoir un 408. Règle : tester ce que font les navigateurs,
  pas seulement ce que fait `curl`.
- **Le correctif des connexions silencieuses a cassé une attente du test aléatoire, et l'exécution
  approfondie l'a trouvé.** Avec une nouvelle graine, le test aléatoire a produit une requête
  entièrement vide au tour 261. Depuis le correctif ci-dessus, une telle connexion est fermée sans
  réponse, alors que le test en attendait encore une. Avec la graine fixe de l'exécution normale des
  tests, cette requête ne se produit jamais, seule l'exécution approfondie avec de nouvelles graines
  pouvait donc la trouver. L'attente a été corrigée et l'exécution répétée avec la même graine.
- **Une cause a été consignée après une seule mesure.** Une exécution du benchmark a montré un temps
  divisé par deux pour une requête réutilisée, juste après la correction du client de test, et l'écart
  a été attribué au client. Cinq exécutions supplémentaires l'ont démenti. Règle : une cause n'est
  consignée qu'après avoir été reproduite, et une affirmation de benchmark exige plusieurs exécutions.
  Voir la dernière section de `BENCHMARKS.md`.
- **Le client de test fermait la connexion en premier.** Il fermait son côté émission juste après la
  requête. Chaque connexion laissait alors un port client en `TIME_WAIT` pendant 30 secondes. La
  première exécution approfondie de `testctl.py` (80,000 requêtes) a épuisé les 16,384 ports éphémères
  et a échoué avec `Can't assign requested address`. Le serveur n'y était pour rien. Règle : un client
  de test se comporte comme un navigateur et laisse le serveur fermer en premier. Il ne ferme son côté
  émission que pour les requêtes volontairement incomplètes.
- **Le test de requêtes aléatoires aurait pu échouer sur une réponse correcte.** Il n'acceptait que
  200, 400, 404, 405 et 431. Une chaîne de requête aléatoire peut être un grand nombre valide, et une
  erreur de dépassement (500) est alors la bonne réponse. Cela ne s'est pas produit dans les
  exécutions faites jusqu'ici, et le test l'accepte désormais.
- **Des valeurs attendues calculées à la main étaient fausses.** Les premiers points d'ancrage du
  programme de test des portées avaient été calculés de tête, et trois sur quatre étaient faux, alors
  que Rusterpret avait raison. Règle : les valeurs attendues dans les tests viennent du Rust natif, et
  les points d'ancrage fixes sont eux aussi vérifiés par rapport au Rust natif.
- **`curl --retry` recommence sur un HTTP 500.** Une erreur d'exécution est apparue six fois dans une
  transcription, ce qui ressemblait à un bug du serveur et n'était que le client qui réessayait.
  Règle : pas de `--retry` quand la réponse attendue est une erreur.
- **Un constat pointait sur la ligne 1, colonne 1.** La constante chaîne à l'intérieur de `assert!`
  n'a pas de position propre exploitable. Règle : les constats utilisent la position de l'instruction
  englobante, jamais la position stockée dans une constante.
- **Les tests ont tourné sur des binaires compilés dans un autre dossier.** Après le déplacement du
  dossier du projet, `cargo test` a réutilisé des binaires de test compilés dans l'ancien dossier. Ils
  portent `CARGO_MANIFEST_DIR` et `CARGO_TARGET_TMPDIR` de l'ancien chemin, n'ont pas trouvé
  `README.md` et ont recréé l'ancien dossier pour leurs fichiers temporaires. Règle : après avoir
  déplacé une copie de travail, lancer `cargo clean` avant les tests.
- **Les interfaces du compilateur dérivent d'une nightly à l'autre.** Plusieurs noms différaient de
  ceux des versions antérieures du compilateur. Règle : lire les sources du commit épinglé avant
  d'écrire du code qui s'en sert, et épingler la date exacte.
- **Une fonctionnalité terminée manquait dans tous les documents.** Les pages et les sites étaient terminés et testés dans la copie de travail, mais ni le README ni le changelog ne les mentionnaient, et le README disait encore que les chaînes n'étaient pas prises en charge. Cela n'a été remarqué qu'en préparant la publication. Règle : une fonctionnalité est terminée quand le changelog et le README la décrivent, dans les six langues, pas quand ses tests passent.
- **Les documents citaient des chiffres d'un interpréteur plus ancien.** Le README et les limites connues indiquaient encore 25 à 28 ms jusqu'à la limite de pas et 65 à 75 fois plus lent que le code natif, mesurés avant que le texte et les tuples n'agrandissent les valeurs. Les nouvelles exécutions ont montré 28 ms et 75 à 76 fois. Règle : quand l'interpréteur change, le benchmark est relancé avant une publication, et chaque chiffre cité par les documents est vérifié par rapport à lui.

### Limites connues

- Un seul point d'entrée par page, avec au plus un paramètre, `x: i32`. Une page ne répond qu'avec la
  valeur que `run` renvoie : pas de codes de statut, d'en-têtes ni de cookies propres, et pas de
  formulaires, car seul `GET` est accepté.
- Pas de surveillance en arrière-plan. Un fichier est vérifié à l'arrivée d'une requête.
- Seul le contenu le plus récent de chaque page est mis en cache.
- Un thread par connexion, pas de keep-alive, pas de TLS. Un serveur de développement pour une seule
  machine.
- Testé uniquement sous macOS 27 sur Apple Silicon.
- L'installation nécessite la toolchain nightly exacte avec `rustc-dev` et `llvm-tools`, environ
  1.0 GB.
- L'interpréteur n'est pas optimisé. `fib(27)` est 75 à 76 fois plus lent que du Rust natif optimisé.
- Toutes les mesures ont été prises sur une machine en cours d'utilisation. Une exécution sur une
  machine au repos reste à faire.
