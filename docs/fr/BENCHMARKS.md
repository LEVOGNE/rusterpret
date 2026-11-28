# Benchmarks

[English](../../BENCHMARKS.md) · [Deutsch](../de/BENCHMARKS.md) · [Español](../es/BENCHMARKS.md) · **Français** · [Türkçe](../tr/BENCHMARKS.md) · [العربية](../ar/BENCHMARKS.md)

Chaque mesure de Rusterpret est consignée ici, version par version, avec la méthode et la machine, afin
que les versions ultérieures puissent être comparées aux précédentes. La version la plus récente
d'abord.

Tous les chiffres proviennent de vraies requêtes HTTP adressées au vrai serveur, sur l'interface de
bouclage. Rien n'est estimé.

## Comment mesurer

```console
$ cargo test --release --test acceptance benchmark -- --ignored --nocapture
```

Le benchmark est le test ignoré `benchmark` dans `tests/acceptance.rs`. Il compile Rusterpret avec le
profil release, le lance comme processus séparé sur un port libre et mesure côté client. Un seul
client envoie les requêtes l'une après l'autre, chacune sur une nouvelle connexion, parce que Rusterpret
ferme la connexion après chaque réponse.

Règles pour des exécutions comparables :

- profil release, et la suite de tests habituelle ne tourne pas en même temps
- noter la charge de la machine (`uptime`). Une exécution sur une machine chargée est consignée comme
  telle
- l'exécuter plusieurs fois et rapporter la dispersion entre les exécutions, pas une exécution isolée
- les temps sont des temps réels écoulés pour une requête entière : connexion, envoi, préparation si
  nécessaire, interprétation, réception
- le client laisse le serveur fermer la connexion en premier, comme le font les navigateurs et `curl`
- au sein d'une exécution, rapporter le minimum, la médiane, le 95e centile et le maximum, jamais une
  moyenne seule

## 0.0.2

Mesuré le 2026-11-28 sur une seconde machine, une tour Linux. Les chiffres de la 0.0.1, plus bas,
viennent d'un Mac et ne peuvent pas être comparés à ceux-ci. La 0.0.1 publiée a donc d'abord été
mesurée de nouveau sur cette machine, et chaque comparaison ci-dessous porte sur deux builds sur la
même machine, le même après-midi.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-43, `x86_64-unknown-linux-gnu` |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo |
| Limites | 10,000,000 pas et 1,000 appels imbriqués par requête |
| Charge | au repos : charge moyenne de 0.1 à 1.1, rien d'autre ne tournait |

### Le processus d'analyse séparé

Le front-end du compilateur est passé du processus du serveur à un processus d'analyse à longue durée
de vie (voir [`CHANGELOG.md`](CHANGELOG.md)). La question était de savoir ce que cela coûte pour la
première requête après une modification. Chaque build a exécuté le benchmark trois fois, la 0.0.2 sur
son code final. Le tableau donne la valeur la plus basse et la plus haute des trois exécutions, en
millisecondes.

| Mesure | Échantillons par exécution | Médiane 0.0.1 | p95 0.0.1 | Médiane 0.0.2 | p95 0.0.2 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 4.971 à 5.002 | 5.211 à 5.636 | 4.975 à 5.074 | 5.050 à 7.459 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 8.402 à 8.591 | 8.840 à 9.356 | 13.155 à 13.957 | 13.636 à 18.183 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.129 à 0.147 | 0.161 à 0.163 | 0.126 à 0.156 | 0.166 à 0.186 |
| Requête après une modification, programme de 7 lignes | 300 | 6.100 à 6.312 | 7.223 à 7.629 | 4.682 à 4.879 | 5.970 à 6.266 |
| Requête après une modification, programme de 59 lignes | 300 | 6.999 à 7.594 | 8.561 à 9.293 | 5.921 à 5.984 | 6.420 à 6.968 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 8.706 à 9.056 | 10.909 à 13.462 | 9.092 à 9.320 | 9.935 à 10.076 |
| Requête `fib(27)`, interprétée | 30 | 75.558 à 76.202 | 77.351 à 77.890 | 77.974 à 81.010 | 81.983 à 82.229 |
| Requête arrêtée par la limite de pas | 10 | 95.609 à 101.246 | 103.001 à 106.004 | 101.580 à 106.729 | 107.247 à 111.898 |

Les programmes sont les mêmes que pour la 0.0.1 : `tests/programs/doubled.rs` (7 lignes), `scope.rs`
(59 lignes) et `fib.rs`.

Ce que disent les chiffres :

