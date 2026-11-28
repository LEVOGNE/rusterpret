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
- ne lancer une exécution que lorsque la charge de la machine est faible, et noter la charge avant et
  après
- ne comparer deux versions que si les deux ont été mesurées après le même démarrage de la machine, et
  mesurer de nouveau la plus ancienne
- ne chronométrer le code natif qu'après l'avoir laissé tourner un moment, parce qu'un processeur
  inactif abaisse sa fréquence

## 0.0.3

Mesuré le 2026-11-28 sur la machine Linux décrite sous 0.0.2, avec la même toolchain. La 0.0.3 a un
nouveau cœur d'interpréteur et interprète la bibliothèque standard à partir de son propre MIR (voir
[`CHANGELOG.md`](CHANGELOG.md)).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`. La machine a été redémarrée avec ce noyau à 17:40, après les mesures de la 0.0.2 plus bas |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 757,680 octets pour les exécutions des tableaux et de 757,920 octets tel que publié (voir « Le binaire publié ») |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos : un script ne lançait chaque exécution que lorsque la charge moyenne de la dernière minute était inférieure à 0.6. Elle était de 0.52 à 0.55 au début des trois exécutions et de 0.99 à 1.12 à leur fin, ce qui est le benchmark lui-même |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque tableau donne la valeur la plus basse et la plus haute de trois exécutions, en millisecondes
sauf si une colonne indique autre chose. Les trois exécutions ont eu lieu entre 18:28 et 18:36. Un
changement a été fait après elles, et la section « Le binaire publié » le mesure.

### Le redémarrage a changé la machine

La machine a été redémarrée à 17:40 avec un nouveau noyau. La 0.0.2 a donc été mesurée de nouveau
après le redémarrage, entre 17:47 et 17:49. Le même build que celui mesuré avant le redémarrage était
devenu plus lent dans tout ce que fait le compilateur :

| Médiane de la 0.0.2 | Avant le redémarrage, Linux 7.0.0-43 | Après le redémarrage, Linux 7.0.0-44 |
| --- | ---: | ---: |
| Première requête d'un processus neuf | 13.155 à 13.957 | 17.011 à 17.190 |
| Requête après une modification, programme de 7 lignes | 4.682 à 4.879 | 5.848 à 6.068 |
| Requête après une modification, programme de 59 lignes | 5.921 à 5.984 | 7.092 à 7.118 |
| Requête après une modification, erreur de type | 9.092 à 9.320 | 11.647 à 11.796 |
| Requête sur une version réutilisée | 0.126 à 0.156 | 0.128 à 0.171 |
| Requête `fib(27)`, interprétée | 77.974 à 81.010 | 80.462 à 80.860 |

Une préparation prend 19 à 29 pour cent de temps en plus qu'avant le redémarrage. Les requêtes qui ne
préparent rien n'ont pas changé. La cause n'a pas été recherchée. Tout ce qui suit ne compare que des
mesures prises après le redémarrage. La section de la 0.0.2 garde ses chiffres tels qu'ils ont été
mesurés.

### Requêtes dans la 0.0.3

| Mesure | Échantillons par exécution | Médiane 0.0.2 | p95 0.0.2 | Médiane 0.0.3 | p95 0.0.3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 5.888 à 5.992 | 6.083 à 6.189 | 6.329 à 6.458 | 9.749 à 10.660 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 17.011 à 17.190 | 17.862 à 22.815 | 32.701 à 33.520 | 43.471 à 49.473 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.128 à 0.171 | 0.154 à 0.203 | 0.133 à 0.148 | 0.169 à 0.183 |
| Requête après une modification, programme de 7 lignes | 300 | 5.848 à 6.068 | 6.867 à 8.188 | 18.119 à 18.336 | 18.952 à 19.774 |
| Requête après une modification, programme de 59 lignes | 300 | 7.092 à 7.118 | 7.538 à 9.873 | 19.703 à 20.139 | 20.534 à 26.322 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 11.647 à 11.796 | 12.255 à 18.337 | 9.427 à 9.622 | 10.066 à 14.196 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | ne peut pas l'exécuter | ne peut pas l'exécuter | 55.143 à 55.420 | 59.912 à 61.209 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | ne peut pas l'exécuter | ne peut pas l'exécuter | 32.424 à 32.726 | 35.773 à 36.699 |
| Requête `fib(27)`, interprétée | 30 | 80.462 à 80.860 | 82.078 à 82.330 | 34.144 à 34.922 | 35.464 à 46.583 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | pas mesuré de cette façon | pas mesuré de cette façon | 0.568 à 0.601 | 0.575 à 0.631 |
| Requête arrêtée par la limite de pas (dix fois plus de pas dans la 0.0.3) | 10 | 102.567 à 107.540 | 112.162 à 114.116 | 523.460 à 525.655 | 534.268 à 566.413 |

La requête isolée la plus lente après une modification a pris 27 à 34 ms pour les deux petits
programmes, 44 à 52 ms pour la page avec son module et 68 à 72 ms pour le programme de 196 lignes.

Ce que disent les chiffres :

- **L'interprétation est 2.3 à 2.4 fois plus rapide.** `fib(27)` demande 6,356,207 pas au lieu de
  7,627,449 et tourne à 182.8 à 186.9 millions de pas par seconde au lieu de 94.5 à 94.9. Le binaire
  publié est un peu plus lent ici, voir « Le binaire publié ».
- **Face au Rust natif, `fib(27)` est 57 à 61 fois plus lent, et non 29 à 30 fois.** Sur le binaire
  publié, il l'est 62 à 66 fois. Un texte antérieur de cette section indiquait 29 à 30. Le benchmark avait chronométré la fonction native
  trente fois juste après avoir attendu le serveur, alors que le processeur avait abaissé sa
  fréquence, et avait mesuré 1.1 ms. Après 300 ms de chauffe, la même fonction prend 0.568 à 0.601 ms.
  Le temps natif de la 0.0.2 avait été relevé de la même façon et se situait entre 0.510 et 1.150 ms
  dans ses trois exécutions. Avec le temps natif de ce tableau, la 0.0.2 est 134 à 142 fois plus lente
  que le Rust natif, et non 65 à 74 fois. Les 65x à 75x de la 0.0.1, plus bas, ont été mesurés de la
  même façon sur un Mac et ne peuvent plus être vérifiés.
- **La première requête après une modification est 3.0 à 3.1 fois plus lente que dans la 0.0.2 et
  manque le premier objectif de la feuille de route,** un 95e centile d'au plus 15 ms. Pour la page de
  7 lignes, il est de 19.0 à 19.8 ms, pour la page avec un module de 35.8 à 36.7 ms et pour un
  programme de 196 lignes de 59.9 à 61.2 ms. Une mesure à l'intérieur du processus d'analyse, prise
  avant le redémarrage, a montré où part le temps : sur 15 à 19 ms pour la page de 7 lignes, 10 à
  12 ms étaient la traduction de 109 fonctions, dont une centaine appartiennent à la bibliothèque
  standard et sont les mêmes pour chaque page. Conserver les fonctions de bibliothèque traduites entre
  les préparations est le prochain travail sur l'interpréteur.
- **Un fichier avec une erreur de type reçoit sa réponse plus vite qu'un fichier qui compile,** parce
  que rien n'est traduit. Il la reçoit aussi plus vite que dans la 0.0.2. La raison de cela n'a pas
  été recherchée.
- **Une requête pour la page de 7 lignes préparée prend autant de temps qu'avant.**
- **La première requête après le démarrage prend 16 ms de plus,** pour la même raison que la requête
  après une modification.
- **Une sorte d'instruction de plus a coûté 10 pour cent.** La première correction pour une `Option`
  d'un nombre de 128 bits ajoutait une instruction à la boucle principale de l'interpréteur. En trois
  exécutions avec elle, `fib(27)` a pris 37.171 à 37.590 ms, soit 169.8 à 171.6 millions de pas par
  seconde. La correction a ensuite été construite à partir d'instructions qui existaient déjà, et les
  trois exécutions du tableau ont suivi.

### Le binaire publié

Après les exécutions du tableau, la traduction a reçu trois vérifications qui refusent `f16` et `f128`
(voir le journal des modifications). Elles ne touchent ni à l'interpréteur ni au chemin d'une requête
préparée, et le binaire est passé de 757,680 à 757,920 octets. Le benchmark a ensuite été exécuté
trois fois de plus sur ce binaire, entre 19:15 et 19:23, avec une charge moyenne de 0.52 à 0.54 au
début des exécutions. Les médianes :

| Mesure | Exécutions du tableau | Binaire publié |
| --- | ---: | ---: |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 0.133 à 0.148 | 0.135 à 0.153 |
| Requête après une modification, programme de 7 lignes | 18.119 à 18.336 | 18.047 à 18.243 |
| Requête après une modification, programme de 196 lignes | 55.143 à 55.420 | 54.881 à 55.208 |
| Requête après une modification d'un module, page et module de 101 lignes | 32.424 à 32.726 | 32.409 à 32.577 |
| Requête `fib(27)`, interprétée | 34.144 à 34.922 | 35.294 à 35.854 |
| `fib(27)` en Rust natif, après 300 ms de chauffe | 0.568 à 0.601 | 0.542 à 0.565 |
| Requête pour `examples/vorgaenge`, page préparée | 0.281 à 0.300 | 0.281 à 0.306 |
| Requête pour `collections.rs`, page préparée | 0.998 à 1.033 | 1.010 à 1.014 |

Pour six des sept requêtes, les deux plages se recouvrent. Le `fib(27)` interprété est l'exception :
il est 3 pour cent plus lent dans les exécutions sur le binaire publié, ce qui représente 178.0 à
180.9 millions de pas par seconde, 62 à 66 fois plus lent que la fonction native des mêmes exécutions
et 2.2 à 2.3 fois plus rapide que la 0.0.2. Une comparaison directe des deux binaires, cinq blocs alternés de 40 requêtes chacun, a donné 33.1 à
34.0 ms pour le binaire du tableau et 33.9 à 34.5 ms pour le binaire publié, soit une différence de 1
à 4 pour cent. L'interpréteur est le même code source dans les deux. Des builds de la même boucle
diffèrent de quelques pour cent selon le placement de leur code machine, et les autres séries de
cette soirée montrent la même chose : 33.4 à 34.1 ms à 18:05 et 34.1 à 34.9 ms à 18:28.

### Pages ordinaires dans la 0.0.3

`fib(27)` ne fait qu'appeler et additionner. Ce tableau mesure les programmes de test du projet et
l'exemple de recette, chacun comme page préparée avec `x=39` et comme la même fonction compilée
nativement dans le processus de test. Chacun est chronométré 2,000 fois par exécution après 300 ms de
chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête | Médiane de la requête | p95 de la requête | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 8 | 0.153 à 0.178 | 0.181 à 0.195 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 0.206 à 0.236 | 0.222 à 0.303 | 0.33 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,354 | 0.281 à 0.300 | 0.353 à 0.486 | 0.50 à 0.54 |
| `abstractions.rs` | 196 | 24,777 | 0.347 à 0.362 | 0.439 à 0.586 | 1.30 à 1.34 |
| `shapes.rs` | 169 | 25,689 | 0.345 à 0.381 | 0.443 à 0.578 | 1.69 à 1.74 |
| `numbers.rs` | 72 | 34,769 | 0.424 à 0.431 | 0.484 à 0.501 | 1.88 à 1.91 |
| `system.rs` | 101 | 38,533 à 38,729 | 0.458 à 0.492 | 0.497 à 0.542 | 1.28 à 1.33 |
| `details.rs` | 212 | 81,428 | 0.789 à 0.790 | 0.921 à 0.938 | 4.22 à 4.62 |
| `collections.rs` | 127 | 128,270 | 0.998 à 1.033 | 1.109 à 1.140 | 5.33 à 5.36 |
| `math.rs` | 189 | 387,589 | 3.259 à 3.271 | 4.090 à 4.498 | 24.33 à 25.57 |
| `integers.rs` | 214 | 1,128,705 | 8.602 à 8.677 | 9.682 à 9.921 | 83.59 à 87.55 |

Ce que disent les chiffres :

- **Une page ordinaire répond en 0.2 à 1.0 ms.** Les deux programmes qui existent pour appeler chaque
  opération numérique, `math.rs` et `integers.rs`, prennent 3.3 et 8.6 à 8.7 ms.
- **Environ 0.15 ms de chaque requête n'est pas le programme.** C'est la plus petite page, qui exécute
  8 pas : la connexion, son thread et l'échange HTTP.
- **Le code interprété est ici environ 100 à 250 fois plus lent que le code natif.** Une fois retirée
  la plus petite page de la même exécution, l'interprétation coûte 0.18 à 0.86 ms pour six des
  programmes, 3.1 ms pour `math.rs` et 8.4 à 8.5 ms pour `integers.rs`. Cela représente 97 à 160 fois
  le temps natif pour sept programmes et 227 à 255 fois pour `system.rs`. Pour les deux plus petits
  programmes, `waiting.rs` et l'exemple de recette, la différence entre deux requêtes est de 0.03 à
  0.15 ms et trop petite pour être bien mesurée : elle donne 80 à 294 fois. Les fonctions natives sont
  compilées avec les optimisations et sans vérification de dépassement de capacité, et l'interpréteur
  vérifie chaque calcul.
- **Un pas n'est pas toujours le même travail.** Après la même soustraction, les huit programmes plus
  grands tournent à 114 à 152 millions de pas par seconde, `fib(27)` à 178 à 187 millions. Ils copient
  du texte et des valeurs plus grandes, ce que `fib(27)` ne fait jamais.

### Les requêtes gardent leur mémoire

Le tableau des pages ordinaires a d'abord été mesuré entre 17:50 et 17:56, et il a montré que la
mémoire d'une requête n'était réutilisée que par les pages qui n'allouent jamais (voir le journal des
modifications). Les médianes de trois exécutions avant et après la correction :

| Programme | Avant | Après |
| --- | ---: | ---: |
| `doubled.rs`, la plus petite page | 0.127 à 0.156 | 0.153 à 0.178 |
| `waiting.rs` | 0.471 à 0.488 | 0.206 à 0.236 |
| `examples/vorgaenge`, page et module | 0.583 à 0.584 | 0.281 à 0.300 |
| `abstractions.rs` | 0.617 à 0.627 | 0.347 à 0.362 |
| `shapes.rs` | 0.612 à 0.620 | 0.345 à 0.381 |
| `numbers.rs` | 0.699 à 1.197 | 0.424 à 0.431 |
| `system.rs` | 0.728 à 0.735 | 0.458 à 0.492 |
| `collections.rs` | 1.274 à 1.275 | 0.998 à 1.033 |

Chaque page qui utilise le tas répond 0.23 à 0.30 ms plus tôt. La plus petite page n'utilise pas le
tas et n'a pas changé : ses deux plages viennent de six exécutions du même chemin de code.
`numbers.rs` avait mesuré 0.699 ms dans une exécution et 1.182 et 1.197 ms dans les deux autres. Cela
n'a pas été expliqué, et cela a disparu avec la correction.

### Mémoire, taille et préparation dans la 0.0.3

| Mesure | 0.0.2 | 0.0.3 |
| --- | ---: | ---: |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires, après le redémarrage | 27.7 à 27.8 MiB | 31.0 à 31.1 MiB |
| Mémoire résidente du serveur après celles-ci | 27.7 à 27.8 MiB | 28.9 à 29.0 MiB |
| La même chose avant le redémarrage | 82.2 à 82.3 MiB | 82.9 à 83.5 MiB |
| Binaire release | 403,256 octets | 757,920 octets |
| `cargo build --release` depuis un répertoire cible vide | 1.95 s | 3.41 s |
| Compilation du programme et du programme de test, debug, depuis un répertoire cible vide | 4.32 s | 6.68 s |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, ce qui prépare la bibliothèque standard | pas nécessaire | 14.4 à 14.6 s en quatre démarrages |
| Bibliothèque standard préparée dans le dossier de cache | aucune | 98 MB |
| `cargo test` avec la bibliothèque standard déjà préparée | 29 tests, environ 5.5 s | 38 tests, environ 26 s |

La mémoire résidente du serveur dit peu de chose. Le même build mesurait 83 MiB avant le redémarrage
et 29 à 31 MiB après. Un relevé de `/proc/<pid>/smaps_rollup` avec l'exemple de recette préparé montre
pourquoi : sur 29.0 MiB résidents, 23.6 MiB sont des pages mémoire de la bibliothèque du compilateur,
que le serveur partage avec le processus d'analyse et que le noyau mappe comme bon lui semble, et
5.0 MiB sont propres au serveur. Après 1,000 requêtes, le relevé était le même. Le processus d'analyse
avait 85.3 MiB résidents, dont 18.0 MiB qui lui sont propres. Le serveur ne grossit pas au fil de
2,000 préparations. La mémoire des processus d'analyse au fil de nombreuses préparations sera mesurée
avec la prochaine version. Les deux temps de compilation de la 0.0.2 ont été mesurés avant le
redémarrage.

### Exécutions antérieures de la 0.0.3 sur une machine en cours d'utilisation

Les trois premières exécutions de la 0.0.3 ont eu lieu avant le redémarrage, sur le code d'avant les
corrections ci-dessus, pendant qu'une seconde session travaillait sur la machine (charge moyenne de
1.3 à 3.2). Elles sont conservées à titre de trace. Les colonnes de la 0.0.2 sont ses mesures d'avant
le redémarrage.

| Mesure | Échantillons par exécution | Médiane 0.0.2 | p95 0.0.2 | Médiane 0.0.3 | p95 0.0.3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 4.975 à 5.074 | 5.050 à 7.459 | 5.198 à 5.353 | 5.562 à 8.458 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 13.155 à 13.957 | 13.636 à 18.183 | 27.237 à 28.976 | 29.169 à 31.605 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.126 à 0.156 | 0.166 à 0.186 | 0.151 à 0.156 | 0.177 à 0.179 |
| Requête après une modification, programme de 7 lignes | 300 | 4.682 à 4.879 | 5.970 à 6.266 | 15.897 à 16.516 | 17.431 à 23.098 |
| Requête après une modification, programme de 59 lignes | 300 | 5.921 à 5.984 | 6.420 à 6.968 | 17.785 à 18.049 | 18.680 à 22.970 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 9.092 à 9.320 | 9.935 à 10.076 | 7.829 à 8.596 | 9.150 à 12.465 |
| Requête `fib(27)`, interprétée | 30 | 77.974 à 81.010 | 81.983 à 82.229 | 33.920 à 34.428 | 35.037 à 45.898 |
| Requête arrêtée par la limite de pas (dix fois plus de pas dans la 0.0.3) | 10 | 101.580 à 106.729 | 107.247 à 111.898 | 522.038 à 535.775 | 546.454 à 601.369 |

Trois autres exécutions, lancées à 17:29, ont eu lieu pendant que la seconde session chargeait les
32 processeurs pour sa propre mesure (charge moyenne de 3.5 à 5.8). Elles sont écartées. Neuf
exécutions au repos après le redémarrage, faites pendant que le benchmark était étendu, concordent
avec le tableau plus haut : 18.0 à 18.4 ms de médiane pour la modification du programme de 7 lignes et
33.2 à 34.2 ms pour `fib(27)`.

Dans ces premières exécutions, une requête pour une page préparée avait d'abord mesuré 0.22 à 0.41 ms,
parce que chaque requête demandait au système un nouveau bloc de mémoire avec une pile de 4 MiB. Les
blocs ont ensuite été conservés et réutilisés, ce qui a ramené la page de 7 lignes à 0.151 à 0.156 ms,
et seulement ce genre de page, comme le montre la section ci-dessus.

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