- **La première requête après une modification n'est pas devenue plus lente.** Sa médiane a baissé de
  1.0 à 1.7 ms pour les deux programmes qui compilent, et a augmenté de 0.0 à 0.6 ms pour le fichier
  avec une erreur de type. Envoyer le fichier à l'autre processus et recevoir le programme traduit
  coûte moins que ce qui est économisé : l'analyse s'exécute désormais sur un thread qui reste, alors
  que la 0.0.1 l'exécutait sur le nouveau thread de chaque connexion. Cette explication concorde avec
  les chiffres et n'a pas été mesurée séparément.
- **La toute première requête après le démarrage est devenue plus lente de 4.6 à 5.6 ms.** Le
  processus d'analyse est lancé en même temps que le serveur, et il est encore en train de charger la
  bibliothèque du compilateur lorsqu'une requête arrive dans les premières millisecondes.
- **Les requêtes isolées les plus lentes sont comparables.** La plus lente de 300 requêtes après une
  modification a pris 15 à 38 ms dans la 0.0.2 et 11 à 28 ms dans la 0.0.1. Une série antérieure de
  trois exécutions montrait des requêtes isolées allant jusqu'à 147 ms, mais un téléchargement et une
  décompression tournaient alors sur la machine, cette série a donc été écartée et mesurée de nouveau.
- **`fib(27)` est 2 à 7 pour cent plus lent.** La boucle de l'interpréteur n'a pas changé, à part un
  genre de valeur supplémentaire. La cause n'a pas été recherchée, parce que l'interpréteur est
  remplacé dans la prochaine version.

### Mémoire avec le processus séparé

| Mesure | 0.0.1 | 0.0.2 |
| --- | ---: | ---: |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 134.1 à 141.4 MiB | 82.2 à 82.3 MiB |
| Mémoire résidente du serveur après 2,000 préparations supplémentaires | 136.1 à 148.7 MiB | 82.2 à 82.3 MiB |
| Croissance du serveur par préparation | -1.71 à 3.75 KiB | 0.00 KiB |
| Binaire release | 329,696 octets | 403,256 octets |

Le serveur ne grossit plus avec les préparations, parce que la mémoire du compilateur appartient
désormais au processus d'analyse. La mémoire du processus d'analyse lui-même n'est **pas encore
mesurée** : un relevé pendant une exécution montrait 198 MiB résidents pour un processus d'analyse.
Savoir s'il grossit au fil de nombreuses préparations reste une question ouverte.

### Compilation et taille sous Linux

| Mesure | Résultat |
| --- | ---: |
| `cargo build --release` depuis un répertoire cible vide | 1.95 s |
| Compilation du programme et du programme de test, debug, depuis un répertoire cible vide | 4.32 s |
| Binaire release `target/release/rusterpret` | 403,256 octets |
| Toolchain `nightly-2026-11-14` avec les composants dont Rusterpret a besoin, sur disque | 1.4 GB |
| `cargo test`, 29 tests | environ 5.5 s |

## 0.0.1

Mesuré le 2026-11-28.

| Environnement | Valeur |
| --- | --- |
| Machine | MacBook Pro `Mac17,6`, Apple M5 Max, 18 cœurs, 64 GB |
| Système | macOS 27.0.1 (26A434) |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo |
| Limites | 10,000,000 pas et 1,000 appels imbriqués par requête |
| Charge | **pas au repos** : la machine était en utilisation interactive (navigateur, charge moyenne de 4 à 7.5) |

Comme la machine était en cours d'utilisation, ces chiffres sont un relevé honnête de cette journée et
une référence prudente. Une exécution sur une machine au repos reste à faire.

### Requêtes, une exécution avant les pages et les sites

| Mesure | Échantillons | Min ms | Médiane ms | p95 ms | Max ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 15.796 | 16.533 | 17.556 | 28.724 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 5.465 | 5.942 | 6.489 | 6.880 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.133 | 0.161 | 0.185 | 2.557 |
| Requête après une modification, programme de 7 lignes | 300 | 2.178 | 2.477 | 2.966 | 8.784 |
| Requête après une modification, programme de 59 lignes | 300 | 2.896 | 3.292 | 3.709 | 4.933 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 4.047 | 4.804 | 5.992 | 7.077 |
| Requête `fib(27)`, interprétée | 30 | 19.676 | 20.067 | 21.108 | 21.276 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test | 30 | 0.262 | 0.269 | 0.321 | 0.325 |
| Requête arrêtée par la limite de pas | 10 | 25.815 | 26.573 | 30.033 | 30.033 |

« Requête après une modification » signifie : le contenu du fichier a changé, cette requête lit donc
le fichier, exécute le front-end du compilateur (analyse syntaxique, vérification des types,
vérification des emprunts), traduit le MIR puis interprète. Les programmes sont
`tests/programs/doubled.rs` (7 lignes), `scope.rs` (59 lignes) et `fib.rs`.

### Requêtes avec les pages et les sites

Depuis l'ajout des pages et des sites, l'interpréteur connaît le texte, les tuples et les références,
et ses valeurs sont devenues plus grandes. Le benchmark a été exécuté trois fois sur le code final de
la 0.0.1, de nouveau sur une machine en cours d'utilisation (charge moyenne de 3.4 à 3.6). Une
exécution complète :

| Mesure | Échantillons | Min ms | Médiane ms | p95 ms | Max ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 17.806 | 18.663 | 19.298 | 260.485 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 6.285 | 6.600 | 6.679 | 6.788 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.132 | 0.150 | 0.182 | 2.953 |
| Requête après une modification, programme de 7 lignes | 300 | 2.397 | 2.921 | 3.575 | 12.588 |
| Requête après une modification, programme de 59 lignes | 300 | 3.306 | 3.713 | 4.268 | 6.752 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 4.571 | 5.190 | 5.815 | 6.338 |
| Requête `fib(27)`, interprétée | 30 | 21.188 | 21.646 | 22.030 | 23.394 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test | 30 | 0.281 | 0.284 | 0.329 | 0.336 |
| Requête arrêtée par la limite de pas | 10 | 27.896 | 28.239 | 32.016 | 32.016 |

Les médianes des trois exécutions :

| Mesure | Médiane la plus basse | Médiane la plus haute |
| --- | ---: | ---: |
| Requête sur une version réutilisée | 0.150 ms | 0.161 ms |
| Requête après une modification, programme de 7 lignes | 2.921 ms | 3.295 ms |
| Requête `fib(27)`, interprétée | 21.345 ms | 21.646 ms |
| Requête arrêtée par la limite de pas | 28.060 ms | 28.239 ms |
| Ralentissement par rapport au Rust natif pour `fib(27)` | 75x | 76x |
| Vitesse de l'interpréteur | 355 millions de pas par seconde | 360 millions de pas par seconde |
| Croissance mémoire par préparation | 0.24 KiB | 1.58 KiB |

`fib(27)` prend toujours 7,627,449 pas. Son interprétation est devenue environ 7 pour cent plus lente
que dans les exécutions d'avant les pages et les sites, et la limite de pas est désormais atteinte
après environ 28 ms. L'unique démarrage de 260 ms est une valeur aberrante isolée sur vingt. Elle n'a
pas été reproduite et rien n'en est déduit.

### Dispersion entre les exécutions avant les pages et les sites

Huit exécutions ont été faites ce jour-là. Les médianes de chaque exécution :

| Mesure | Médiane la plus basse | Médiane la plus haute | Remarque |
| --- | ---: | ---: | --- |
| Requête sur une version réutilisée | 0.076 ms | 0.175 ms | sept exécutions entre 0.159 et 0.175 ms, une exécution à 0.076 ms |
| Requête après une modification, programme de 7 lignes | 2.079 ms | 3.732 ms | |
| Requête `fib(27)`, interprétée | 18.635 ms | 21.634 ms | |
| `fib(27)` natif | 0.261 ms | 0.289 ms | |
| Requête arrêtée par la limite de pas | 24.502 ms | 27.890 ms | |
| Croissance mémoire par préparation | 0.02 KiB | 1.43 KiB | mémoire résidente de 69 à 72 MiB dans les quatre exécutions où elle a été notée |

Les trois premières exécutions utilisaient le code d'avant les deux derniers changements de la journée
(adresse racine, fermeture silencieuse des connexions inutilisées). Le chemin de requête mesuré est le
même.

L'unique exécution à 0.076 ms pour une requête réutilisée reste inexpliquée. Elle est consignée, mais
rien n'en est déduit. La cause la plus probable est la charge variable de la machine, et cela n'a pas
été vérifié.

### Valeurs dérivées

| Valeur | Résultat | Calculé à partir de |
| --- | ---: | --- |
| Requêtes par seconde, un client, version réutilisée | 5,700 à 6,300 | 1 / médiane d'une requête réutilisée, sept exécutions sur huit |
| Coût de préparation du programme de 7 lignes après une modification | 2 à 3.6 ms | médiane après une modification moins médiane réutilisée |
| Pas d'interprétation pour `fib(27)` | 7,627,449 | en-tête `X-Rusterpret-Steps` |
| Vitesse de l'interpréteur | 355 à 411 millions de pas par seconde | pas / (médiane de la requête `fib(27)` moins médiane de la requête réutilisée) |
| Ralentissement par rapport au Rust natif pour `fib(27)` | 65x à 75x | temps interprété / médiane native |
| Durée maximale pendant laquelle une requête qui s'emballe peut occuper un thread | 25 à 28 ms | médiane de la requête arrêtée par la limite de pas |

### Mémoire

La mémoire résidente est lue avec `ps -o rss=` avant et après 2,000 préparations supplémentaires du
programme de 59 lignes dans le même processus serveur. Dans l'exécution présentée ci-dessus, elle est
passée de 69.0 MiB à 71.8 MiB (1.43 KiB par préparation, la valeur la plus élevée de la journée). Sur
l'ensemble des huit exécutions, la croissance se situait entre 0.02 et 1.43 KiB par préparation. La
valeur varie d'une exécution à l'autre sans tendance, rien n'indique donc une fuite par préparation.
Les exécutions de plus de 2,000 préparations ne sont pas encore mesurées.

### Compilation et taille

| Mesure | Résultat |
| --- | ---: |
| `cargo build --release` depuis un répertoire cible vide | 4.07 s |
| Compilation du programme et du programme de test, debug, depuis un répertoire cible vide | 2.23 s |
| Binaire release `target/release/rusterpret` | 243,776 octets |
| `cargo build --release` depuis un répertoire cible vide, avec les pages et les sites | 1.64 s |
| Binaire release avec les pages et les sites | 332,640 octets |
| Toolchain `nightly-2026-11-14` avec tous les composants sur disque | 1.0 GB |
| `cargo test`, 20 tests | environ 5 s |
| Taille des sources | 1 fichier de programme, 1 fichier de test, 0 dépendance venant de crates.io |

Les deux temps de compilation ont été mesurés avant les derniers changements de la journée et n'ont
pas été repris ensuite.

Le binaire est petit parce que le compilateur n'est pas dedans. Rusterpret charge `librustc_driver`
depuis la toolchain installée au démarrage. C'est la raison probable des 16 ms de démarrage du
processus et des 70 MiB de mémoire, mais cela n'a pas été mesuré séparément.

`cargo test` prend 5 secondes parce que deux tests attendent le délai d'expiration de 5 secondes d'un
client volontairement lent ou silencieux. Tous les tests s'exécutent en parallèle.

### Exécution aléatoire approfondie

`testctl.py` exécute les tests de comparaison et le test de requêtes aléatoires avec une nouvelle
graine et 20,000 tours chacun (profils `nightly` et `full`). Sur cette machine, cela représente
environ 80,000 requêtes en 4 à 7 secondes sur le build debug, qui ont toutes obtenu une réponse et
concordent toutes avec le Rust natif.

### Comment lire ces chiffres

- **L'essentiel, c'est la boucle de modification.** Enregistrer un fichier et voir la nouvelle réponse
  coûte 2 à 4 ms sur cette machine, front-end complet du compilateur compris. Un humain ne peut pas le
  percevoir.
- **La comparaison avec le natif avantage le Rust natif.** Le `fib` natif est compilé par LLVM avec
  optimisations et, dans le profil release, sans vérification des dépassements. Rusterpret vérifie le
  dépassement de chaque addition et de chaque soustraction, comme le fait un build debug. Le rapport
  de 65x à 75x est le prix honnête de l'interprétation aujourd'hui, pas une comparaison à conditions
  égales.
- **L'interpréteur n'est pas encore optimisé.** Il parcourt des blocs de base et copie des valeurs.
  Aucune mesure n'a encore guidé une optimisation. Ces chiffres sont la référence.
- **Un programme, une machine, un après-midi chargé.** `fib(27)` est un microbenchmark dominé par les
  appels. Il dit peu de choses sur les autres programmes, et rien sur les autres machines.
- **Pas encore mesuré :** une machine au repos, plusieurs clients à la fois, de gros fichiers source,
  des serveurs tournant longtemps, d'autres plateformes.

### Une conclusion erronée, conservée comme avertissement

Après la troisième exécution, qui montrait 0.076 ms pour une requête réutilisée au lieu de 0.159 ms,
ce fichier affirmait que les chiffres antérieurs étaient trop élevés parce que le client de test
fermait son côté émission en premier. Le client avait bien été corrigé entre ces exécutions. Cinq
exécutions supplémentaires avec le client corrigé ont de nouveau montré 0.161 à 0.175 ms, l'affirmation
était donc fausse et a été retirée. Ce que l'ancien client provoquait réellement était autre chose : il
épuisait les ports éphémères du client lors des longues exécutions (voir `CHANGELOG.md`).
