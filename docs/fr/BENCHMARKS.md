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
- avant de comparer deux versions, amener les bibliothèques standard préparées des deux dans le même
  état du cache de pages, et dire de quel état il s'agit
- noter combien de temps processeur les autres processus de la machine ont utilisé pendant une
  exécution

Depuis la 0.1.1, le script `measure.py` du dépôt s'en charge : il exécute le benchmark en alternance
avec un programme plus ancien, fixe l'état du cache de pages avant chaque exécution, compte ce
qu'utilisent les autres processus, et fait les autres mesures d'une section. `CONTRIBUTING.md`
décrit ses phases.

## Ce que vaut une différence allant jusqu'à 2.5 pour cent dans les sections plus anciennes

Ajouté le 2026-12-26, avec la 0.1.41. Jusqu'à la 0.1.39, la compilation release de Rusterpret était
découpée en 16 unités, et le découpage dépendait du dossier de la compilation : la même source,
compilée dans deux dossiers, exécutait le code qui ne fait qu'interpréter avec un écart allant
jusqu'à environ 2.5 pour cent (0.1.40, « Publication » dans le changelog). Les sections ci-dessous
ont toutes été mesurées avec de telles compilations, la plupart comme la compilation d'un checkout
face à un programme installé depuis crates.io. Une différence de cette taille entre deux versions,
dans une requête dont le temps est celui de l'interpréteur, n'est donc montrée par aucune d'elles
comme une différence des programmes. Les anciens chiffres restent tels qu'ils ont été mesurés ; ce
paragraphe dit comment les lire.

Toutes les sections et l'inventaire ont été lus à la recherche des phrases qui nomment un gain, une
perte ou un prix entre deux versions ou deux compilations : 140 passages
(`research/2026-12-26-0.1.41/retrospective.md`, avec chaque passage, ses chiffres et la différence
en pour cent ; les tableaux n'ont été lus que là où un passage y renvoie, et les fichiers bruts pas
du tout).

- **46 tiennent :** la différence est bien au-dessus de 2.5 pour cent ou ne dépend pas de la vitesse
  de l'interpréteur. Parmi eux les 2.6 ms par préparation de la 0.1.23, environ 40 pour cent, avec
  leur cause dans le code et disparus après la correction ; la réponse précoce de la 0.1.27, 7 à 8
  pour cent, aussi avec les deux programmes compilés de la même façon et sur le Mac ; les 113 ms par
  préparation des dépendances de la 0.1.39.
- **57 sont de la taille que donne une compilation.** 30 d'entre eux le disent eux-mêmes (« suit la
  compilation », « aucun gain »). 27 ne le disent pas ou nomment une cause dans le programme, et ne
  sont pas montrés : avant tout `math.rs` dans la 0.1.6, où « l'autre moitié » d'une différence
  était attribuée au code, 2.7 pour cent entre deux compilations, à côté de 3.7 pour cent entre deux
  compilations de la même source dans le même tableau ; la requête après une modification d'une
  petite page dans la 0.1.17, 1.1 à 1.9 pour cent, attribuée à « la vérification de la page à chaque
  préparation » ; et les 2.3 pour cent de la 0.1.39, attribués au nouveau code de la préparation
  dans la section de la 0.1.39 ci-dessous, dans l'inventaire et dans les erreurs de la 0.1.40, où la
  correction figure à côté de la phrase. Sans cause et sans réserve figurent fib(27) et la limite de
  pas de la 0.1.35, plus bas de 3.3 et 3.6 pour cent, huit lignes de la 0.1.24 qui « étaient plus
  rapides et n'ont pas été examinées », et fib(27) de la 0.1.30, plus bas de 2.6 pour cent.
- **37 sont ouverts :** plus grands que ce qu'explique une compilation et jamais expliqués. Le plus
  grand entre deux versions installées est la limite de pas de la 0.1.23, qui est passée de 517 à
  524 ms à 489 à 498 ms et y est restée. Le soir où la 0.1.36 installée a exécuté fib(27) en 36.6 à
  37.7 ms, là où elle avait pris 31.5 à 31.7 ms le matin, ne relève pas non plus d'une compilation :
  un seul binaire, 15 pour cent.

Depuis la 0.1.40, la compilation est une seule unité, et depuis la 0.1.41, une release est mesurée
avec les deux programmes tels qu'installés.

## Ce que vaut la longueur d'un texte dans le programme

Ajouté le 2026-12-30, avec le travail sur la 0.1.47. Une page qui affiche 1,000 lignes avec
`println!` a tourné 2.7 et 2.8 pour cent plus lentement avec l'état des threads qu'avec la 0.1.46,
les deux programmes installés depuis un crate empaqueté, en tours à tour de rôle. Un écart du même
genre, 1.1 à 4.4 pour cent sur quatre exécutions, est apparu sur une page sans aucune valeur locale
au thread, fib(24), et sur une page qui formate 1,000 lignes et n'affiche rien, avec le même nombre
de pas dans les deux programmes. Il ne tenait donc pas aux cellules des valeurs locales au thread.

La recherche d'une cause a changé un endroit du nouveau code par compilation, et aucune de ces
compilations n'a atteint la 0.1.46 sur les trois pages. Ensuite ont été faites des compilations qui
ne changent aucun code exécuté : le texte d'un message qu'aucune de ces pages n'affiche jamais a été
allongé ou raccourci, dans la source de la 0.1.46 et dans l'état des threads. Toutes les
compilations sont `cargo install --locked --path` depuis un seul dossier avec un seul dossier
cible ; 15 tours à tour de rôle et 15 dans l'ordre inverse, chaque tour la médiane de 30 requêtes
après 3 d'échauffement ; la pression sur le disque sur 300 s était inférieure à 3 pour cent et la
charge de 1.2 (`research/2026-12-29-0.1.46/threads/cells-time/arms/`, `neutral-1.txt` et
`neutral-2-reversed.txt`). Les médianes des tours, en millisecondes, premier passage et ordre
inverse :

| Compilation | `println!`, 1,000 lignes | fib(24) | `format!`, 1,000 lignes |
| --- | --- | --- | --- |
| 0.1.46 | 18.266 / 18.191 | 7.605 / 7.597 | 5.618 / 5.602 |
| 0.1.46, un texte plus long de 16 caractères | 18.588 / 18.642 | 7.690 / 7.826 | 5.666 / 5.699 |
| 0.1.46, le texte plus court de 25 caractères | 18.378 / 18.192 | 7.623 / 7.652 | 5.963 / 5.724 |
| threads, `4715645b` | 18.636 / 18.754 | 7.739 / 7.689 | 5.965 / 5.789 |
| threads, un texte plus long de 27 caractères | 17.889 / 17.779 | 7.668 / 7.683 | 5.521 / 5.482 |
| threads, le texte plus long de 79 caractères | 18.967 / 18.748 | 8.027 / 7.959 | 6.115 / 6.059 |
| threads, le texte plus court de 26 caractères | 17.801 / 17.884 | 7.631 / 7.642 | 5.313 / 5.318 |

Entre les trois compilations de la 0.1.46, les médianes sont à 1.8 et 2.5 pour cent l'une de l'autre
pour `println!`, à 1.1 et 3.0 pour cent pour fib(24) et à 6.1 et 2.2 pour cent pour `format!`. Entre
les quatre compilations de l'état des threads, elles sont à 6.6 et 5.5 pour cent, à 5.2 et 4.1 pour
cent, et à 15.1 et 13.9 pour cent. L'état inchangé des threads face à la 0.1.46 inchangée est plus
lent de 2.0 et 3.1 pour cent, de 1.8 et 1.2 pour cent, et de 6.2 et 3.3 pour cent, chaque fois à
l'intérieur de l'étendue des compilations des threads ; deux des trois compilations modifiées des
threads sont plus rapides que la 0.1.46 pour `println!` et `format!`. Au sein de chacun des deux
états, l'ordre des compilations est le même dans les deux exécutions pour fib(24) et `format!` ;
pour `println!`, les deux compilations les plus rapides et les deux plus lentes de l'état des
threads échangent leurs places. C'est donc plus que le bruit d'une exécution : la longueur d'un
texte déplace ce qui le suit dans le programme, et le temps d'une requête se déplace avec elle.
Pourquoi un emplacement rend du code plus rapide ou plus lent n'a pas été examiné.

Ce qui en découle pour la lecture des sections : un écart entre deux versions à l'intérieur de cette
étendue n'est pas montré comme étant celui des programmes. Il ne déclenche aucune recherche de cause
et reste nommé avec ses chiffres. Le seuil de 4 pour cent face à la 0.1.40 telle qu'installée reste.
Selon cela, l'état des threads compte comme sans perte montrée.

Un réglage a été essayé pour obtenir une compilation dont le temps ne bouge pas avec un tel texte,
sans changement du produit : l'optimisation à l'édition de liens (`CARGO_PROFILE_RELEASE_LTO=fat`),
sur l'état des threads avec trois longueurs du texte (`lto-1.txt`). Les étendues sont devenues plus
petites, 2.0 pour cent pour `println!`, 3.1 pour fib(24) et 6.0 pour `format!`, là où les trois
mêmes compilations sans elle étaient à 5.5, 3.8 et 14.5 pour cent l'une de l'autre dans cette
exécution, et les compilations ne se sont pas rejointes ; avec et sans elle, la compilation au texte
le plus long était la plus lente sur chaque page. `cargo install` a pris 28.1 à 28.8 s avec elle et
25.2 à 26.0 s sans, et le programme faisait 2,859,776 octets contre 2,871,520. L'exécution dans
l'ordre inverse a montré le même ordre et a tourné pendant que la vérification du système occupait
le disque, à 28 à 33 pour cent sur 60 s (`lto-2-reversed.txt`). Le profil de la release est
inchangé : une seule unité, comme depuis la 0.1.40.

## 0.1.49

La 0.1.49 change ce que le serveur garde dans son dossier de cache, ce qu'il y supprime au
démarrage, et la manière dont se terminent ses processus d'analyse. Rien de cela ne se trouve sur le
chemin d'une requête d'une page qui est préparée. Mesurée le 2027-01-02 avec le programme installé
depuis la crate empaquetée, 2,909,872 octets (sha256 `b2540bbd5b8d6f3c`), face à la 0.1.48 telle
qu'installée depuis crates.io, 2,894,168 octets (sha256 `6df5fed7d1184598`). Le programme a 15,704
octets de plus.

**La machine a été redémarrée au milieu de cette mesure, avec un autre noyau, et aucun nombre de
cette section ne peut être comparé à un nombre d'une section antérieure.** Jusqu'à 05:32 le
2027-01-02, la machine faisait tourner le noyau 7.0.0-48-generic sous la charge constante d'un autre
utilisateur, comme dans les sections de la 0.1.47 et de la 0.1.48. À 05:32, elle a été redémarrée,
pas par ce projet, avec le noyau 7.0.0-56-generic, et la charge constante avait disparu : la charge
était de 1.1 à 9.0 jusqu'à 10:17, et les compilations d'un autre agent puis la charge de l'autre
utilisateur sont revenues vers la fin, ce que les sections ci-dessous nomment là où cela les touche.
Tout ce que cette section dit de la 0.1.48 face à la 0.1.49 repose sur des exécutions après ce
redémarrage, dans lesquelles les deux programmes ont tourné à tour de rôle. Les exécutions d'avant
sont données comme des lignes à part, avec leur noyau et leur charge. Une comparaison compte d'après
le contrôle dans la mesure elle-même, comme avant : les mêmes octets tournent sous forme de deux
fichiers, et les deux se trouvent à au plus 2 pour cent l'un de l'autre avec des plages qui se
chevauchent ; et une différence que nomme un document est mesurée dans deux exécutions avec des
dossiers créés de nouveau.

### Les programmes installés à tour de rôle dans la 0.1.49

| | |
| --- | --- |
| Date | 2027-01-02, de 05:39 à 05:47 et de 05:47 à 05:54, après le redémarrage de la machine |
| Matériel | la machine de test Linux, voir « Comment mesurer » ; noyau 7.0.0-56-generic |
| Programmes | la 0.1.40 et la 0.1.48 telles qu'installées depuis crates.io ; une copie du fichier de la 0.1.48 ; la 0.1.49 installée depuis sa crate empaquetée hors du checkout ; une copie de son fichier ; chacun copié vers un chemin de même longueur |
| Charge | `fib(27)`, 30 requêtes ; 5 requêtes que la limite de pas termine ; 300 requêtes de `/vorgaenge?status=offen` (`vorgaenge.rs` avec `records.rs`) ; chaque programme redémarré à chaque tour |
| Exécutions | deux exécutions avec des dossiers créés de nouveau, chacune avec un tour qui ne compte pas et 15 tours dans un ordre tiré de nouveau à chaque tour (graines 20270105 et 20270106) ; la médiane des médianes des tours, pour fib(27) avec le tour le plus bas et le plus haut |
| La machine | charge de 1.9 à 3.0 dans la première exécution et de 2.7 à 5.6 dans la deuxième, lue à chaque tour ; pression du disque de 2.4 à 8.2 et de 1.9 à 6.2 pour cent sur 300 s, en baisse après le redémarrage (`research/2027-01-01-0.1.49/measurement/`) |

En millisecondes, moins est mieux :

| Programme | fib(27), première exécution | deuxième exécution | limite de pas, première exécution | deuxième exécution | `vorgaenge.rs`, première exécution | deuxième exécution |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 telle qu'installée | 32.249 (31.812 à 32.535) | 32.534 (31.905 à 32.818) | 491.442 | 494.434 | 0.447 | 0.446 |
| 0.1.48 telle qu'installée | 33.051 (32.477 à 33.879) | 33.598 (32.517 à 33.982) | 505.099 | 507.936 | 0.446 | 0.445 |
| 0.1.48, une copie du même fichier | 33.266 (32.500 à 33.670) | 33.495 (32.899 à 34.707) | 504.046 | 507.939 | 0.445 | 0.446 |
| 0.1.49 depuis sa crate empaquetée | 32.258 (31.657 à 33.551) | 32.304 (31.945 à 32.997) | 493.424 | 495.556 | 0.444 | 0.443 |
| 0.1.49, une copie du même fichier | 32.053 (31.331 à 33.038) | 32.388 (31.910 à 32.968) | 494.487 | 494.473 | 0.446 | 0.445 |

- **Le contrôle tient dans les deux exécutions.** Les deux fichiers de la 0.1.48 se trouvent à 0.65
  et 0.31 pour cent l'un de l'autre pour fib(27) et à 0.21 et 0.00 pour cent pour la limite de pas ;
  les deux fichiers de la 0.1.49 se trouvent à 0.64 et 0.26 pour cent l'un de l'autre pour fib(27)
  et à 0.22 pour cent dans les deux exécutions pour la limite de pas. Toutes les plages se
  chevauchent.
- **fib(27) :** la 0.1.49 se trouve 2.40 et 3.85 pour cent sous la 0.1.48 telle qu'installée, et à
  0.03 pour cent au-dessus et 0.71 pour cent en dessous de la version fixe 0.1.40. C'est sous le
  seuil de 4 pour cent, et ce n'est pas appelé un gain : `src` est inchangé sur ce chemin, aucune
  cause n'a été cherchée, et la section « Ce que vaut la longueur d'un texte dans le programme »
  montre des compilations d'une même source qui se trouvent à 1.6 pour cent l'une de l'autre. Les
  plages des tours des deux versions se chevauchent à leurs bords.
- **La requête arrêtée par la limite de pas :** 2.31 et 2.44 pour cent sous la 0.1.48, 0.40 et 0.23
  pour cent au-dessus de la 0.1.40.
- **`vorgaenge.rs` :** 0.443 à 0.447 ms avec chaque programme, avec les mêmes 9957 pas.

**Trois exécutions avant le redémarrage de la machine, noyau 7.0.0-48-generic, sous la charge
étrangère.** Ce sont des lignes à part, qui ne portent aucune affirmation de cette section ; la
première a rencontré une charge qui est montée jusqu'à 44.6 et a été répétée comme la troisième
(graines 20270102, 20270103 et 20270104 ; de 04:15 à 04:24, de 04:24 à 04:33 et de 04:39 à 04:48).
La médiane des médianes des tours pour fib(27), en millisecondes, moins est mieux :

| Exécution | Charge | 0.1.40 | 0.1.48 | 0.1.48, copie | 0.1.49 | 0.1.49, copie | la copie de la 0.1.48 contre elle, pour cent | 0.1.49 contre 0.1.48, pour cent |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| première, sous une charge qui est montée | 21.1 à 44.6 | 35.643 | 39.281 | 40.463 | 36.016 | 36.513 | +3.01 | -8.31 |
| deuxième | 15.6 à 20.9 | 35.402 | 36.078 | 36.400 | 35.290 | 35.690 | +0.89 | -2.18 |
| troisième | 15.7 à 27.0 | 34.984 | 36.240 | 35.642 | 35.679 | 35.708 | -1.65 | -1.55 |

### La requête après une modification à tour de rôle dans la 0.1.49

| | |
| --- | --- |
| Date | 2027-01-02, de 05:54 à 06:28 et de 06:28 à 06:49, après le redémarrage de la machine |
| Programmes | la 0.1.48 telle qu'installée depuis crates.io, une copie de son fichier, la 0.1.49 depuis sa crate empaquetée, une copie de son fichier ; chacun sur un chemin de même longueur |
| Charge | comme dans la section de la 0.1.47 : 100 requêtes après une modification de `doubled.rs` (7 lignes), de `scope.rs` (59 lignes) et de `abstractions.rs` (196 lignes) ; 100 après une modification de `records.rs` à côté de `vorgaenge.rs` ; 20 après une modification de la page du projet de `research/2026-12-04-first-crate/` ; un serveur redémarré pour chacun des trois à chaque tour |
| Exécutions | deux exécutions avec des dossiers créés de nouveau, chacune avec un tour qui ne compte pas et 30 tours dans un ordre tiré de nouveau à chaque tour (graines 20270102 et 20270103) ; la médiane des médianes des tours avec le tour le plus bas et le plus haut |
| La machine | charge de 2.7 à 7.7 dans la première exécution et de 2.1 à 7.2 dans la deuxième ; **le disque était sous pression dans les deux :** la vérification quotidienne du système (`aide`) a tourné après le redémarrage de la machine, et la pression sur 60 s était de 13.3 à 63.3 pour cent dans la première exécution et de 9.8 à 35.0 pour cent dans la deuxième (6.2 à 42.5 et 18.9 à 37.6 pour cent sur 300 s). `aide` a été vu dans la liste des processus à 06:29. La première exécution a pris 34 minutes pour ses tours et la deuxième 21 (`research/2027-01-01-0.1.49/measurement/`) |

En millisecondes, moins est mieux ; première exécution :

| Requête après une modification de | 0.1.48 | 0.1.48, copie | 0.1.49 | 0.1.49, copie |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | 6.093 (5.651 à 6.433) | 6.088 (5.657 à 6.505) | 6.109 (5.610 à 6.344) | 6.099 (5.638 à 6.677) |
| 59 lignes | 7.574 (7.112 à 7.771) | 7.566 (7.106 à 7.899) | 7.571 (7.112 à 7.843) | 7.561 (7.197 à 8.051) |
| 196 lignes | 33.203 (32.369 à 36.029) | 33.106 (32.063 à 34.164) | 33.213 (32.587 à 34.699) | 33.128 (32.381 à 35.039) |
| un module, page et module de 101 lignes | 21.920 (21.419 à 22.781) | 21.927 (21.576 à 22.635) | 21.925 (21.690 à 22.791) | 21.897 (21.527 à 22.927) |
| la page d'un projet avec un crate | 6.960 (6.443 à 7.333) | 6.927 (6.446 à 7.253) | 7.013 (6.506 à 7.405) | 6.881 (6.446 à 7.313) |

Deuxième exécution :

| Requête après une modification de | 0.1.48 | 0.1.48, copie | 0.1.49 | 0.1.49, copie |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | 5.759 (5.670 à 6.262) | 5.796 (5.650 à 6.429) | 5.781 (5.624 à 6.475) | 5.754 (5.706 à 6.279) |
| 59 lignes | 7.273 (7.095 à 7.834) | 7.304 (7.112 à 7.916) | 7.264 (7.024 à 7.957) | 7.277 (7.007 à 8.172) |
| 196 lignes | 33.816 (33.102 à 36.065) | 33.822 (33.023 à 37.056) | 33.843 (32.701 à 36.636) | 33.618 (33.096 à 35.108) |
| un module, page et module de 101 lignes | 22.779 (22.280 à 23.341) | 22.883 (21.853 à 23.396) | 22.818 (22.267 à 23.654) | 22.740 (22.306 à 23.215) |
| la page d'un projet avec un crate | 6.621 (6.282 à 7.022) | 6.669 (6.379 à 7.269) | 6.688 (6.455 à 7.219) | 6.608 (6.435 à 8.418) |

Écarts des médianes en pour cent, première exécution et deuxième exécution :

| Requête après une modification de | 0.1.48, sa copie contre elle | 0.1.49, sa copie contre elle | 0.1.49 contre 0.1.48 | 0.1.49 contre la copie de la 0.1.48 |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | -0.08 et +0.64 | -0.16 et -0.47 | +0.26 et +0.38 | +0.34 et -0.26 |
| 59 lignes | -0.11 et +0.43 | -0.13 et +0.18 | -0.04 et -0.12 | +0.07 et -0.55 |
| 196 lignes | -0.29 et +0.02 | -0.26 et -0.66 | +0.03 et +0.08 | +0.32 et +0.06 |
| un module, page et module de 101 lignes | +0.03 et +0.46 | -0.13 et -0.34 | +0.02 et +0.17 | -0.01 et -0.28 |
| la page d'un projet avec un crate | -0.47 et +0.72 | -1.88 et -1.20 | +0.76 et +1.01 | +1.24 et +0.28 |

- **Le contrôle tient pour les cinq, dans les deux exécutions.** Les deux fichiers de chaque version
  se trouvent à au plus 1.88 pour cent l'un de l'autre (la page avec un crate, 0.1.49), et à au plus
  0.72 pour cent pour les quatre autres ; chaque plage se chevauche. Dans la section de la 0.1.48,
  les deux mêmes exécutions, sous la charge d'un autre utilisateur, n'avaient pas tenu.
- **Aucune différence entre la 0.1.48 et la 0.1.49 n'est montrée.** La 0.1.49 se trouve entre 0.12
  pour cent en dessous et 1.01 pour cent au-dessus de la 0.1.48, et entre 0.55 pour cent en dessous
  et 1.24 pour cent au-dessus de la copie de la 0.1.48 : à l'intérieur de l'écart d'un programme à
  lui-même.
- **La pression du disque n'a pas déplacé les médianes des requêtes**, pour autant que le contrôle
  le montre. Elle a allongé les tours de la première exécution, qui démarrent chacun trois serveurs,
  et les deux exécutions sont données avec elle.
- **Une exécution avant le redémarrage de la machine est incomplète :** la première de cette forme a
  commencé à 04:48 sous le noyau 7.0.0-48-generic et a été coupée par le redémarrage de la machine
  après 20 de ses 30 tours, sous une pression du disque de 25 à 40 pour cent sur 60 s. Elle ne porte
  aucun nombre ici.

### La requête après une modification, programmes et dossiers croisés, dans la 0.1.49

Le plan croisé de la section de la 0.1.48, inchangé : quatre programmes et quatre places, une place
étant un dossier de cache et les dossiers des pages ; huit carrés latins, de sorte qu'en 32 tours
chaque programme a tourné 8 fois à chaque place ; l'ordre tiré avec la graine 20270107, notée avant
; un carré qui ne compte pas ; un serveur redémarré pour chaque page. Pour compter comme preuve :
les deux paires aux mêmes octets à au plus 2 pour cent l'une de l'autre avec des plages qui se
chevauchent, pour 7 lignes, 196 lignes et le module. 2027-01-02, de 11:21 à 11:54, après le
redémarrage de la machine. **Cette exécution se trouvait sous une charge étrangère qui était
revenue, et sa condition ne tient pas :** la charge de l'autre utilisateur est revenue à 11:18, la
charge était de 5.0 à 21.3 pendant l'exécution, et à partir d'environ 11:40 la vérification
quotidienne du système a de nouveau chargé le disque, avec une pression de 4.5 à 47.7 pour cent sur
60 s (`research/2027-01-01-0.1.49/measurement/crossed.txt`). Elle n'a pas été répétée : les deux
exécutions à tour de rôle plus haut tiennent leur contrôle, et le plan croisé avait été fait pour le
cas où elles ne le tenaient pas.

La médiane de 32 tours avec le plus bas et le plus haut, en millisecondes, moins est mieux :

| Requête après une modification de | 0.1.48 | 0.1.48, copie | 0.1.49 | 0.1.49, copie |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | 6.268 (5.412 à 6.840) | 6.209 (5.813 à 7.281) | 6.245 (5.443 à 9.804) | 6.258 (5.360 à 7.240) |
| 59 lignes | 7.764 (7.024 à 8.609) | 7.744 (6.962 à 8.842) | 7.744 (6.994 à 11.386) | 7.701 (6.947 à 8.903) |
| 196 lignes | 33.685 (32.472 à 46.813) | 33.819 (31.305 à 38.968) | 34.360 (32.411 à 44.448) | 33.653 (29.520 à 42.437) |
| un module, page et module de 101 lignes | 22.926 (21.781 à 27.502) | 22.538 (20.418 à 32.794) | 22.882 (21.845 à 30.910) | 22.557 (21.555 à 32.765) |
| la page d'un projet avec un crate | 7.142 (6.382 à 8.244) | 7.183 (6.183 à 8.993) | 7.154 (6.156 à 8.189) | 7.152 (6.366 à 10.030) |

Écarts des médianes en pour cent :

| Requête après une modification de | 0.1.48, sa copie contre elle | 0.1.49, sa copie contre elle | 0.1.49 contre 0.1.48 | 0.1.49, copie, contre 0.1.48, copie | 0.1.49, copie, contre 0.1.48 | 0.1.49 contre 0.1.48, copie |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 lignes | -0.94 | +0.21 | -0.37 | +0.79 | -0.16 | +0.58 |
| 59 lignes | -0.26 | -0.56 | -0.26 | -0.56 | -0.81 | +0.00 |
| 196 lignes | +0.40 | -2.06 | +2.00 | -0.49 | -0.09 | +1.60 |
| un module, page et module de 101 lignes | -1.69 | -1.42 | -0.19 | +0.08 | -1.61 | +1.53 |
| la page d'un projet avec un crate | +0.57 | -0.03 | +0.17 | -0.43 | +0.14 | -0.40 |

La médiane des 32 tours qu'a vus chaque place, sur les quatre programmes :

| Requête après une modification de | place 0 | place 1 | place 2 | place 3 | le plus haut contre le plus bas, pour cent |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 lignes | 6.262 | 6.291 | 6.237 | 6.250 | 0.87 |
| 59 lignes | 7.725 | 7.726 | 7.771 | 7.764 | 0.60 |
| 196 lignes | 33.895 | 33.699 | 34.061 | 34.030 | 1.07 |
| un module, page et module de 101 lignes | 22.699 | 22.609 | 22.889 | 22.717 | 1.24 |
| la page d'un projet avec un crate | 7.170 | 7.142 | 7.056 | 7.217 | 2.28 |

- **Le contrôle ne tient pas pour 196 lignes :** les deux fichiers de la 0.1.49 se trouvent à 2.06
  pour cent l'un de l'autre, 34.360 et 33.653 ms, là où les deux fichiers de la 0.1.48 se trouvent à
  0.40 pour cent l'un de l'autre. Pour 7 lignes, les paires se trouvent à 0.94 et 0.21 pour cent
  l'une de l'autre et pour le module à 1.69 et 1.42 pour cent. Selon la condition fixée, l'exécution
  est une exécution de recherche.
- **La 0.1.49 contre la 0.1.48 :** entre 1.61 pour cent en dessous et 2.00 pour cent au-dessus, sur
  les quatre appariements d'un fichier d'une version avec un fichier de l'autre : à l'intérieur de
  l'écart de la 0.1.49 à elle-même dans cette exécution. Elle ne montre aucune différence et n'en
  exclut aucune sous environ 2 pour cent.
- **Les places** diffèrent d'au plus 1.24 pour cent pour les trois pages de la condition et de 2.28
  pour cent pour la page avec un crate.

### La mesure complète de la 0.1.49

Chaque phase de `measure.py` a tourné deux fois, chaque fois dans un checkout créé de nouveau pour
elle avec un dossier de cache à elle, sur `413cefbf`, dont le `src` est celui du candidat : un
contrôle de 06:51 à 07:25 et la mesure de 07:32 à 09:00, puis un contrôle de 09:02 à 09:35 et la
mesure de 09:35 à 11:21 le 2027-01-02, tous après le redémarrage de la machine. Les programmes sont
la 0.1.48 telle qu'installée depuis crates.io et la 0.1.49 depuis sa crate empaquetée, sur des
chemins de même longueur ; le contrôle est la 0.1.48 contre une copie de son fichier. Lancée par
`research/2026-12-30-0.1.47/measurement/measure047.py` avec `--load 24`, comme pour la 0.1.47 et la
0.1.48 ; aucune exécution n'a eu à attendre cette charge. Le journal nomme ce que d'autres processus
ont utilisé dans chaque exécution : 0.09 à 3.11 processeurs dans les 30 exécutions de la première
mesure et 0.62 à 4.72 dans les 12 exécutions de son contrôle ; 0.09 à 4.01 dans les 12 exécutions du
deuxième contrôle. **La deuxième mesure s'est terminée sous une charge étrangère :** ses 20
premières exécutions ont vu 0.09 à 3.02 processeurs utilisés par d'autres, et ses dix dernières, de
11:18 à 11:21, 4.76 à 19.25, à une charge allant jusqu'à 22.19. Ces dix sont la troisième exécution
de l'interface et les trois exécutions chacune du playground, du projet avec un crate et des
instances ; aucune d'elles n'est dans les tableaux ci-dessous, et là où elles entrent dans une plage
plus bas, cette plage est donnée pour la première mesure seule.

Avec trois exécutions, le contrôle tient pour 10 des 25 lignes dans la première mesure et pour 12
dans la deuxième avec les bibliothèques retirées du cache de pages avant chaque exécution, et pour
19 et 18 avec les bibliothèques écrites de nouveau. Une ligne dont le contrôle ne tient pas est une
exécution de recherche, quoi qu'elle montre ; sur une machine presque sans charge étrangère, c'est
encore plus de la moitié des lignes avec les bibliothèques retirées, pour la plupart les requêtes de
0.15 à 0.5 ms : les mêmes octets s'y trouvent jusqu'à 18.6 pour cent l'un de l'autre (`waiting.rs`
dans la première mesure). La médiane des médianes de trois exécutions à tour de rôle avec la plus
basse et la plus haute, en millisecondes, moins est mieux, bibliothèques retirées ; la première
mesure :

| Mesure | Échantillons | 0.1.48, médiane de trois exécutions | 0.1.49, médiane de trois exécutions | 0.1.49 contre 0.1.48, pour cent | le même programme deux fois, pour cent | compte comme |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| du démarrage du processus à l'ouverture du port | 20 | 7.486 (7.064 à 7.548) | 7.138 (7.083 à 7.144) | -4.6 | -3.7 | exécution de recherche |
| première requête d'un processus neuf | 20 | 41.294 (34.593 à 41.975) | 34.913 (34.591 à 36.191) | -15.5 | -2.0 | preuve¹ |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.175 (0.167 à 0.190) | 0.190 (0.151 à 0.206) | +8.6 | -4.1 | exécution de recherche |
| requête après une modification, 7 lignes | 300 | 6.514 (6.496 à 6.627) | 6.558 (6.345 à 6.569) | +0.7 | -0.3 | preuve |
| requête après une modification, 59 lignes | 300 | 8.224 (8.126 à 8.283) | 8.245 (8.072 à 8.270) | +0.3 | -0.1 | preuve |
| requête après une modification, erreur de type | 300 | 10.653 (10.652 à 10.747) | 10.580 (10.138 à 10.640) | -0.7, plages séparées | +0.7 | preuve |
| requête fib(27) interprétée | 30 | 32.767 (32.539 à 33.026) | 31.471 (31.464 à 32.509) | -4.0, plages séparées | +2.1 | exécution de recherche |
| fib(27) en Rust natif, dans le processus | 300 | 0.548 (0.533 à 0.562) | 0.561 (0.550 à 0.565) | +2.4 | +0.0 | preuve |
| requête arrêtée par la limite de pas | 10 | 500.750 (498.888 à 502.737) | 490.051 (487.653 à 494.233) | -2.1, plages séparées | -0.6 | preuve |
| requête après une modification, 196 lignes | 300 | 36.627 (36.046 à 37.035) | 36.317 (35.871 à 36.594) | -0.8 | +0.2 | preuve |
| requête après une modification d'un module, 101 lignes | 300 | 25.338 (25.137 à 26.095) | 25.312 (24.576 à 25.317) | -0.1 | +0.7 | preuve |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 144.784 (133.569 à 155.947) | 155.921 (144.837 à 157.120) | +7.7 | -8.4 | exécution de recherche |
| formulaire pour une affaire déjà stockée | 300 | 0.440 (0.438 à 0.448) | 0.429 (0.418 à 0.436) | -2.5, plages séparées | -2.2 | exécution de recherche |
| liste lue depuis le stockage | 300 | 0.416 (0.396 à 0.428) | 0.394 (0.393 à 0.394) | -5.3, plages séparées | -9.1 | exécution de recherche |
| `doubled.rs` | 2,000 | 0.166 (0.163 à 0.184) | 0.166 (0.159 à 0.185) | +0.0 | +14.0 | exécution de recherche |
| `numbers.rs` | 2,000 | 0.461 (0.457 à 0.500) | 0.451 (0.450 à 0.495) | -2.2 | -6.7 | exécution de recherche |
| `shapes.rs` | 2,000 | 0.378 (0.370 à 0.379) | 0.372 (0.370 à 0.410) | -1.6 | -8.6 | exécution de recherche |
| `collections.rs` | 2,000 | 1.031 (1.019 à 1.036) | 1.021 (1.018 à 1.093) | -1.0 | -5.5 | exécution de recherche |
| `abstractions.rs` | 2,000 | 0.387 (0.374 à 0.389) | 0.383 (0.378 à 0.390) | -1.0 | -3.8 | exécution de recherche |
| `system.rs` | 2,000 | 0.483 (0.480 à 0.486) | 0.487 (0.484 à 0.493) | +0.8 | -8.1, plages séparées | exécution de recherche |
| `waiting.rs` | 2,000 | 0.250 (0.221 à 0.259) | 0.225 (0.224 à 0.233) | -10.0 | -18.6 | exécution de recherche |
| `details.rs` | 2,000 | 0.826 (0.802 à 0.844) | 0.800 (0.798 à 0.815) | -3.1 | +2.8 | exécution de recherche |
| `math.rs` | 2,000 | 3.264 (3.168 à 3.366) | 3.128 (3.110 à 3.159) | -4.2, plages séparées | +0.6 | preuve |
| `integers.rs` | 2,000 | 8.425 (8.307 à 8.471) | 8.443 (8.292 à 8.462) | +0.2 | +0.7 | preuve |
| `vorgaenge.rs` avec `records.rs` | 2,000 | 0.328 (0.320 à 0.343) | 0.337 (0.331 à 0.338) | +2.7 | -5.6 | exécution de recherche |

¹ Le contrôle tient, mais l'écart ne vient pas de la version : la première requête d'un processus
neuf a deux niveaux dans ces tableaux, environ 34.6 à 36.2 ms et environ 40.3 à 42.0 ms. Ici, deux
des trois exécutions de la 0.1.48 se trouvaient au niveau le plus haut ; dans la deuxième mesure,
c'étaient deux des trois exécutions de la 0.1.49.

La deuxième mesure :

| Mesure | Échantillons | 0.1.48, médiane de trois exécutions | 0.1.49, médiane de trois exécutions | 0.1.49 contre 0.1.48, pour cent | le même programme deux fois, pour cent | compte comme |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| du démarrage du processus à l'ouverture du port | 20 | 7.114 (7.060 à 7.168) | 7.403 (7.054 à 7.698) | +4.1 | -1.7 | preuve² |
| première requête d'un processus neuf | 20 | 35.223 (34.318 à 35.957) | 40.324 (35.489 à 40.542) | +14.5 | +2.5 | exécution de recherche |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.194 (0.153 à 0.206) | 0.190 (0.189 à 0.210) | -2.1 | -15.5 | exécution de recherche |
| requête après une modification, 7 lignes | 300 | 6.556 (6.482 à 6.571) | 6.463 (6.461 à 6.601) | -1.4 | -2.2 | exécution de recherche |
| requête après une modification, 59 lignes | 300 | 8.264 (8.222 à 8.268) | 8.252 (8.233 à 8.290) | -0.1 | -0.1 | preuve |
| requête après une modification, erreur de type | 300 | 10.654 (10.643 à 10.803) | 10.623 (10.369 à 10.718) | -0.3 | -0.1 | preuve |
| requête fib(27) interprétée | 30 | 32.810 (32.621 à 33.240) | 31.577 (31.152 à 31.767) | -3.8, plages séparées | -2.6 | exécution de recherche |
| fib(27) en Rust natif, dans le processus | 300 | 0.559 (0.544 à 0.575) | 0.553 (0.537 à 0.575) | -1.1 | +2.1 | exécution de recherche |
| requête arrêtée par la limite de pas | 10 | 507.737 (495.259 à 510.564) | 488.353 (488.145 à 488.655) | -3.8, plages séparées | -1.4 | preuve |
| requête après une modification, 196 lignes | 300 | 36.503 (36.115 à 36.812) | 36.499 (36.224 à 36.788) | -0.0 | +1.1 | preuve |
| requête après une modification d'un module, 101 lignes | 300 | 25.211 (25.194 à 25.275) | 25.223 (25.202 à 25.388) | +0.0 | +1.6 | preuve |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 166.850 (133.955 à 167.046) | 167.250 (155.888 à 168.582) | +0.2 | -0.0 | preuve |
| formulaire pour une affaire déjà stockée | 300 | 0.423 (0.421 à 0.424) | 0.431 (0.431 à 0.452) | +1.9, plages séparées | +3.6 | exécution de recherche |
| liste lue depuis le stockage | 300 | 0.393 (0.391 à 0.436) | 0.388 (0.381 à 0.427) | -1.3 | +5.6 | exécution de recherche |
| `doubled.rs` | 2,000 | 0.171 (0.170 à 0.172) | 0.191 (0.188 à 0.194) | +11.7, plages séparées | +3.6 | exécution de recherche |
| `numbers.rs` | 2,000 | 0.451 (0.446 à 0.500) | 0.454 (0.446 à 0.465) | +0.7 | +0.9, plages séparées | exécution de recherche |
| `shapes.rs` | 2,000 | 0.377 (0.371 à 0.416) | 0.364 (0.364 à 0.372) | -3.4 | -2.9 | exécution de recherche |
| `collections.rs` | 2,000 | 1.077 (1.027 à 1.089) | 1.022 (1.016 à 1.097) | -5.1 | +0.6 | preuve |
| `abstractions.rs` | 2,000 | 0.381 (0.378 à 0.383) | 0.382 (0.381 à 0.387) | +0.3 | -1.3 | preuve |
| `system.rs` | 2,000 | 0.487 (0.482 à 0.529) | 0.484 (0.479 à 0.492) | -0.6 | -0.2 | preuve |
| `waiting.rs` | 2,000 | 0.257 (0.229 à 0.264) | 0.228 (0.226 à 0.254) | -11.3 | -5.2 | exécution de recherche |
| `details.rs` | 2,000 | 0.809 (0.801 à 0.824) | 0.824 (0.794 à 0.849) | +1.9 | -0.4 | preuve |
| `math.rs` | 2,000 | 3.267 (3.240 à 3.271) | 3.224 (3.214 à 3.339) | -1.3 | -2.3 | exécution de recherche |
| `integers.rs` | 2,000 | 8.479 (8.248 à 8.546) | 8.778 (8.588 à 8.993) | +3.5, plages séparées | -0.5 | preuve |
| `vorgaenge.rs` avec `records.rs` | 2,000 | 0.379 (0.360 à 0.379) | 0.352 (0.348 à 0.353) | -7.1, plages séparées | +8.7 | exécution de recherche |

² Le contrôle tient, mais la ligne ne montre aucun sens : la même ligne indique -4.6 pour cent dans
la première mesure, où son contrôle ne tient pas, et +0.1 et -1.3 pour cent avec les bibliothèques
écrites.

- **fib(27) se trouve sous la 0.1.48 dans les quatre tableaux,** 1.4 à 4.0 pour cent, avec des
  plages séparées, comme dans les tours plus haut ; le contrôle de cette forme tient pour lui dans
  les deux tableaux avec les bibliothèques écrites (0.4 et 0.5 pour cent entre les mêmes octets) et
  pas dans les deux avec les bibliothèques retirées (2.1 et 2.6 pour cent). La requête arrêtée par
  la limite de pas se trouve 1.6 à 3.8 pour cent en dessous, et son contrôle tient dans les quatre
  tableaux (0.6 à 2.0 pour cent). Ni l'un ni l'autre n'est appelé un gain : `src` est inchangé sur
  ce chemin, et aucune cause n'a été cherchée.
- **La première requête d'un processus neuf a deux niveaux et ne montre aucun sens.** Avec les
  bibliothèques retirées, une exécution se trouve à environ 35 ms ou à environ 41 ms, et les lignes
  indiquent -15.5 et +14.5 pour cent parce que le niveau le plus haut est tombé sur la 0.1.48 dans
  la première mesure et sur la 0.1.49 dans la deuxième : elles ne disent rien des versions. Avec les
  bibliothèques écrites, elles indiquent +1.0 pour cent avec des plages séparées, 33.099 à côté de
  32.770 ms, là où le contrôle se trouvait à 1.8 pour cent, et +0.6 pour cent, 34.238 à côté de
  34.039 ms, là où le contrôle ne tient pas. Les 2.1 à 2.6 pour cent que la section de la 0.1.48 a
  trouvés face à la 0.1.47 ne sont ni confirmés ni réfutés par cela. M20 dans `CONTRIBUTING.md`
  reste ouvert, et les deux niveaux, dont la cause n'est pas connue, en sont la nouvelle partie.
- **Les requêtes après une modification ne montrent aucune différence :** pour 7 lignes +0.7, -0.5,
  -1.4 et +0.8 pour cent sur les quatre tableaux, pour 196 lignes -0.8, -0.7, -0.0 et -0.1 pour
  cent, pour le module -0.1, +0.7, +0.0 et -0.7 pour cent. Le blocage du disque et les deux niveaux
  que la section de la 0.1.48 décrit pour ces lignes ne sont pas apparus.
- **Du démarrage du processus à l'ouverture du port :** -4.6 et +4.1 pour cent avec les
  bibliothèques retirées, +0.1 et -1.3 pour cent avec elles écrites, 7.009 à 7.486 ms dans chaque
  médiane. Aucun sens.
- **Avec les bibliothèques écrites de nouveau avant chaque exécution,** les tableaux sont
  `table-a-written.txt` et `table-b-written.txt` à côté de la sortie brute.

Les phases qui mesurent un seul programme n'ont pas de deuxième bras et donc pas de contrôle. La
première mesure a tourné presque sans charge étrangère et la fin de la deuxième sous elle, comme dit
plus haut :

- **`endurance`, six exécutions :** une préparation de 196 lignes prend 35.7 à 36.4 ms en médiane
  avec un client et 36.0 à 38.4 ms avec quatre clients sur quatre pages, et 99.3 à 103.6 ms pendant
  que chaque processeur est occupé. Après 5,001 préparations d'un client, le processus d'analyse
  tient 52.4 à 63.6 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes dans les deux mesures, le processus
  d'analyse 106.2 et 113.3 MiB avec la 0.1.49 et 107.0 et 105.9 MiB avec la 0.1.48.
- **La longue exécution, quatre clients sur quatre pages :** 100,000 préparations avec la 0.1.49 et
  20,000 avec la 0.1.48, comme le fait la phase. Après 20,000 préparations, le serveur et ses quatre
  processus d'analyse tiennent 227.5 et 238.0 MiB de mémoire anonyme avec la 0.1.49 à côté de 222.9
  et 220.2 MiB avec la 0.1.48 dans les deux mêmes mesures : 2 et 8 pour cent de plus, les deux
  valeurs de la 0.1.49 se trouvant à 10.5 MiB l'une de l'autre et celles de la 0.1.48 à 2.7 MiB ; la
  valeur la plus haute de la 0.1.48 dans la première mesure était de 239.1 MiB, à 12,000
  préparations. Deux exécutions de chaque version ne montrent pas de différence et n'en excluent pas
  non plus. Après 100,000 préparations, la 0.1.49 tient 246.2 et 252.3 MiB, avec la valeur la plus
  haute à la fin dans la première mesure et 253.7 MiB à 96,000 dans la deuxième. La 0.1.48 n'a pas
  tourné aussi loin ici ; sa section donne 235.0 et 248.8 MiB, mesurés sous un autre noyau et sous
  la charge étrangère, et les deux ne peuvent pas être mis côte à côte. Ouvert comme M21 dans
  `CONTRIBUTING.md`.
- **L'interface, trois exécutions de la première mesure :** la première requête après une
  modification de la page de 8 lignes prend 6.072 à 7.050 ms en médiane sur les quatre voies, avec
  une exécution de l'interface sur HTTP à 12.468 ms ; de la page de 196 lignes 33.446 à 35.639 ms,
  avec une exécution par MCP sur l'entrée standard à 46.201 ms. Dans la deuxième mesure, dont la
  troisième exécution se trouvait sous la charge étrangère, les plages sont de 5.865 à 41.959 ms et
  de 34.241 à 44.562 ms.
- **Le playground, trois exécutions de 15 sessions dans la première mesure :** un enregistrement
  jusqu'à ce que l'aperçu le montre prend 21.49 à 21.69 ms en médiane ; les deux processus d'une
  session tiennent 133.6 à 133.7 MiB après son premier aperçu, là où la section de la 0.1.48 donne
  133.4 à 133.6 MiB. Mesuré avec la compilation release du checkout, comme le fait la phase. Sous la
  charge étrangère de la deuxième mesure : 20.60 à 22.92 ms.
- **Un projet avec un crate, trois exécutions dans la première mesure :** le premier démarrage
  prépare les dépendances en 375 à 516 ms, les démarrages suivants prennent 132.84 à 136.73 ms ; la
  requête après une modification de la page prend 6.68 à 7.24 ms en médiane, après une modification
  de `Cargo.toml` 133.08 à 137.00 ms. Avec un paquet qui a d'autres vérifications des dépassements,
  la première préparation prend 696 à 707 ms, les démarrages suivants 250.64 à 258.41 ms et la
  requête après une modification de `Cargo.toml` 249.06 à 252.19 ms. Sous la charge étrangère de la
  deuxième mesure, les mêmes lignes indiquent 599 à 933 ms, 150.76 à 395.29 ms, 8.49 à 9.17 ms et
  167.63 à 176.59 ms, et elles ne disent rien de la version. **Non mesuré à part :** ce que coûtent,
  à la première préparation d'un serveur, la nouvelle vérification du dossier d'un projet et la
  suppression des exécutions des serveurs terminés ; elles se trouvent à l'intérieur de ces lignes,
  qui n'ont pas de deuxième bras.

### Le démarrage de la 0.1.49

La phase `pause`, 15 démarrages par pause avant la première requête, médianes en millisecondes,
moins est mieux, sans contrôle propre ; dans les deux contrôles, les deux fichiers de la 0.1.48 ont
donné 34.4 et 31.9 ms et 33.2 et 34.5 ms sans pause et 21.2 à 23.4 ms avec une pause :

| Pause avant la première requête, s | 0.1.48, première mesure | 0.1.49, première mesure | 0.1.48, deuxième mesure | 0.1.49, deuxième mesure |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 35.0 | 37.3 | 34.5 | 34.4 |
| 0.2 | 23.1 | 23.1 | 22.9 | 23.1 |
| 0.5 | 23.1 | 23.2 | 23.3 | 22.8 |
| 1.0 | 23.2 | 23.1 | 23.1 | 23.0 |

Sans pause, la 0.1.49 indique 37.3 à côté de 35.0 ms dans la première mesure et 34.4 à côté de 34.5
ms dans la deuxième, et les deux fichiers de la 0.1.48 se trouvaient à 2.5 ms l'un de l'autre dans
le premier contrôle. Aucune différence entre les versions n'est montrée.

## 0.1.48

La 0.1.48 permet à une page d'attendre un temps sous Linux (`thread::sleep`, `park_timeout`,
`Condvar::wait_timeout`, `recv_timeout`), répond à `available_parallelism`, et écrit la ligne de
`cache prune` avant de supprimer un dossier. Rien de cela ne se trouve sur le chemin d'une requête
qui n'attend pas. Mesurée le 2026-12-31 avec le programme installé depuis la crate empaquetée,
2,894,088 octets (sha256 `e5591899024984dd`, les mêmes octets depuis le checkout et depuis
`cargo install --path`), face à la 0.1.47 telle qu'installée depuis crates.io, 2,872,176 octets
(sha256 `4c8659e5772fe3b7`).

**La machine n'était pas calme, comme pour la 0.1.47, et aucun nombre de cette section ne peut être
comparé à un nombre d'une section antérieure à la 0.1.47.** Un autre utilisateur de la machine a
fait tourner une charge constante d'environ 16 sur 32 processeurs logiques pendant toute la
journée ; la charge était de 17.6 à 25.7 pendant les tours à tour de rôle de l'après-midi et la
pression du disque de 4.4 à 16.4 pour cent sur 300 s, plus haute que la veille ; l'exécution croisée
du soir avait une charge de 16.1 à 17.8 et presque aucune pression du disque, et la mesure complète
entre les deux est décrite avec ses propres nombres. Une comparaison compte d'après le contrôle dans
la mesure elle-même, comme dans la section de la 0.1.47 : les mêmes octets tournent sous forme de
deux fichiers, et les deux se trouvent à au plus 2 pour cent l'un de l'autre avec des plages qui se
chevauchent. Et d'après la règle que cette version est la première à suivre (`CONTRIBUTING.md`,
« Profiles ») : un contrôle est un tirage, donc une différence que nomme un document est mesurée
dans deux exécutions avec des dossiers créés de nouveau.

### Les programmes installés à tour de rôle dans la 0.1.48

| | |
| --- | --- |
| Date | 2026-12-31, de 14:52 à 15:00 et de 15:00 à 15:08 |
| Matériel | la machine de test Linux, voir « Comment mesurer » |
| Programmes | la 0.1.40 et la 0.1.47 telles qu'installées depuis crates.io ; une copie du fichier de la 0.1.47 ; la 0.1.48 installée depuis sa crate empaquetée hors du checkout ; une copie de son fichier ; chacun copié vers un chemin de même longueur |
| Charge | `fib(27)`, 30 requêtes ; 5 requêtes que la limite de pas termine ; 300 requêtes de `/vorgaenge?status=offen` (`vorgaenge.rs` avec `records.rs`) ; chaque programme redémarré à chaque tour |
| Exécutions | deux exécutions avec des dossiers créés de nouveau, chacune avec un tour qui ne compte pas et 15 tours dans un ordre tiré de nouveau à chaque tour (graines 20261231 et 20270101, notées avant) ; la médiane des médianes des tours, pour fib(27) avec le tour le plus bas et le plus haut |
| La machine | charge étrangère constante : 17.9 à 22.1 dans la première exécution, 17.9 à 22.6 dans la deuxième ; pression du disque de 10.3 à 16.4 et de 9.0 à 10.7 pour cent sur 300 s (`research/2026-12-30-0.1.48/measurement/`) |

En millisecondes, moins est mieux :

| Programme | fib(27), première exécution | deuxième exécution | limite de pas, première exécution | deuxième exécution | `vorgaenge.rs`, première exécution | deuxième exécution |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 telle qu'installée | 32.972 (32.700 à 36.607) | 32.858 (32.684 à 48.942) | 510.640 | 508.179 | 0.477 | 0.475 |
| 0.1.47 telle qu'installée | 33.967 (33.445 à 42.267) | 33.960 (33.302 à 47.552) | 522.509 | 522.178 | 0.477 | 0.477 |
| 0.1.47, une copie du même fichier | 33.799 (33.467 à 47.634) | 33.829 (33.399 à 50.761) | 520.960 | 521.617 | 0.478 | 0.482 |
| 0.1.48 depuis sa crate empaquetée | 32.957 (32.650 à 44.840) | 32.871 (32.622 à 48.757) | 509.118 | 513.030 | 0.475 | 0.475 |
| 0.1.48, une copie du même fichier | 32.977 (32.616 à 46.204) | 32.927 (32.591 à 34.420) | 510.972 | 509.588 | 0.477 | 0.475 |

- **Le contrôle tient dans les deux exécutions.** Les deux fichiers de la 0.1.47 se trouvent à 0.5
  et 0.4 pour cent l'un de l'autre pour fib(27) et à 0.3 et 0.1 pour cent pour la limite de pas ;
  les deux fichiers de la 0.1.48 se trouvent à 0.06 et 0.17 pour cent l'un de l'autre pour fib(27)
  et à 0.4 et 0.7 pour cent pour la limite de pas. Toutes les plages se chevauchent.
- **fib(27) :** la 0.1.48 se trouve 3.0 et 3.2 pour cent sous la 0.1.47 telle qu'installée, dans les
  deux exécutions, et à 0.05 pour cent près de la version fixe 0.1.40 (0.05 en dessous et 0.04
  au-dessus). C'est sous le seuil de 4 pour cent, et ce n'est pas appelé un gain : rien dans la
  0.1.48 ne change ce chemin, et la section « Ce que vaut la longueur d'un texte dans le programme »
  montre des compilations d'une même source qui se trouvent à 1.6 pour cent l'une de l'autre.
- **La requête arrêtée par la limite de pas :** 2.6 et 1.7 pour cent sous la 0.1.47, 0.3 pour cent
  sous la 0.1.40 et 1.0 pour cent au-dessus.
- **La 0.1.47 telle qu'installée depuis crates.io se trouve ici 3.0 et 3.4 pour cent au-dessus de la
  0.1.40 pour fib(27).** La section de la 0.1.47 a mesuré le programme depuis sa crate empaquetée,
  2,872,096 octets, et l'a trouvé 0.2 et 1.2 pour cent au-dessus de la 0.1.40 ; le programme que
  livre crates.io a 2,872,176 octets, et ceci est sa première mesure en tours. Toujours sous 4 pour
  cent, et nommé parce que c'est plus que ce que dit la section de la 0.1.47.
- **`vorgaenge.rs` :** 0.475 à 0.482 ms avec chaque programme, avec les mêmes 9957 pas.
- Des tours isolés se trouvent haut dans les deux exécutions, jusqu'à 50.761 ms pour fib(27) et
  801.156 ms à la limite de pas. Les médianes des tours n'en sont pas déplacées.

### La requête après une modification à tour de rôle dans la 0.1.48

| | |
| --- | --- |
| Date | 2026-12-31, de 15:09 à 15:32 et de 15:33 à 16:11 |
| Programmes | la 0.1.47 telle qu'installée depuis crates.io, une copie de son fichier, la 0.1.48 depuis sa crate empaquetée, une copie de son fichier ; chacun sur un chemin de même longueur |
| Charge | comme dans la section de la 0.1.47 : 100 requêtes après une modification de `doubled.rs` (7 lignes), de `scope.rs` (59 lignes) et de `abstractions.rs` (196 lignes) ; 100 après une modification de `records.rs` à côté de `vorgaenge.rs` ; 20 après une modification de la page du projet de `research/2026-12-04-first-crate/` ; un serveur redémarré pour chacun des trois à chaque tour ; un seul dossier de la page pour tous les programmes, les dossiers de cache avec des noms de même longueur |
| Exécutions | deux exécutions avec des dossiers créés de nouveau, chacune avec un tour qui ne compte pas et 30 tours dans un ordre tiré de nouveau à chaque tour (graines 20261231 et 20270101) ; la médiane des médianes des tours avec le tour le plus bas et le plus haut |
| La machine | charge étrangère constante de 17.6 à 25.7 dans la première exécution et de 18.1 à 22.3 dans la deuxième ; pression du disque de 4.4 à 9.0 et de 5.3 à 10.1 pour cent sur 300 s (`research/2026-12-30-0.1.48/measurement/`) |

En millisecondes, moins est mieux ; première exécution :

| Requête après une modification de | 0.1.47 | 0.1.47, copie | 0.1.48 | 0.1.48, copie |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | 6.238 (5.525 à 8.105) | 6.837 (5.706 à 8.378) | 6.626 (5.347 à 8.509) | 6.467 (5.703 à 7.918) |
| 59 lignes | 7.718 (6.685 à 10.099) | 8.105 (7.147 à 10.802) | 7.893 (6.907 à 10.800) | 7.912 (6.937 à 10.122) |
| 196 lignes | 34.393 (28.585 à 44.378) | 36.573 (30.346 à 48.359) | 35.478 (29.028 à 46.297) | 35.898 (29.569 à 45.470) |
| un module, page et module de 101 lignes | 23.852 (19.516 à 29.084) | 24.750 (21.150 à 30.453) | 24.598 (20.929 à 60.544) | 24.973 (20.631 à 30.468) |
| la page d'un projet avec un crate | 7.140 (6.271 à 9.705) | 7.271 (6.553 à 9.547) | 7.221 (6.302 à 9.170) | 7.206 (6.407 à 9.501) |

Deuxième exécution :

| Requête après une modification de | 0.1.47 | 0.1.47, copie | 0.1.48 | 0.1.48, copie |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | 5.999 (5.549 à 6.422) | 6.016 (5.726 à 6.616) | 5.975 (5.647 à 7.086) | 6.014 (5.773 à 7.619) |
| 59 lignes | 7.325 (6.922 à 8.263) | 7.460 (7.117 à 8.863) | 7.489 (6.962 à 9.351) | 7.413 (7.013 à 9.528) |
| 196 lignes | 30.109 (28.351 à 38.982) | 32.194 (29.164 à 41.898) | 32.446 (28.884 à 43.643) | 32.048 (28.927 à 34.122) |
| un module, page et module de 101 lignes | 20.234 (19.420 à 28.833) | 21.309 (19.621 à 27.953) | 20.996 (19.801 à 28.452) | 21.658 (19.744 à 22.615) |
| la page d'un projet avec un crate | 6.701 (6.395 à 8.771) | 6.860 (6.445 à 7.529) | 6.860 (6.345 à 7.888) | 6.852 (6.619 à 7.476) |

Écarts des médianes en pour cent, première exécution et deuxième exécution :

| Requête après une modification de | 0.1.47, sa copie contre elle | 0.1.48, sa copie contre elle | 0.1.48 contre 0.1.47 | 0.1.48 contre la copie de la 0.1.47 |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | +9.60 et +0.28 | -2.40 et +0.65 | +6.22 et -0.40 | -3.09 et -0.68 |
| 59 lignes | +5.01 et +1.84 | +0.24 et -1.01 | +2.27 et +2.24 | -2.62 et +0.39 |
| 196 lignes | +6.34 et +6.92 | +1.18 et -1.23 | +3.15 et +7.76 | -2.99 et +0.78 |
| un module, page et module de 101 lignes | +3.76 et +5.31 | +1.52 et +3.15 | +3.13 et +3.77 | -0.61 et -1.47 |
| la page d'un projet avec un crate | +1.83 et +2.37 | -0.21 et -0.12 | +1.13 et +2.37 | -0.69 et +0.00 |

- **Le contrôle ne tient dans aucune des deux exécutions.** Les deux fichiers de la 0.1.47 se
  trouvent jusqu'à 9.60 pour cent l'un de l'autre dans la première exécution et jusqu'à 6.92 pour
  cent dans la deuxième, et pour 196 lignes dans les deux. Selon la règle, les deux exécutions sont
  des exécutions de recherche.
- **Aucune différence entre la 0.1.47 et la 0.1.48 n'est montrée.** La 0.1.48 se trouve entre 0.40
  pour cent en dessous et 7.76 pour cent au-dessus de la 0.1.47, et entre 3.09 pour cent en dessous
  et 0.78 pour cent au-dessus de la copie de la 0.1.47 : à l'intérieur de l'écart de la 0.1.47 à
  elle-même. Ni gain ni perte n'est affirmé.
- **Ce que ces deux exécutions n'excluent pas :** une différence jusqu'à la taille du contrôle,
  environ 10 pour cent pour les petites pages et environ 7 pour cent pour 196 lignes.
- **Un bras se trouve bas pendant toute une exécution, deux fois le même.** La 0.1.47 telle
  qu'installée se trouve sous sa propre copie pour chaque page dans les deux exécutions. C'est ce
  que décrit M19 dans `CONTRIBUTING.md` : un bras peut porter plusieurs pour cent pendant une
  exécution, ce qui n'est ni ses octets ni ses chemins.

### La requête après une modification, programmes et dossiers croisés, dans la 0.1.48

Parce que les deux exécutions plus haut n'ont pas tenu, une tentative de plus a été fixée avant de
tourner, avec sa lecture et ce qui compterait : un bras est un programme et ses dossiers, donc les
deux ont été croisés. Quatre programmes et quatre places, une place étant un dossier de cache et les
dossiers des pages ; huit carrés latins, de sorte qu'en 32 tours chaque programme a tourné 8 fois à
chaque place ; l'ordre des tours, l'ordre à l'intérieur d'un tour et les carrés tirés avec la graine
20270102, notée avant ; un carré qui ne compte pas, dans lequel chaque programme a préparé sa
bibliothèque à chaque place ; un serveur redémarré pour chaque page comme avant. Pour compter comme
preuve : les deux paires aux mêmes octets à au plus 2 pour cent l'une de l'autre avec des plages qui
se chevauchent, pour 7 lignes, 196 lignes et le module. 2026-12-31, de 22:00 à 22:22, charge
étrangère constante de 16.1 à 17.8, presque aucune pression du disque (au plus 0.1 pour cent sur 60
s), ce que les deux exécutions plus haut n'avaient pas
(`research/2026-12-30-0.1.48/measurement/crossed.txt`).

La médiane de 32 tours avec le plus bas et le plus haut, en millisecondes, moins est mieux :

| Requête après une modification de | 0.1.47 | 0.1.47, copie | 0.1.48 | 0.1.48, copie |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | 5.793 (5.329 à 8.281) | 5.758 (5.427 à 7.336) | 5.814 (5.521 à 7.923) | 5.840 (5.568 à 7.867) |
| 59 lignes | 7.114 (6.704 à 9.817) | 7.099 (6.770 à 8.770) | 7.156 (6.765 à 9.520) | 7.193 (6.810 à 9.634) |
| 196 lignes | 30.271 (28.689 à 43.315) | 30.319 (28.663 à 40.974) | 30.319 (28.832 à 43.849) | 30.474 (28.943 à 44.068) |
| un module, page et module de 101 lignes | 21.097 (19.508 à 28.513) | 21.012 (19.696 à 28.693) | 21.144 (19.797 à 29.862) | 21.123 (19.738 à 29.335) |
| la page d'un projet avec un crate | 6.543 (6.192 à 8.091) | 6.518 (6.323 à 8.618) | 6.542 (6.353 à 8.000) | 6.546 (6.374 à 8.683) |

Écarts des médianes en pour cent :

| Requête après une modification de | 0.1.47, sa copie contre elle | 0.1.48, sa copie contre elle | 0.1.48 contre 0.1.47 | 0.1.48, copie, contre 0.1.47, copie |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | -0.60 | +0.45 | +0.36 | +1.42 |
| 59 lignes | -0.21 | +0.52 | +0.59 | +1.32 |
| 196 lignes | +0.16 | +0.51 | +0.16 | +0.51 |
| un module, page et module de 101 lignes | -0.40 | -0.10 | +0.22 | +0.53 |
| la page d'un projet avec un crate | -0.38 | +0.06 | -0.02 | +0.43 |

La médiane des 32 tours qu'a vus chaque place, sur les quatre programmes :

| Requête après une modification de | place 0 | place 1 | place 2 | place 3 | le plus haut contre le plus bas, pour cent |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 lignes | 5.800 | 5.810 | 5.800 | 5.784 | 0.45 |
| 59 lignes | 7.127 | 7.143 | 7.106 | 7.119 | 0.52 |
| 196 lignes | 30.500 | 30.214 | 30.128 | 30.438 | 1.23 |
| un module, page et module de 101 lignes | 21.196 | 21.033 | 21.017 | 21.175 | 0.85 |
| la page d'un projet avec un crate | 6.544 | 6.555 | 6.528 | 6.520 | 0.54 |

- **Le contrôle tient pour les cinq.** Les deux paires aux mêmes octets se trouvent à au plus 0.60
  pour cent l'une de l'autre, et chaque plage se chevauche.
- **La 0.1.48 contre la 0.1.47 :** entre 0.02 pour cent en dessous et 1.42 pour cent au-dessus, sur
  les quatre appariements d'un fichier d'une version avec un fichier de l'autre. Pour la requête
  après une modification, aucune différence n'est montrée ; l'appariement le plus haut reste sous
  les 2 pour cent fixés comme condition.
- **Aucune place ne se trouve à l'écart :** les quatre places diffèrent d'au plus 1.23 pour cent
  (196 lignes). Dans cette exécution, l'effet de M19 n'est pas apparu, ni avec un programme ni avec
  un dossier ; elle a tourné sans pression sur le disque, elle ne dit donc pas ce qui portait les 6
  à 10 pour cent d'un bras dans les deux exécutions plus haut.

### La mesure complète de la 0.1.48

Chaque phase de `measure.py` a tourné deux fois, chaque fois dans un checkout créé de nouveau pour
elle avec un dossier de cache à elle, sur `eb81b35c` : un contrôle de 17:05 à 17:39 et la mesure de
17:43 à 19:16, puis un contrôle de 19:33 à 20:10 et la mesure de 20:10 à 22:00 le 2026-12-31. Les
programmes sont la 0.1.47 telle qu'installée depuis crates.io et la 0.1.48 depuis sa crate
empaquetée, sur des chemins de même longueur ; le contrôle est la 0.1.47 contre une copie de son
fichier. Lancée par `research/2026-12-30-0.1.47/measurement/measure047.py` avec `--load 24`, comme
pour la 0.1.47. Le journal nomme ce que d'autres processus ont utilisé dans chaque exécution : 13.2
à 15.1 processeurs dans les 30 exécutions de la première mesure et 13.2 à 16.2 dans celles de la
deuxième, 14.5 à 15.2 et 14.1 à 15.3 dans les 12 exécutions de chaque contrôle.

Un premier contrôle à 16:14 s'est terminé au bout de 11 minutes sans un seul tableau : un garde-fou
ajouté aux aides des tests dans cette version avait cassé les deux tests que lance la mesure (voir «
Erreurs » dans le journal des modifications). Ils ont été réparés dans `eb81b35c`, en trois lignes
de deux tests ; le `src` est celui de `a3d7b138`, et le programme mesuré est celui de la crate
empaquetée.

Avec trois exécutions, le contrôle tient pour 10 des 25 lignes dans la première mesure et pour 13
dans la deuxième avec les bibliothèques retirées du cache de pages avant chaque exécution, et pour
13 et 11 avec les bibliothèques écrites de nouveau. Une ligne dont le contrôle ne tient pas est une
exécution de recherche, quoi qu'elle montre. La médiane des médianes de trois exécutions à tour de
rôle avec la plus basse et la plus haute, en millisecondes, moins est mieux, bibliothèques retirées
; la première mesure :

| Mesure | Échantillons | 0.1.47, médiane de trois exécutions | 0.1.48, médiane de trois exécutions | 0.1.48 contre 0.1.47, pour cent | le même programme deux fois, pour cent | compte comme |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| du démarrage du processus à l'ouverture du port | 20 | 7.368 (7.139 à 8.829) | 8.605 (7.253 à 8.649) | +16.8 | +0.4 | preuve¹ |
| première requête d'un processus neuf | 20 | 34.675 (33.704 à 35.495) | 35.410 (34.716 à 35.776) | +2.1 | +0.8 | preuve |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.165 (0.160 à 0.171) | 0.168 (0.167 à 0.175) | +1.8 | +7.0 | exécution de recherche |
| requête après une modification, 7 lignes | 300 | 6.351 (6.157 à 6.357) | 6.417 (6.295 à 6.743) | +1.0 | -1.6 | preuve |
| requête après une modification, 59 lignes | 300 | 7.988 (7.492 à 8.171) | 8.213 (8.042 à 8.642) | +2.8 | -0.7 | preuve |
| requête après une modification, erreur de type | 300 | 10.283 (10.085 à 10.805) | 10.293 (10.257 à 11.130) | +0.1 | -0.7 | preuve |
| requête fib(27) interprétée | 30 | 34.406 (34.311 à 35.773) | 33.149 (32.995 à 33.297) | -3.7, plages séparées | +3.4, plages séparées | exécution de recherche |
| fib(27) en Rust natif, dans le processus | 300 | 0.652 (0.605 à 0.665) | 0.609 (0.606 à 0.658) | -6.6 | -7.5 | exécution de recherche |
| requête arrêtée par la limite de pas | 10 | 533.482 (518.783 à 548.783) | 536.811 (511.464 à 561.557) | +0.6 | +1.1, plages séparées | exécution de recherche |
| requête après une modification, 196 lignes | 300 | 37.054 (31.819 à 37.065) | 39.376 (36.508 à 39.474) | +6.3 | +0.7 | preuve² |
| requête après une modification d'un module, 101 lignes | 300 | 25.570 (22.428 à 25.644) | 26.299 (25.401 à 26.413) | +2.9 | -6.8 | exécution de recherche |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 155.896 (144.906 à 166.846) | 167.013 (155.849 à 167.110) | +7.1 | +27.1 | exécution de recherche |
| formulaire pour une affaire déjà stockée | 300 | 0.423 (0.419 à 0.459) | 0.418 (0.409 à 0.439) | -1.2 | +10.0 | exécution de recherche |
| liste lue depuis le stockage | 300 | 0.402 (0.399 à 0.435) | 0.414 (0.382 à 0.418) | +3.0 | +2.8 | exécution de recherche |
| `doubled.rs` | 2,000 | 0.169 (0.169 à 0.174) | 0.163 (0.153 à 0.186) | -3.6 | -10.6 | exécution de recherche |
| `numbers.rs` | 2,000 | 0.464 (0.457 à 0.476) | 0.445 (0.440 à 0.466) | -4.1 | -3.0 | exécution de recherche |
| `shapes.rs` | 2,000 | 0.376 (0.372 à 0.411) | 0.362 (0.361 à 0.370) | -3.7, plages séparées | -0.5 | preuve |
| `collections.rs` | 2,000 | 1.071 (1.071 à 1.077) | 1.046 (1.042 à 1.067) | -2.3, plages séparées | -1.7 | preuve |
| `abstractions.rs` | 2,000 | 0.390 (0.380 à 0.394) | 0.368 (0.364 à 0.406) | -5.6 | -2.2 | exécution de recherche |
| `system.rs` | 2,000 | 0.502 (0.490 à 0.511) | 0.475 (0.468 à 0.516) | -5.4 | -2.5 | exécution de recherche |
| `waiting.rs` | 2,000 | 0.222 (0.219 à 0.229) | 0.215 (0.211 à 0.252) | -3.2 | +4.9 | exécution de recherche |
| `details.rs` | 2,000 | 0.835 (0.830 à 0.838) | 0.823 (0.811 à 0.841) | -1.4 | +2.6 | exécution de recherche |
| `math.rs` | 2,000 | 3.287 (3.254 à 3.301) | 3.241 (3.170 à 3.287) | -1.4 | -1.0 | preuve |
| `integers.rs` | 2,000 | 8.883 (8.705 à 9.552) | 8.786 (8.764 à 8.854) | -1.1 | -1.4, plages séparées | exécution de recherche |
| `vorgaenge.rs` avec `records.rs` | 2,000 | 0.343 (0.342 à 0.345) | 0.347 (0.336 à 0.347) | +1.2 | +0.9 | preuve |

¹ Le contrôle tient, mais l'écart ne vient pas de la version : le démarrage a deux niveaux avec les
deux programmes et dans le contrôle de l'autre tableau, et la ligne indique -9.7 pour cent avec les
bibliothèques écrites. Ce que sont ces niveaux n'est pas connu.

² Le contrôle tient, mais l'écart ne vient pas de la version : avec les bibliothèques écrites, la
même ligne indique -16.5 pour cent. Ce sont les deux niveaux de M19, dont la cause n'est pas connue.

La deuxième mesure :

| Mesure | Échantillons | 0.1.47, médiane de trois exécutions | 0.1.48, médiane de trois exécutions | 0.1.48 contre 0.1.47, pour cent | le même programme deux fois, pour cent | compte comme |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| du démarrage du processus à l'ouverture du port | 20 | 7.127 (7.121 à 7.248) | 7.338 (7.208 à 8.972) | +3.0 | +2.4 | exécution de recherche |
| première requête d'un processus neuf | 20 | 34.273 (34.234 à 34.425) | 35.177 (34.582 à 37.028) | +2.6, plages séparées | +1.4 | preuve |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.153 (0.146 à 0.159) | 0.168 (0.165 à 0.170) | +9.8, plages séparées | -10.2 | exécution de recherche |
| requête après une modification, 7 lignes | 300 | 42.363 (6.181 à 44.652) | 7.192 (6.446 à 7.917) | -83.0 | +0.4 | preuve³ |
| requête après une modification, 59 lignes | 300 | 23.040 (7.973 à 45.960) | 9.010 (8.154 à 9.982) | -60.9 | +0.2 | preuve³ |
| requête après une modification, erreur de type | 300 | 39.769 (9.969 à 47.383) | 12.697 (10.988 à 13.064) | -68.1 | +0.1 | preuve³ |
| requête fib(27) interprétée | 30 | 33.568 (33.343 à 34.997) | 32.934 (32.744 à 46.048) | -1.9 | +5.0 | exécution de recherche |
| fib(27) en Rust natif, dans le processus | 300 | 0.653 (0.614 à 0.660) | 0.662 (0.606 à 0.719) | +1.4 | +7.5 | exécution de recherche |
| requête arrêtée par la limite de pas | 10 | 539.596 (522.599 à 540.614) | 536.848 (515.232 à 621.084) | -0.5 | +3.1 | exécution de recherche |
| requête après une modification, 196 lignes | 300 | 38.371 (37.531 à 40.760) | 37.490 (36.032 à 37.645) | -2.3 | -0.6 | preuve |
| requête après une modification d'un module, 101 lignes | 300 | 31.064 (25.739 à 33.798) | 27.075 (26.003 à 47.545) | -12.8 | +0.1 | preuve |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 178.389 (157.413 à 255.492) | 225.941 (155.729 à 245.551) | +26.7 | +15.2, plages séparées | exécution de recherche |
| formulaire pour une affaire déjà stockée | 300 | 0.415 (0.408 à 0.423) | 0.420 (0.408 à 0.462) | +1.2 | -1.7 | preuve |
| liste lue depuis le stockage | 300 | 0.390 (0.384 à 0.394) | 0.384 (0.378 à 0.462) | -1.5 | -7.3 | exécution de recherche |
| `doubled.rs` | 2,000 | 0.152 (0.150 à 0.165) | 0.152 (0.147 à 0.155) | +0.0 | -5.4 | exécution de recherche |
| `numbers.rs` | 2,000 | 0.452 (0.447 à 0.466) | 0.450 (0.442 à 0.455) | -0.4 | +1.8 | preuve |
| `shapes.rs` | 2,000 | 0.363 (0.362 à 0.383) | 0.366 (0.356 à 0.368) | +0.8 | +1.9, plages séparées | exécution de recherche |
| `collections.rs` | 2,000 | 1.066 (1.060 à 1.082) | 1.033 (1.020 à 1.047) | -3.1, plages séparées | +2.5 | exécution de recherche |
| `abstractions.rs` | 2,000 | 0.379 (0.372 à 0.393) | 0.371 (0.363 à 0.376) | -2.1 | +1.9 | preuve |
| `system.rs` | 2,000 | 0.494 (0.491 à 0.508) | 0.473 (0.466 à 0.491) | -4.3 | +3.1 | exécution de recherche |
| `waiting.rs` | 2,000 | 0.222 (0.212 à 0.230) | 0.212 (0.207 à 0.222) | -4.5 | +6.5, plages séparées | exécution de recherche |
| `details.rs` | 2,000 | 0.820 (0.819 à 0.862) | 0.807 (0.794 à 0.850) | -1.6 | +1.4 | preuve |
| `math.rs` | 2,000 | 3.327 (3.273 à 3.377) | 3.225 (3.187 à 3.284) | -3.1 | -1.2 | preuve |
| `integers.rs` | 2,000 | 8.883 (8.871 à 8.988) | 8.768 (8.719 à 8.836) | -1.3, plages séparées | +0.0 | preuve |
| `vorgaenge.rs` avec `records.rs` | 2,000 | 0.345 (0.345 à 0.375) | 0.339 (0.326 à 0.341) | -1.7, plages séparées | +0.0 | preuve |

³ Le contrôle tient, mais l'écart ne vient pas de la version : dans deux des trois exécutions de la
0.1.47, les requêtes après une modification ont attendu le disque (42.363 et 44.652 ms à côté de
6.181 ms pour 7 lignes), et les exécutions de la 0.1.48, quelques minutes plus tard, non. Pourquoi
le disque a calé à ce moment n'est pas connu.

- **La première requête d'un processus neuf est plus lente de 2.1 à 2.6 pour cent.** 35.410 à côté
  de 34.675 ms et 35.177 à côté de 34.273 ms avec les bibliothèques retirées, la deuxième avec des
  plages séparées, et 34.594 à côté de 33.708 ms avec les bibliothèques écrites dans la deuxième
  mesure ; le contrôle se trouvait à 0.8, 1.4 et 0.9 pour cent. Dans le quatrième tableau (première
  mesure, bibliothèques écrites), c'est 34.351 à côté de 34.279 ms, 0.2 pour cent, là où le contrôle
  ne tient pas. Sous le seuil de 4 pour cent, et trois fois dans le même sens. Aucune cause n'a été
  cherchée (M20 dans `CONTRIBUTING.md`).
- **fib(27) se trouve sous la 0.1.47 dans les quatre tableaux,** 1.9 à 3.7 pour cent, comme dans les
  tours plus haut ; le contrôle de cette forme tient pour lui dans deux des quatre (1.6 et 0.1 pour
  cent) et pas dans les deux autres (3.4 et 5.0 pour cent entre les mêmes octets).
- **Du démarrage du processus à l'ouverture du port, il y a deux niveaux,** environ 7.1 à 7.4 ms et
  environ 8.2 à 8.8 ms, avec les deux programmes et dans le contrôle (10.9 pour cent entre les mêmes
  octets dans la première mesure avec les bibliothèques écrites). Les lignes indiquent +16.8 et +3.0
  pour cent avec les bibliothèques retirées et -9.7 et +12.7 pour cent avec elles écrites : aucun
  sens. La phase `pause` plus bas ne montre pas de différence non plus.
- **La requête après une modification de 7 lignes dans la deuxième mesure est un blocage du disque,
  pas un gain.** Avec la 0.1.47, deux des trois exécutions ont donné 42.363 et 44.652 ms là où la
  troisième a donné 6.181 ms, et l'erreur de type 39.769 et 47.383 à côté de 9.969 ms ; avec la
  0.1.48, exécutée quelques minutes plus tard, 6.446 à 7.917 ms. Les lignes indiquent -83.0, -60.9
  et -68.1 pour cent et ne disent rien des versions.
- **La requête après une modification de 196 lignes** indique +6.3 et -2.3 pour cent avec les
  bibliothèques retirées et -16.5 et -5.3 pour cent avec elles écrites : les deux niveaux de M19,
  dans les deux sens.
- **`integers.rs`,** que la 0.1.47 avait trouvé 2.7 pour cent plus lent que la 0.1.46, se trouve ici
  1.1 et 1.3 pour cent sous la 0.1.47, le second avec des plages séparées.
- **Avec les bibliothèques écrites de nouveau avant chaque exécution,** les tableaux sont
  `table-a-written.txt` et `table-b-written.txt` à côté de la sortie brute.

Les phases qui mesurent un seul programme n'ont pas de deuxième bras et donc pas de contrôle. Les
deux mesures ensemble, sous la charge nommée plus haut :

- **`endurance`, six exécutions :** une préparation de 196 lignes prend 31.4 à 36.5 ms en médiane
  avec un client et 37.1 à 43.4 ms avec quatre clients sur quatre pages, et 96.9 à 105.6 ms pendant
  que chaque processeur est occupé. Après 5,001 préparations d'un client, le processus d'analyse
  tient 47.4 à 67.1 MiB de mémoire anonyme, là où la 0.1.47 tenait 47.5 à 65.9 MiB.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes dans les deux mesures, le processus
  d'analyse 105.8 et 105.1 MiB avec la 0.1.48 et 106.8 et 105.5 MiB avec la 0.1.47.
- **La longue exécution, quatre clients sur quatre pages :** 100,000 préparations avec la 0.1.48 et
  20,000 avec la 0.1.47. Après 100,000, le serveur et ses quatre processus d'analyse tiennent 235.0
  et 248.8 MiB de mémoire anonyme, avec la valeur la plus haute de 241.9 MiB à 88,000 et de 251.7
  MiB à 96,000 préparations ; la 0.1.47 tenait 239.8 MiB à la fin et 244.9 MiB au plus le
  2026-12-30. Après 20,000, c'est 221.4 et 224.0 MiB avec la 0.1.48 à côté de 245.3 et 206.4 MiB
  avec la 0.1.47.
- **L'interface, six exécutions :** la première requête après une modification de la page de 8
  lignes prend 5.659 à 7.087 ms en médiane sur les quatre voies, de la page de 196 lignes 29.025 à
  34.697 ms.
- **Le playground, six exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 18.36 à 19.23 ms en médiane ; les deux processus d'une session tiennent 133.4 à 133.6
  MiB après son premier aperçu, comme avec la 0.1.47. Mesuré avec la compilation release du checkout
  de `eb81b35c`, dont le `src` est celui du candidat, comme le fait la phase.
- **Un projet avec un crate, six exécutions :** le premier démarrage prépare les dépendances en 413
  à 663 ms, les démarrages suivants prennent 135.88 à 159.51 ms ; la requête après une modification
  de la page prend 7.02 à 7.08 ms en médiane, après une modification de `Cargo.toml` 133.91 à 135.63
  ms. Avec un paquet qui a d'autres vérifications des dépassements, la première préparation prend
  713 à 1,268 ms, les démarrages suivants 247.90 à 250.66 ms et la requête après une modification de
  `Cargo.toml` 246.09 à 248.42 ms.

### Le démarrage de la 0.1.48

La phase `pause`, 15 démarrages par pause avant la première requête, médianes en millisecondes,
moins est mieux, sans contrôle propre ; dans les deux contrôles, les deux fichiers de la 0.1.47 ont
donné 34.6 et 34.7 ms et 33.3 et 34.2 ms sans pause et 22.9 à 24.8 ms avec une pause :

| Pause avant la première requête, s | 0.1.47, première mesure | 0.1.48, première mesure | 0.1.47, deuxième mesure | 0.1.48, deuxième mesure |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 33.7 | 33.6 | 43.9 | 43.9 |
| 0.2 | 22.7 | 23.9 | 29.2 | 27.3 |
| 0.5 | 23.2 | 23.3 | 28.4 | 28.1 |
| 1.0 | 23.7 | 23.3 | 28.6 | 28.5 |

La deuxième mesure se trouve à un niveau plus haut pour les deux programmes. Aucune différence entre
les versions n'est montrée.

### Une suppression par `cache prune`, comptée

Une exécution, et elle est donnée avec toutes ses limites : `cache prune --all` du build de débogage
sur un dossier de cache avec quatre dossiers de la 0.1.47, sous `strace -c`, qui ralentit chaque
appel du système, avec les dossiers chauds dans la mémoire du système, sous une charge étrangère de
16 et une pression du disque de 4.5 pour cent sur 60 s avant et 7.1 pour cent après. Elle a supprimé
488,461 entrées de 1,160 MB en 253.7 s : 148.6 s sont allées à additionner les dossiers et 105.1 s à
les supprimer, environ 4,600 entrées par seconde
(`research/2026-12-30-0.1.48/c27/counted-removal.txt`). La ligne `removing <folder>` que la 0.1.48
affiche avant qu'un dossier soit additionné est là à cause du premier nombre : sans elle, la
commande ne disait rien pendant 148.6 s. Non mesuré : une suppression de dossiers que le disque n'a
pas lus récemment, avec ses entrées comptées ; une telle suppression a pris une fois au moins 3,824
s (C27 dans `CONTRIBUTING.md`).

## 0.1.47

La 0.1.47 exécute les threads d'une page sous Linux et démarre le processus d'analyse avec deux
arènes de l'allocateur. Ni l'un ni l'autre ne se trouve sur le chemin d'une requête sans threads ;
le second se trouve sur le chemin de chaque préparation. Mesurée le 2026-12-30 et le 2026-12-31 avec
le programme installé depuis la crate empaquetée, 2,872,096 octets, les mêmes octets depuis les
paquets de `a24533e9`, `63235edd` et `d8d96761` (sha256 `8e15968845bb440e`), en tours à tour de rôle
de programmes installés, en tours à tour de rôle de la requête après une modification, avec la
variable des arènes fixée et laissée vide, et avec chaque phase de `measure.py`.

**La machine n'était pas calme, et aucun nombre de cette section ne peut être comparé à un nombre
d'une section plus ancienne.** Pendant toute la mesure, un autre utilisateur de la machine a fait
tourner 14 processus d'un cœur chacun : une charge étrangère constante d'environ 16 sur 32
processeurs logiques. La règle des sections plus anciennes, une charge inférieure à 0.9, n'a pas pu
être respectée en un jour d'attente. Ce qui décide ici si une comparaison compte est donc un
contrôle dans la mesure elle-même : le même programme tourne deux fois, sous forme de deux fichiers
aux mêmes octets, à tour de rôle avec les autres, et une mesure compte comme preuve quand les deux
se trouvent à au plus 2 pour cent l'un de l'autre en médiane et que leurs plages se chevauchent. Là
où le contrôle ne tient pas, la ligne est appelée une exécution de recherche et rien n'en est
conclu. Seul compte l'écart à la 0.1.46 mesuré dans la même exécution ; les temps absolus se
trouvent environ 5 pour cent au-dessus de ceux du 2026-12-29. La charge et la pression sur le disque
ont été notées toutes les 10 s (`research/2026-12-30-0.1.47/measurement/load.log`).

### Les programmes installés à tour de rôle dans la 0.1.47

| | |
| --- | --- |
| Date | 2026-12-30, de 21:42 à 22:08 |
| Matériel | la machine de test Linux, voir « Comment mesurer » |
| Programmes | la 0.1.40 et la 0.1.46 telles qu'installées depuis crates.io ; une copie du fichier de la 0.1.46 ; la 0.1.47 installée depuis sa crate empaquetée hors du checkout ; et trois compilations chacune de la 0.1.46 et de la 0.1.47 qui ne diffèrent que par la longueur d'un texte (voir « Ce que vaut la longueur d'un texte dans le programme »), celle de la 0.1.47 inchangée avec les octets de celle empaquetée |
| Charge | `fib(27)`, 30 requêtes ; 5 requêtes que la limite de pas termine ; 300 requêtes de `/vorgaenge?status=offen` (`vorgaenge.rs` avec `records.rs`) ; chaque programme redémarré à chaque tour |
| Exécutions | 15 tours à tour de rôle, deux fois, la deuxième fois dans l'ordre inverse ; la médiane des médianes des tours, pour fib(27) avec le tour le plus bas et le plus haut |
| La machine | charge étrangère constante : 16.1 à 21.5 dans le premier passage, 15.9 à 16.3 dans l'ordre inverse ; pression du disque de 4.0 à 5.1 pour cent sur 300 s (`research/2026-12-30-0.1.47/measurement/`) |

| Programme | fib(27), premier passage, ms | ordre inverse, ms | limite de pas, premier passage, ms | ordre inverse, ms | `vorgaenge.rs`, premier passage, ms | ordre inverse, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 telle qu'installée | 32.825 (32.456 à 33.647) | 32.651 (32.461 à 32.930) | 506.159 | 504.351 | 0.450 | 0.461 |
| 0.1.46 telle qu'installée | 33.274 (32.929 à 37.881) | 33.149 (32.865 à 33.640) | 513.670 | 510.594 | 0.455 | 0.457 |
| 0.1.46, une copie du même fichier | 33.199 (32.955 à 35.259) | 33.071 (32.848 à 33.418) | 512.501 | 510.877 | 0.456 | 0.458 |
| 0.1.47 depuis sa crate empaquetée | 32.894 (32.663 à 40.491) | 33.032 (32.662 à 33.299) | 509.778 | 509.670 | 0.458 | 0.451 |
| 0.1.46 compilée, texte inchangé | 32.784 (32.538 à 33.841) | 32.819 (32.568 à 33.421) | 506.340 | 507.230 | 0.451 | 0.459 |
| 0.1.46 compilée, texte plus long | 33.099 (32.780 à 38.345) | 33.035 (32.850 à 33.628) | 510.587 | 510.309 | 0.447 | 0.457 |
| 0.1.46 compilée, texte plus court | 32.698 (32.447 à 38.756) | 32.574 (32.301 à 32.957) | 504.659 | 502.528 | 0.457 | 0.459 |
| 0.1.47 compilée, texte inchangé | 33.036 (32.730 à 40.125) | 32.889 (32.622 à 33.696) | 509.902 | 510.038 | 0.448 | 0.458 |
| 0.1.47 compilée, texte plus long | 32.945 (32.624 à 45.679) | 32.787 (32.423 à 33.338) | 510.322 | 505.641 | 0.455 | 0.459 |
| 0.1.47 compilée, texte plus court | 33.119 (32.596 à 42.052) | 32.906 (32.684 à 33.447) | 513.738 | 509.676 | 0.452 | 0.458 |

- **Le contrôle tient.** Les deux fichiers de la 0.1.46 se trouvent à 0.2 pour cent l'un de l'autre
  pour fib(27) dans les deux passages (33.274 et 33.199 ms, 33.149 et 33.071 ms) et à 0.2 et 0.1
  pour cent pour la limite de pas ; les deux fichiers de la 0.1.47 se trouvent à 0.4 pour cent l'un
  de l'autre pour fib(27) (32.894 et 33.036 ms, 33.032 et 32.889 ms) et à 0.02 et 0.07 pour cent
  pour la limite de pas. Toutes les plages se chevauchent.
- **fib(27) :** la 0.1.47 se trouve 1.1 et 0.4 pour cent sous la 0.1.46 telle qu'installée, et 0.2
  et 1.2 pour cent au-dessus de la version fixe 0.1.40.
- **La requête arrêtée par la limite de pas :** 0.8 et 0.2 pour cent sous la 0.1.46, 0.7 et 1.1 pour
  cent au-dessus de la 0.1.40.
- **La longueur d'un texte fait bouger autant que la version.** Les trois compilations de la 0.1.46
  prennent 32.574 à 33.099 ms pour fib(27), 1.6 pour cent entre la plus basse et la plus haute ; les
  trois de la 0.1.47 prennent 32.787 à 33.119 ms, 1.0 pour cent, presque la même plage. Aucune
  différence que cette mesure puisse distinguer, et tout très en dessous du seuil de 4 pour cent.
- **`vorgaenge.rs` :** 0.447 à 0.461 ms avec chaque programme, avec les mêmes 9957 pas.
- Des tours isolés du premier passage se trouvent haut, jusqu'à 45.679 ms pour fib(27) et 732.204 ms
  à la limite de pas : la charge est montée de 16 à 21.5 entre 21:44 et 21:47. Les médianes des
  tours n'en sont pas déplacées.

### La requête après une modification à tour de rôle dans la 0.1.47

La mesure complète plus bas n'a pas pu distinguer la requête après une modification de deux versions
sous cette charge : avec trois exécutions, le même programme se trouvait à 2.0 pour cent de lui-même
pour 196 lignes, avec des plages séparées. Cette requête a donc été mesurée en tours à tour de rôle,
et cela a demandé deux tentatives. Les deux sont données.

| | |
| --- | --- |
| Date | 2026-12-31, de 02:23 à 02:41 |
| Programmes | la 0.1.46 telle qu'installée, une copie de son fichier, la 0.1.47 depuis sa crate empaquetée, et la compilation de la 0.1.47 avec les mêmes octets ; chacun copié vers un chemin de même longueur (`bin/arm-a/rusterpret` à `bin/arm-d/rusterpret`) |
| Charge | 100 requêtes après une modification de `doubled.rs` (7 lignes), de `scope.rs` (59 lignes) et de `abstractions.rs` (196 lignes) ; 100 après une modification de `records.rs` à côté de `vorgaenge.rs` ; 20 après une modification de la page du projet de `research/2026-12-04-first-crate/` ; un serveur redémarré pour chacun des trois à chaque tour ; un seul dossier de la page pour tous les programmes, les dossiers de cache avec des noms de même longueur |
| Exécutions | un tour qui ne compte pas, puis 30 tours d'un seul tenant ; l'ordre des quatre programmes tiré de nouveau à chaque tour, avec la graine 20261231 notée avant l'exécution ; la médiane des médianes des tours avec le tour le plus bas et le plus haut |
| La machine | charge étrangère constante de 15.9 à 17.3 ; pression du disque de 3.5 à 4.6 pour cent sur 300 s (`research/2026-12-30-0.1.47/measurement/edits/`) |

| Requête après une modification de | 0.1.46, ms | 0.1.46, copie, ms | 0.1.47, ms | 0.1.47, mêmes octets, ms |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | 5.598 (5.506 à 6.040) | 5.583 (5.473 à 6.046) | 5.597 (5.365 à 6.066) | 5.566 (5.388 à 6.073) |
| 59 lignes | 6.846 (6.735 à 7.544) | 6.814 (6.708 à 7.590) | 6.834 (6.714 à 7.420) | 6.813 (6.704 à 7.548) |
| 196 lignes | 29.038 (28.654 à 35.237) | 28.907 (28.467 à 33.510) | 29.022 (28.634 à 33.839) | 28.952 (28.460 à 34.000) |
| un module, page et module de 101 lignes | 19.798 (19.518 à 23.189) | 19.680 (19.429 à 23.378) | 19.860 (19.441 à 23.300) | 19.809 (19.355 à 23.263) |
| la page d'un projet avec un crate | 6.400 (6.236 à 6.968) | 6.346 (6.238 à 6.903) | 6.368 (6.269 à 6.923) | 6.340 (6.275 à 6.933) |

Écarts des médianes en pour cent :

| Requête après une modification de | 0.1.46 contre sa copie | 0.1.47 contre les mêmes octets | 0.1.47 contre 0.1.46 |
| --- | ---: | ---: | ---: |
| 7 lignes | -0.27 | -0.56 | -0.02 |
| 59 lignes | -0.46 | -0.30 | -0.17 |
| 196 lignes | -0.45 | -0.24 | -0.06 |
| un module, page et module de 101 lignes | -0.60 | -0.26 | +0.31 |
| la page d'un projet avec un crate | -0.84 | -0.44 | -0.50 |

- **Le contrôle tient pour les cinq.** Les deux paires aux mêmes octets se trouvent à moins de 1
  pour cent l'une de l'autre, et chaque plage se chevauche.
- **La 0.1.47 contre la 0.1.46 :** entre 0.50 pour cent en dessous et 0.31 pour cent au-dessus,
  moins que ce dont le même programme diffère de lui-même. Sous le seuil de 2 pour cent pour la
  requête après une modification.
- **La première tentative n'a pas tenu, et la raison n'est pas démontrée.** De 00:47 à 01:07, les
  quatre mêmes programmes ont tourné depuis leurs propres chemins de longueurs différentes, avec des
  bras nommés `pub046`, `pub046-same`, `cand047` et `c47`, un dossier de la page par bras, 15 tours
  dans un ordre fixe et 15 dans l'ordre inverse. Les mêmes octets se trouvaient à 3 à 8 pour cent
  l'un de l'autre, et pas par hasard : dans les deux ordres et tour après tour, les deux mêmes bras
  se trouvaient haut et les deux mêmes bas, un de chaque version (tableau plus bas). Avec des bras
  aux noms de même longueur dans un autre ordre, 8 tours à 01:08, les deux fichiers de la 0.1.46 se
  trouvaient ensemble (6.156 et 6.151 ms pour 7 lignes) et les deux de la 0.1.47 à 4.6 pour cent
  l'un de l'autre (5.901 et 6.172 ms), tous à un troisième niveau, plus haut, 34.1 à 35.2 ms pour
  196 lignes. Avec des chemins de même longueur, un seul dossier de la page et un ordre tiré,
  l'écart avait disparu. Cela s'accorde avec la longueur d'un chemin comme une cause ; elle n'a pas
  été variée seule et ce n'est pas affirmé.
- **Le niveau change aussi avec le temps, pour tous les programmes à la fois.** Dans les 30 tours,
  la requête après une modification de 196 lignes a pris 31.9 à 35.2 ms dans les tours 1 à 5 avec la
  0.1.46 telle qu'installée, 28.7 à 29.1 ms dans les tours 6 à 23, et 33.6 à 34.0 ms dans trois des
  tours 24 à 27 ; les trois autres programmes ont bougé dans les mêmes tours. Vu, pas examiné (M19
  dans `CONTRIBUTING.md`).

La première tentative, médianes de 15 tours en millisecondes, premier passage et ordre inverse,
aucune preuve :

| Requête après une modification de | 0.1.46 | 0.1.46, copie | 0.1.47 | 0.1.47, mêmes octets |
| --- | ---: | ---: | ---: | ---: |
| 7 lignes | 5.899 et 6.026 | 5.622 et 5.679 | 5.640 et 5.684 | 5.910 et 6.007 |
| 59 lignes | 7.204 et 7.611 | 6.842 et 6.956 | 6.846 et 7.139 | 7.249 et 7.544 |
| 196 lignes | 30.651 et 34.687 | 29.194 et 32.231 | 29.241 et 32.291 | 30.901 et 33.350 |
| un module, page et module de 101 lignes | 21.531 et 23.691 | 19.975 et 21.999 | 20.101 et 20.591 | 21.576 et 23.149 |
| la page d'un projet avec un crate | 6.599 et 6.789 | 6.419 et 6.640 | 6.385 et 6.471 | 6.629 et 6.755 |

### La mesure complète de la 0.1.47

Mesuré de 23:17 le 2026-12-30 à 00:47 le 2026-12-31, après un contrôle de 22:42 à 23:16. Chaque
phase de `measure.py` a tourné avec les deux programmes installés, la 0.1.46 depuis crates.io par
l'installeur en une ligne avec 2,839,256 octets et la 0.1.47 depuis sa crate empaquetée avec
2,872,096 octets. `measure.py` répète une exécution pendant laquelle d'autres processus ont utilisé
plus de 0.25 processeur, et attend une charge inférieure à 0.9 ; sous une charge constante de 16,
aucune répétition ne trouve d'exécution plus calme. Elle a donc été lancée par
`research/2026-12-30-0.1.47/measurement/measure047.py`, qui fixe les deux limites à 24 et ne change
rien d'autre, et avec `--load 24`. Son journal nomme ce que d'autres processus ont utilisé dans
chaque exécution : 13.1 à 14.2 processeurs dans les 30 exécutions de la mesure, 14.1 à 14.9 dans les
12 du contrôle. La charge était de 16.1 à 20.5 hors de la phase `endurance`, qui charge elle-même
chaque processeur (jusqu'à 41.0), la pression du disque de 2.9 à 6.7 pour cent sur 300 s.

Le contrôle est la même mesure avec la 0.1.46 telle qu'installée contre une copie de son fichier,
pour les phases qui comparent deux programmes. Sa colonne dit à quelle distance de lui-même se
trouvait le même programme. Avec trois exécutions, il tient pour 13 des 25 lignes avec les
bibliothèques retirées du cache de pages avant chaque exécution et pour 7 sur 25 avec les
bibliothèques écrites de nouveau avant chaque exécution : les lignes de plusieurs millisecondes de
calcul tiennent, les lignes sous 1 ms, les lignes du disque et les modifications plus grandes ne
tiennent pas. Une ligne dont le contrôle ne tient pas est une exécution de recherche, quoi qu'elle
montre. La médiane des médianes de trois exécutions à tour de rôle avec la plus basse et la plus
haute, en millisecondes, bibliothèques retirées :

| Mesure | Échantillons | 0.1.46, médiane de trois exécutions | 0.1.47, médiane de trois exécutions | 0.1.47 contre 0.1.46, pour cent | le même programme deux fois, pour cent | compte comme |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| du démarrage du processus à l'ouverture du port | 20 | 7.157 (7.133 à 7.193) | 7.168 (7.120 à 7.241) | +0.2 | +0.5 | preuve |
| première requête d'un processus neuf | 20 | 35.744 (35.663 à 35.826) | 34.370 (34.247 à 34.450) | -3.8, plages séparées | +0.6 | preuve |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.156 (0.148 à 0.170) | 0.162 (0.151 à 0.181) | +3.8 | +2.5 | exécution de recherche |
| requête après une modification, 7 lignes | 300 | 6.183 (6.018 à 6.209) | 6.188 (6.060 à 6.364) | +0.1 | -1.0 | preuve |
| requête après une modification, 59 lignes | 300 | 7.608 (7.604 à 7.848) | 7.833 (7.764 à 8.001) | +3.0 | +0.9 | preuve |
| requête après une modification, erreur de type | 300 | 10.234 (9.970 à 10.298) | 10.486 (9.888 à 10.646) | +2.5 | +1.6 | preuve |
| requête fib(27) interprétée | 30 | 32.976 (32.878 à 33.139) | 32.780 (32.408 à 33.127) | -0.6 | +0.2 | preuve |
| fib(27) en Rust natif, dans le processus | 300 | 0.655 (0.637 à 0.660) | 0.643 (0.630 à 0.643) | -1.8 | +2.9 | exécution de recherche |
| requête arrêtée par la limite de pas | 10 | 512.532 (509.059 à 521.020) | 512.989 (510.328 à 535.971) | +0.1 | +0.4 | preuve |
| requête après une modification, 196 lignes | 300 | 35.192 (32.301 à 35.926) | 35.263 (31.867 à 36.041) | +0.2 | +2.0, plages séparées | exécution de recherche |
| requête après une modification d'un module, 101 lignes | 300 | 22.601 (22.528 à 24.199) | 24.262 (22.299 à 24.668) | +7.3 | +2.1 | exécution de recherche |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 155.964 (133.894 à 167.208) | 156.031 (144.842 à 167.110) | +0.0 | +39.8 | exécution de recherche |
| formulaire pour une affaire déjà stockée | 300 | 0.433 (0.423 à 0.435) | 0.410 (0.403 à 0.425) | -5.3 | -2.7 | exécution de recherche |
| liste lue depuis le stockage | 300 | 0.399 (0.387 à 0.414) | 0.398 (0.396 à 0.487) | -0.3 | -3.3, plages séparées | exécution de recherche |
| `doubled.rs` | 2,000 | 0.172 (0.142 à 0.182) | 0.148 (0.145 à 0.166) | -14.0 | -5.7 | exécution de recherche |
| `numbers.rs` | 2,000 | 0.468 (0.444 à 0.469) | 0.447 (0.445 à 0.451) | -4.5 | +2.0 | preuve |
| `shapes.rs` | 2,000 | 0.381 (0.356 à 0.387) | 0.359 (0.358 à 0.362) | -5.8 | +1.7 | preuve |
| `collections.rs` | 2,000 | 1.052 (1.041 à 1.065) | 1.061 (1.052 à 1.085) | +0.9 | -0.8 | preuve |
| `abstractions.rs` | 2,000 | 0.387 (0.369 à 0.396) | 0.369 (0.366 à 0.370) | -4.7 | -2.1 | exécution de recherche |
| `system.rs` | 2,000 | 0.495 (0.482 à 0.507) | 0.483 (0.478 à 0.486) | -2.4 | +1.0 | preuve |
| `waiting.rs` | 2,000 | 0.224 (0.194 à 0.226) | 0.202 (0.191 à 0.210) | -9.8 | -10.3 | exécution de recherche |
| `details.rs` | 2,000 | 0.823 (0.814 à 0.845) | 0.826 (0.820 à 0.842) | +0.4 | +0.0 | preuve |
| `math.rs` | 2,000 | 3.267 (3.202 à 3.280) | 3.297 (3.243 à 3.352) | +0.9 | -2.1 | exécution de recherche |
| `integers.rs` | 2,000 | 8.732 (8.728 à 8.827) | 8.972 (8.906 à 9.013) | +2.7, plages séparées | -0.8 | preuve |
| `vorgaenge.rs` avec `records.rs` | 2,000 | 0.341 (0.324 à 0.352) | 0.331 (0.330 à 0.332) | -2.9 | -5.2 | exécution de recherche |

- **La première requête d'un processus neuf est plus rapide,** 34.370 ms à côté de 35.744 ms avec
  des plages séparées, 3.8 pour cent, là où le même programme se trouvait à 0.6 pour cent de
  lui-même ; avec les bibliothèques écrites de nouveau, 33.324 à côté de 35.189 ms, 5.3 pour cent,
  pour un contrôle de 1.0 pour cent. Aucune cause n'a été cherchée ; les deux arènes sont le seul
  changement sur ce chemin.
- **`integers.rs` est plus lent,** 8.972 ms à côté de 8.732 ms avec des plages séparées, 2.7 pour
  cent, et 9.005 à côté de 8.805 ms, 2.3 pour cent, avec les bibliothèques écrites ; le contrôle se
  trouvait 0.8 pour cent en dessous et 1.9 pour cent au-dessus. Sous le seuil de 4 pour cent, et
  fib(27) et la limite de pas, qui font tourner le même interpréteur, se trouvent 0.6 pour cent en
  dessous et 0.1 pour cent au-dessus. Aucune cause n'est avancée.
- **Le formulaire qui stocke une affaire** montre ce que valent trois exécutions sous cette charge :
  le même programme a pris 111.557 et 155.910 ms en médiane de trois exécutions, à 39.8 pour cent
  l'un de l'autre, avec des exécutions isolées entre 111.5 et 156.0 ms.
- **Les requêtes après une modification** de 7 lignes et l'erreur de type sont ici des preuves et se
  trouvent 0.1 et 2.5 pour cent au-dessus ; 59 lignes se trouvent 3.0 pour cent au-dessus avec des
  plages qui se chevauchent, et 0.5 pour cent avec les bibliothèques écrites. Les tours à tour de
  rôle plus haut ont été faits pour cette question et donnent au plus 0.31 pour cent.
- **Avec les bibliothèques écrites de nouveau avant chaque exécution,** le contrôle tient pour 7
  lignes ; le tableau est `main-pairs-written.txt` à côté de la sortie brute. Parmi ces lignes, la
  première requête d'un processus neuf se trouve séparée en dessous, et `collections.rs` (3.6 pour
  cent) et `integers.rs` (2.3 pour cent) séparés au-dessus.

Les phases qui mesurent un seul programme n'ont pas de deuxième bras et donc pas de contrôle. Elles
ont tourné sous la charge nommée avec chacune et ne se trouvent à côté des nombres de la 0.1.46
qu'avec cette remarque :

- **`endurance`, trois exécutions, sans contrôle, charge de 16.2 à 41.0 :** une préparation de 196
  lignes prend 31.2 à 34.7 ms en médiane avec un client et 40.3 à 41.6 ms avec quatre clients sur
  quatre pages, et 98.0 à 101.3 ms pendant que chaque processeur est occupé. Après 5,001
  préparations d'un client, le processus d'analyse tient 47.5 à 65.9 MiB de mémoire anonyme, là où
  la 0.1.46 tenait 63.2 à 63.8 MiB le 2026-12-29.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface, sans contrôle,
  charge de 19.3 à 19.9 :** le serveur tient à la fin 43.5 MiB de mémoire anonyme avec les deux
  programmes, le processus d'analyse 105.8 MiB avec la 0.1.47 et 132.4 MiB avec la 0.1.46.
- **La longue exécution, quatre clients sur quatre pages, sans contrôle, charge de 19 à 21 :**
  100,000 préparations avec la 0.1.47 et 20,000 avec la 0.1.46. Après 20,000, les processus
  d'analyse tiennent ensemble 186.6 MiB de mémoire anonyme là où la 0.1.46 tient 337.5 MiB, et 212.4
  MiB après 100,000 ; avec le serveur 212.4, 363.1 et 239.8 MiB. La valeur la plus haute du serveur
  et de ses quatre processus d'analyse était de 244.9 MiB à 40,000 préparations. C'est le programme
  de la 0.1.47 qui fixe lui-même les deux arènes, et cela s'accorde avec les quatre exécutions plus
  bas, où la variable était fixée à la main.
- **L'interface, trois exécutions, sans contrôle, charge de 20.8 :** la première requête après une
  modification de la page de 8 lignes prend 6.029 à 7.107 ms en médiane sur les quatre voies et les
  trois exécutions, là où la 0.1.46 donnait 5.976 à 6.633 ms sur une machine calme.
- **Le playground, trois exécutions de 15 sessions, sans contrôle, charge de 16.8 :** un
  enregistrement jusqu'à ce que l'aperçu le montre prend 18.81 à 21.22 ms en médiane ; les deux
  processus d'une session tiennent 133.4 à 133.6 MiB après son premier aperçu, là où la 0.1.46
  tenait 131.1 à 131.2 MiB. Mesuré avec la compilation release du checkout de `4cd32035`, dont le
  `src` est celui du candidat, comme le fait la phase.
- **Un projet avec un crate, trois exécutions, sans contrôle, charge de 16.5 :** le premier
  démarrage prépare les dépendances en 562 à 1,928 ms, les démarrages suivants prennent 134.59 à
  136.11 ms ; la requête après une modification de la page prend 7.06 à 7.08 ms en médiane, après
  une modification de `Cargo.toml` 132.88 à 134.29 ms. Avec un paquet qui a d'autres vérifications
  des dépassements, la première préparation prend 824 à 876 ms, les démarrages suivants 248.82 à
  249.96 ms et la requête après une modification de `Cargo.toml` 246.46 à 248.14 ms. La première
  préparation fait tourner cargo et ses compilateurs à côté de la charge étrangère ; la 0.1.46
  prenait 435 à 443 ms pour elle sur une machine calme, et les deux n'ont pas tourné à tour de rôle
  ici.

### Le démarrage de la 0.1.47

Du démarrage du processus à l'ouverture du port, il faut 7.168 ms à côté de 7.157 ms dans le tableau
plus haut. La phase `pause`, 15 démarrages par pause avant la première requête, médianes en
millisecondes, sans contrôle, charge de 16.2 ; dans le contrôle, les deux fichiers de la 0.1.46 ont
donné 34.9 et 35.5 ms sans pause et 24.9 à 25.6 ms avec une pause :

| Pause avant la première requête, s | 0.1.46 | 0.1.47 |
| ---: | ---: | ---: |
| 0.0 | 35.8 | 34.9 |
| 0.2 | 25.5 | 24.4 |
| 0.5 | 25.5 | 24.5 |
| 1.0 | 26.0 | 24.3 |

### Ce que coûtent en temps les deux arènes avec la 0.1.47

La 0.1.46 a mesuré le prix d'une borne des arènes avec la variable fixée à la main. Ici, le candidat
lui-même a été mesuré dans trois réglages à tour de rôle : la variable non fixée dans
l'environnement du serveur, de sorte que Rusterpret fixe deux arènes (deux fois, A et B, le
contrôle), et la variable fixée vide par l'opérateur, qui parvient inchangée au processus d'analyse
et ne borne rien. Le 2026-12-30, de 22:11 à 22:39, 15 tours à tour de rôle et 15 dans l'ordre
inverse, avec `research/2026-12-30-0.1.47/measurement/arenas047.py` ; charge de 18.6 à 20.8, dont la
mesure elle-même fait environ 4, pression du disque de 2.9 à 4.5 pour cent sur 300 s. La médiane des
tours avec le plus bas et le plus haut :

| Mesure | Ordre | fixée par Rusterpret, A | vide de la part de l'opérateur | fixée par Rusterpret, B | A contre B, pour cent |
| --- | --- | ---: | ---: | ---: | ---: |
| requête après une modification d'une page de 196 lignes à côté du plus grand programme, ms | premier | 34.31 (29.94 à 35.13) | 34.36 (33.21 à 35.38) | 34.48 (30.51 à 35.11) | 0.5 |
| requête après une modification d'une page de 196 lignes à côté du plus grand programme, ms | inverse | 30.89 (29.63 à 34.90) | 31.16 (29.80 à 35.13) | 30.73 (30.13 à 35.20) | 0.5 |
| première requête pour le plus grand programme, ms | premier | 113.19 (103.62 à 118.03) | 116.48 (114.87 à 120.79) | 112.62 (103.83 à 120.05) | 0.5 |
| première requête pour le plus grand programme, ms | inverse | 109.28 (102.05 à 119.87) | 111.84 (104.81 à 131.08) | 105.12 (101.56 à 131.87) | 4.0 |
| requête après une modification de la page d'un projet avec un crate, ms | premier | 6.62 (6.32 à 7.07) | 6.69 (6.47 à 7.27) | 6.96 (6.48 à 7.37) | 5.2 |
| requête après une modification de la page d'un projet avec un crate, ms | inverse | 6.65 (6.43 à 7.17) | 6.71 (6.57 à 7.31) | 6.75 (6.52 à 7.19) | 1.5 |
| préparations par seconde, quatre clients sur quatre pages | premier | 95.17 (89.25 à 97.17) | 94.98 (91.80 à 97.03) | 95.30 (88.71 à 99.19) | 0.1 |
| préparations par seconde, quatre clients sur quatre pages | inverse | 92.33 (85.38 à 97.15) | 93.45 (89.89 à 96.62) | 92.19 (86.74 à 98.12) | 0.2 |
| préparations par seconde, huit clients sur huit pages | premier | 94.41 (90.35 à 95.77) | 91.85 (89.59 à 94.87) | 93.94 (92.54 à 96.76) | 0.5 |
| préparations par seconde, huit clients sur huit pages | inverse | 92.95 (90.95 à 95.18) | 90.74 (86.08 à 93.05) | 91.52 (90.22 à 97.16) | 1.6 |

- **Le contrôle tient dans les deux ordres pour trois des cinq :** la requête après une modification
  et les deux avec plusieurs clients. Pour la première requête du plus grand programme, il tient
  dans le premier ordre (0.5 pour cent) et pas dans l'ordre inverse (4.0 pour cent), pour le projet
  avec un crate dans l'ordre inverse (1.5 pour cent) et pas dans le premier (5.2 pour cent) ; ces
  deux moitiés sont des exécutions de recherche.
- **La requête après une modification :** 34.36 à côté de 34.31 et 34.48 ms, et 31.16 à côté de
  30.89 et 30.73 ms. Aucun écart.
- **La première requête du plus grand programme, premier ordre :** avec deux arènes 112.62 et 113.19
  ms, sans borne 116.48 ms, 2.9 à 3.4 pour cent de plus sans la borne ; les plages se chevauchent.
- **Huit clients sur huit pages :** avec deux arènes 94.41 et 93.94 préparations par seconde, sans
  borne 91.85, et 92.95 et 91.52 à côté de 90.74. Lue en préparations par seconde, la borne est ici
  0.9 à 2.8 pour cent plus rapide, pas plus lente ; le contrôle se trouve à 0.5 et 1.6 pour cent.
- **Aucun prix net.** Rien dans cette mesure ne montre que les deux arènes coûtent du temps. Ce
  qu'elle ne peut pas exclure, c'est une petite différence dans un sens ou dans l'autre à huit
  préparations en même temps.
- **La requête après une modification a deux niveaux.** Sa médiane est de 34.3 à 34.5 ms dans le
  premier ordre et de 30.7 à 31.2 ms dans l'ordre inverse, avec la même plage d'environ 30 à 35 ms
  dans les deux. Vu, pas examiné (M19).

### Deux arènes pour le processus d'analyse sous Linux

La 0.1.46 a mesuré ce que coûte en temps le fait de borner les arènes de glibc dans le processus
d'analyse, et a trouvé que deux arènes ne coûtent rien (« Les arènes du processus d'analyse » sous
la 0.1.46). La deuxième partie de cette règle était restée ouverte : la mémoire après 100,000
préparations avec deux arènes contre aucune. Mesuré le 2026-12-30 de 11:02 à 12:39 avec la 0.1.46
telle qu'installée par l'installeur en une ligne (2,839,256 octets), la phase `long` de
`measure.py` : quatre clients sur quatre pages, chaque préparation une modification d'une page de
196 lignes, 100,000 préparations par exécution, la mémoire lue après chaque tranche de 4,000.
`MALLOC_ARENA_MAX` était fixée pour le serveur et donc héritée par ses quatre processus d'analyse.
Quatre exécutions dans l'ordre aucune, 2, 2, aucune (`research/2026-12-30-0.1.47/arenas/memory/`).
Mémoire anonyme en MiB :

| Exécution | un processus d'analyse, le plus haut | serveur et quatre processus d'analyse, le plus haut | serveur et quatre processus d'analyse, à la fin |
| --- | ---: | ---: | ---: |
| sans borne, première | 124.0 | 469.2 | 355.7 |
| `MALLOC_ARENA_MAX=2`, première | 56.7 | 247.9 | 200.8 |
| `MALLOC_ARENA_MAX=2`, deuxième | 56.9 | 243.2 | 239.2 |
| sans borne, deuxième | 110.0 | 431.6 | 430.5 |

Avec deux arènes, le serveur et ses quatre processus d'analyse ont tenu au plus 243.2 et 247.9 MiB,
sans borne 431.6 et 469.2 MiB : 43 à 48 pour cent de moins, et aucune exécution avec deux arènes n'a
atteint une exécution sans. Un processus d'analyse a tenu au plus 56.9 MiB contre 110.0 et
124.0 MiB.

Les temps de ces quatre exécutions ne comptent pas et ne sont pas donnés : le travail d'un autre
utilisateur faisait la charge de la machine, 17 à 28 aux fins des exécutions. La pression du disque
sur 300 s était de 5 à 22 pour cent. Une première exécution sans borne a été arrêtée et ne fait pas
partie des quatre, parce qu'un dossier avec son cache était supprimé à côté d'elle.

Selon la règle, deux est le plus petit nombre d'arènes sans prix en temps, et il retire 43 à 48
pour cent de la mémoire. Ainsi, à partir de la 0.1.47, le serveur démarre son processus d'analyse
sous Linux avec `MALLOC_ARENA_MAX=2` quand la variable n'est pas fixée dans son propre
environnement. Une valeur que l'opérateur fixe, même vide, parvient inchangée au processus
d'analyse. La mémoire a été mesurée avec la variable fixée à la main pour la 0.1.46, pas avec le
programme de la 0.1.47 ; ce que coûte la première requête après une modification avec le candidat
lui-même se trouve dans les tours de cette version. Rien n'est fixé sur macOS : rien n'y a été
mesuré avec cette variable.

## 0.1.46

La 0.1.46 relève la limite de fichiers ouverts du serveur à son démarrage, supprime ce qu'un serveur
terminé ayant le même numéro de processus avait laissé dans le dossier du cache, et laisse le shell
qui démarre cargo fixer la limite de `--analysis-memory`. Rien de cela ne se trouve sur le chemin de
l'interpréteur ; le dernier point se trouve sur le chemin de chaque appel de cargo. Mesurée sur
`a17d97c7`, dont le `src` est celui du candidat `88d3e346`, en tours à tour de rôle de programmes
installés, comme le prix de la limite pour cargo, avec chaque phase de `measure.py`, et avec les
arènes du processus d'analyse que la 0.1.45 avait laissées ouvertes.

### Les programmes installés à tour de rôle dans la 0.1.46

| | |
| --- | --- |
| Date | 2026-12-29, de 20:27 à 20:33 |
| Matériel | la machine de test Linux, voir « Comment mesurer » |
| Programmes | la 0.1.40 et la 0.1.45 telles qu'installées depuis crates.io, la 0.1.46 installée depuis sa crate empaquetée de `a17d97c7` hors du checkout, 2,839,176 octets, les mêmes octets qu'une compilation release du checkout |
| Charge | `fib(27)`, 30 requêtes ; 5 requêtes que la limite de pas termine ; 300 requêtes de `/vorgaenge?status=offen` (`vorgaenge.rs` avec `records.rs`) ; chaque programme redémarré à chaque tour |
| Exécutions | 15 tours à tour de rôle, deux fois, la deuxième fois dans l'ordre inverse ; la médiane des médianes des tours |
| La machine | calme : charge de 0.93 à 1.96, pression du disque au plus de 9.3 pour cent sur 300 s (`research/2026-12-29-0.1.46/rounds/`) |

| Programme | fib(27), premier passage, ms | ordre inverse, ms | limite de pas, premier passage, ms | ordre inverse, ms | `vorgaenge.rs`, premier passage, ms | ordre inverse, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.558 (31.088 à 32.078) | 31.407 (30.955 à 31.740) | 478.137 | 478.544 | 0.434 | 0.434 |
| 0.1.45 | 31.498 (31.095 à 34.898) | 31.545 (31.115 à 32.340) | 477.627 | 480.040 | 0.434 | 0.434 |
| 0.1.46 | 31.548 (31.129 à 32.026) | 31.633 (31.235 à 32.449) | 481.770 | 473.865 | 0.435 | 0.434 |

- **fib(27) :** la 0.1.46 se trouve 0.2 et 0.3 pour cent au-dessus de la 0.1.45 ; à côté de la
  version fixe 0.1.40, elle se trouve 0.03 pour cent en dessous et 0.7 pour cent au-dessus.
- **La requête arrêtée par la limite de pas :** 0.9 pour cent au-dessus et 1.3 pour cent sous la
  0.1.45, 0.8 pour cent au-dessus et 1.0 pour cent sous la 0.1.40. Tout se trouve sous le seuil de 4
  pour cent : aucune différence que cette mesure puisse distinguer.
- **`vorgaenge.rs` :** les trois versions prennent 0.434 à 0.435 ms avec les mêmes 9957 pas. Les 2.7
  à 6.0 pour cent dont la 0.1.45 se trouvait au-dessus de la 0.1.44 dans sa mesure complète ne sont
  pas revenus ; M18 dans `CONTRIBUTING.md` est ainsi clos.

### La mesure complète de la 0.1.46

Mesuré de 20:46 à 22:25 le 2026-12-29 sur une machine calme, avant le tag. Chaque phase de
`measure.py` a tourné avec les deux programmes installés, la 0.1.45 depuis crates.io avec 2,830,128
octets et la 0.1.46 depuis sa crate empaquetée avec 2,839,176 octets
(`research/2026-12-29-0.1.46/measurement/`). Les 30 attentes d'une charge inférieure à 0.9 l'ont
toutes atteinte, la plus longue après 285 s, et d'autres processus ont utilisé jusqu'à 0.10
processeur pendant une exécution. La pression d'entrée et de sortie que signale le noyau a été lue à
la main environ toutes les cinq minutes : 0.1 à 13.3 pour cent sur 300 s, et au plus 45.0 pour cent
sur 10 s. La médiane et le p95 les plus bas et les plus hauts de trois exécutions à tour de rôle,
avec les bibliothèques retirées du cache de pages avant chacune, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.45 | 0.1.45 p95 | Médiane 0.1.46 | 0.1.46 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.997 à 7.311 | 8.180 à 11.377 | 7.068 à 7.201 | 7.848 à 8.171 |
| première requête d'un processus neuf | 20 | 35.705 à 37.110 | 44.177 à 59.278 | 36.459 à 37.914 | 49.530 à 57.041 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.148 à 0.168 | 0.183 à 0.229 | 0.150 à 0.162 | 0.188 à 0.225 |
| requête après une modification, 7 lignes | 300 | 6.282 à 6.403 | 7.329 à 9.128 | 6.272 à 6.375 | 7.085 à 9.417 |
| requête après une modification, 59 lignes | 300 | 7.936 à 8.070 | 8.894 à 11.032 | 7.917 à 8.168 | 8.571 à 11.116 |
| requête après une modification, erreur de type | 300 | 10.476 à 10.597 | 11.764 à 15.763 | 10.401 à 10.448 | 11.093 à 14.923 |
| requête après une modification, 196 lignes | 300 | 35.375 à 35.526 | 43.731 à 46.322 | 35.508 à 35.813 | 45.976 à 47.815 |
| requête après une modification d'un module, 101 lignes | 300 | 24.610 à 24.863 | 32.120 à 33.874 | 24.678 à 24.789 | 31.890 à 33.917 |
| requête fib(27) interprétée | 30 | 30.489 à 31.093 | 32.079 à 32.649 | 31.459 à 31.646 | 32.876 à 33.165 |
| requête arrêtée par la limite de pas | 10 | 464.662 à 480.367 | 482.516 à 490.815 | 480.947 à 490.833 | 492.264 à 504.371 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 78.066 à 78.204 | 79.087 à 79.418 | 77.936 à 78.194 | 79.072 à 113.157 |
| formulaire pour une affaire déjà stockée | 300 | 0.401 à 0.422 | 0.487 à 0.754 | 0.437 à 0.439 | 0.773 à 0.780 |
| liste lue depuis le stockage | 300 | 0.375 à 0.398 | 0.400 à 0.458 | 0.374 à 0.403 | 0.430 à 0.458 |

- **Les requêtes après une modification se chevauchent,** pour 7, 59 et 196 lignes et le module ;
  l'erreur de type se trouve plus bas, 10.401 à 10.448 ms à côté de 10.476 à 10.597 ms, 0.7 à 1.4
  pour cent de moins. Les 1.1 à 4.0 pour cent dont la 0.1.45 se trouvait au-dessus de la 0.1.44 dans
  ces lignes (M18) ont été examinés de près auparavant avec des programmes construits de la même
  façon, 20 tours à tour de rôle et 20 dans l'ordre inverse : 1.0 et 1.2 pour cent pour 7 lignes,
  sous le seuil de 2 pour cent (`CONTRIBUTING.md`).
- **Les lignes de l'interpréteur s'écartent dans cette mesure :** fib(27) 31.459 à 31.646 ms à côté
  de 30.489 à 31.093 ms, 1.8 à 3.2 pour cent de plus, et la requête arrêtée par la limite de pas
  480.947 à 490.833 ms à côté de 464.662 à 480.367 ms, 2.2 à 3.5 pour cent de plus. Sous le seuil de
  4 pour cent. Les tours à tour de rôle plus haut, faits pour cette question, donnent 0.2 et 0.3
  pour cent pour fib(27) ; et la 0.1.45 a pris 31.078 à 31.655 ms dans sa propre mesure complète la
  veille. Aucune cause n'est avancée.
- **Les onze programmes d'exemple se chevauchent,** `vorgaenge.rs` avec `records.rs` 0.323 à 0.369
  ms avec la 0.1.46 à côté de 0.334 à 0.369 ms avec la 0.1.45, avec les mêmes pas.
- **Le formulaire pour une affaire déjà stockée** prend 0.437 à 0.439 ms à côté de 0.401 à 0.422 ms,
  des plages qui ne se chevauchent pas, 0.017 à 0.036 ms de plus ; la liste lue depuis le même
  stockage se chevauche. Cette mesure n'a pas fait tourner les programmes à tour de rôle. En tours à
  tour de rôle des 0.1.40, 0.1.45 et 0.1.46 installées, les mêmes 15 tours et 15 dans l'ordre
  inverse que pour `vorgaenge.rs` et avec la même page de `examples/ablage`, la médiane de 300 de
  ces formulaires par tour est de 0.526 et 0.524 ms avec la 0.1.46, 0.528 et 0.525 ms avec la 0.1.45
  et 0.526 et 0.525 ms avec la 0.1.40, et celle de la liste de 0.494 et 0.491 ms, 0.494 et 0.493 ms,
  0.495 et 0.494 ms ; aucune différence (`research/2026-12-29-0.1.46/form/`). Le client de ces tours
  est un script en Python et non le test, ses temps ne sont donc pas ceux du tableau.
- **Le binaire est plus grand de 9,048 octets** que celui de la 0.1.45 telle qu'installée, 2,839,176
  à côté de 2,830,128 octets ; aucune cause n'est avancée.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.1 à 35.4 ms en médiane
  avec un client et 35.6 à 35.8 ms avec quatre clients sur quatre pages sur une machine au repos, et
  100.1 à 100.9 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client,
  le processus d'analyse tient 63.2 à 63.8 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 134.2 MiB
  avec la 0.1.46 et 136.1 MiB avec la 0.1.45.
- **La longue exécution, quatre clients sur quatre pages,** 100,000 préparations avec la 0.1.46 et
  20,000 avec la 0.1.45 : après 20,000 les processus d'analyse tiennent ensemble 290.7 MiB de
  mémoire anonyme là où la 0.1.45 tient 292.5 MiB, et 314.1 MiB après 100,000 ; avec le serveur
  316.8, 318.2 et 344.4 MiB. Un processus d'analyse tenait 73.5 MiB à 44,000 préparations et 93.0
  MiB à 52,000, et est resté près de cette valeur, un palier du genre décrit sous la 0.1.44 (M1).
- **L'interface :** la première requête après une modification de la page de 8 lignes prend 5.976 à
  6.633 ms en médiane sur les quatre voies et les trois exécutions, là où la 0.1.45 donnait 5.985 à
  6.776 ms.
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 21.30 à 21.56 ms en médiane ; les deux processus d'une session tiennent 131.1 à 131.2
  MiB après son premier aperçu. Mesuré avec la compilation release du checkout de `a17d97c7`, comme
  le fait la phase.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  435 à 443 ms, les démarrages suivants prennent 134.71 à 138.18 ms ; la requête après une
  modification de la page prend 6.87 à 7.02 ms en médiane, après une modification de `Cargo.toml`
  133.35 à 134.08 ms. Avec un paquet qui a d'autres vérifications des dépassements, les démarrages
  suivants prennent 250.61 à 252.41 ms et la requête après une modification de `Cargo.toml` 246.81 à
  247.12 ms. La première préparation des dépendances prenait 396 à 423 ms avec la 0.1.45 la veille
  au soir, et cette mesure n'a pas fait tourner les deux à tour de rôle. En 15 tours à tour de rôle
  et 15 dans l'ordre inverse, chaque démarrage avec un dossier de cache neuf, un projet neuf et un
  `CARGO_HOME` neuf (la bibliothèque standard préparée liée dans le dossier neuf), la première
  préparation des dépendances prend 412.0 et 400.0 ms en médiane des tours avec la 0.1.46 et 422.0
  et 415.0 ms avec la 0.1.45, 2.4 et 3.6 pour cent de moins ; un démarrage a pris 2.2 s avec la
  0.1.46 dans la première exécution et un autre 2.6 s avec la 0.1.45 dans l'exécution inverse, tous
  deux comptés (`research/2026-12-29-0.1.46/crate-start/`).

### Le démarrage de la 0.1.46

Le démarrage relève la limite de fichiers ouverts avec deux appels du système ; la mesure ne montre
aucun changement : du démarrage du processus à l'ouverture du port, 7.068 à 7.201 ms à côté de 6.997
à 7.311 ms, la première requête d'un processus neuf 36.459 à 37.914 ms à côté de 35.705 à 37.110 ms.
La phase `pause`, 15 démarrages par pause avant la première requête, médianes en millisecondes :

| Pause avant la première requête, s | 0.1.45 | 0.1.46 |
| ---: | ---: | ---: |
| 0.0 | 36.2 | 36.5 |
| 0.2 | 24.8 | 24.8 |
| 0.5 | 24.7 | 24.6 |
| 1.0 | 24.8 | 24.8 |

### Le prix de la limite de mémoire pour cargo (H8)

Chaque appel de cargo passe désormais par un shell qui fixe la limite ou, sans l'option, rien. La
0.1.45 installée, la 0.1.46 installée, et la 0.1.46 avec `--analysis-memory 4096`, sur le projet
avec un crate de `research/2026-12-04-first-crate/project` : 15 tours à tour de rôle après un tour
d'échauffement, puis 15 dans l'ordre inverse ; par tour, la première requête après le démarrage d'un
serveur et la médiane de 10 requêtes après une modification de `Cargo.toml`, qui exécute de nouveau
cargo (`research/2026-12-29-0.1.46/h8-price/`). Médianes des tours, en millisecondes.

| Programme | après une modification de `Cargo.toml`, premier passage | ordre inverse | première requête, premier passage | ordre inverse |
| --- | ---: | ---: | ---: | ---: |
| 0.1.45 | 124.9 | 125.6 | 37.8 | 38.6 |
| 0.1.46 | 125.6 | 125.8 | 37.3 | 37.7 |
| 0.1.46 avec `--analysis-memory 4096` | 126.4 | 125.9 | 38.0 | 38.5 |

La requête après une modification de `Cargo.toml` prend 0.2 et 0.6 pour cent de plus sans l'option
et 0.2 et 1.2 pour cent de plus avec elle. Le premier démarrage avec un dossier de cache vide, qui
prépare la bibliothèque standard par le même shell, jusqu'à la réponse `42`, trois fois à tour de
rôle : 14.14, 15.06 et 15.07 s avec la 0.1.45, 14.96, 14.95 et 14.79 s avec la 0.1.46, 15.00, 14.73
et 14.82 s avec l'option ; aucune différence que la mesure puisse montrer, avec trois exécutions.

### Les arènes du processus d'analyse

Mesuré pour la question laissée ouverte par la 0.1.45 (M1 dans `CONTRIBUTING.md`) : ce que coûte en
temps le fait de borner les arènes de glibc dans le processus d'analyse avec `MALLOC_ARENA_MAX`.
Rien n'a été changé dans la 0.1.46 ; ce sont des mesures. La 0.1.45 installée depuis sa crate
empaquetée de `e27d2df0`, la variable fixée pour le serveur et donc héritée par le processus
d'analyse, cinq réglages par tour : aucun, 1, 2, 4 et de nouveau aucun, les deux sans variable
servant de témoin. 15 tours et 15 de plus dans l'ordre inverse, le 2026-12-29 de 19:36 à 20:23, la
pression du disque au plus de 10.6 pour cent sur 300 s (`research/2026-12-29-0.1.46/arenas/`). Par
tour : la première requête d'un processus neuf qui prépare `forms.rs`, le plus grand programme des
tests, la médiane de 30 modifications d'une page de 196 lignes, la médiane de 10 modifications de la
page du projet avec un crate, et les préparations par seconde de quatre et de huit clients, chacun
sur sa propre page. Un réglage a un prix quand il est pire que la moyenne des deux témoins de plus
que ceux-ci ne s'écartent l'un de l'autre.

| Réglage | modification, ms | première requête, ms | modification avec un crate, ms | quatre clients, par s | huit clients, par s |
| --- | ---: | ---: | ---: | ---: | ---: |
| aucun (A), premier passage / ordre inverse | 34.64 / 34.71 | 113.08 / 114.52 | 7.06 / 6.97 | 109.33 / 108.57 | 103.63 / 103.56 |
| aucun (B) | 35.05 / 34.54 | 114.00 / 114.61 | 6.91 / 6.93 | 109.68 / 108.87 | 104.67 / 103.79 |
| 1 | 39.53 / 39.52 | 127.28 / 127.55 | 6.87 / 6.98 | 97.62 / 97.53 | 94.72 / 94.88 |
| 2 | 34.10 / 34.58 | 112.40 / 110.68 | 6.98 / 6.89 | 109.36 / 110.10 | 107.51 / 106.71 |
| 4 | 34.66 / 34.81 | 114.07 / 114.60 | 6.92 / 7.01 | 108.75 / 108.40 | 103.78 / 103.56 |

Les deux témoins s'écartent de 0.08 à 2.07 pour cent. Une arène coûte 8.5 à 14.1 pour cent dans
chaque mesure sauf la modification avec un crate. Deux arènes ne coûtent rien dans aucune mesure ni
dans aucun ordre : −3.4 à +0.1 pour cent, et huit clients préparent 2.9 et 3.2 pour cent de plus par
seconde. Quatre arènes restent dans l'écart des témoins. Selon la règle, deux est le plus petit
nombre sans prix. La deuxième partie de la règle, la mémoire après 100,000 préparations avec deux
arènes contre aucune, n'a pas été mesurée ; elle décide si la 0.1.47 fixe la variable pour le
processus d'analyse.

## 0.1.45

La 0.1.45 change les valeurs qu'une page et un crate lisent dans l'environnement, la façon dont sont
répondues quelques limites d'un projet, et ce que l'interpréteur écrit depuis le tampon de la sortie
standard après avoir arrêté une page (W6). Ce sauvetage a besoin des emplacements des champs du
tampon, que l'analyse trouve dans la disposition de la bibliothèque standard ; il touche donc le
chemin d'une préparation. Mesurée sur le code du tag, `e27d2df0`, en tours à tour de rôle de
programmes installés et avec chaque phase de `measure.py` ; les arènes du processus d'analyse n'ont
pas été mesurées pour cette version.

### Les programmes installés à tour de rôle dans la 0.1.45

| | |
| --- | --- |
| Date | 2026-12-28, de 22:53 à 22:59 |
| Matériel | la machine de test Linux, voir « Comment mesurer » |
| Programmes | la 0.1.40 et la 0.1.44 telles qu'installées depuis crates.io, la 0.1.45 installée depuis sa crate empaquetée de `e27d2df0` hors du checkout, 2,830,048 octets, les mêmes octets qu'une compilation release du checkout |
| Charge | `fib(27)`, 30 requêtes après 3 d'échauffement, et 5 requêtes que la limite de pas termine ; chaque programme redémarré à chaque tour |
| Exécutions | 15 tours à tour de rôle, deux fois, la deuxième fois dans l'ordre inverse ; la médiane des médianes des tours |
| La machine | calme : aucun autre processus au-dessus de 1 pour cent d'un processeur, charge de 0.95 à 0.97, pression du disque de 0.01 à 0.16 pour cent sur 60 s (`research/2026-12-28-0.1.45/measurement/`) |

| Programme | fib(27), premier passage, ms | ordre inverse, ms | limite de pas, premier passage, ms | ordre inverse, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.501 (31.034 à 31.868) | 31.496 (31.368 à 31.692) | 466.291 | 478.431 |
| 0.1.44 | 31.955 (31.579 à 32.515) | 32.124 (31.727 à 32.879) | 483.788 | 485.420 |
| 0.1.45 | 31.788 (31.475 à 32.612) | 31.884 (31.668 à 32.328) | 482.883 | 483.691 |

- **fib(27) :** la 0.1.45 se trouve 0.5 et 0.7 pour cent sous la 0.1.44, et 0.9 et 1.2 pour cent
  au-dessus de la version fixe 0.1.40.
- **La requête arrêtée par la limite de pas :** 0.2 et 0.4 pour cent sous la 0.1.44 ; à côté de la
  0.1.40, 483.3 ms contre 472.4 ms comme médiane des médianes, 2.3 pour cent plus haut (3.6 et 1.1
  pour cent dans les deux passages). Tout se trouve sous le seuil de 4 pour cent : aucune différence
  que cette mesure puisse distinguer.

### La mesure complète de la 0.1.45

Mesuré de 23:00 le 2026-12-28 à 00:37 sur une machine calme, avant le tag. Chaque phase de
`measure.py` a tourné avec les deux programmes installés, la 0.1.44 depuis crates.io avec 2,762,608
octets et la 0.1.45 depuis sa crate empaquetée avec 2,830,048 octets
(`research/2026-12-28-0.1.45/measurement/`). Les 37 attentes d'une charge inférieure à 0.9 l'ont
toutes atteinte, la plus longue après 125 s, et d'autres processus ont utilisé jusqu'à 0.11
processeur pendant une exécution. La pression d'entrée et de sortie que signale le noyau, lue toutes
les 30 s pendant toute l'exécution, était de 0.1 pour cent des 10 dernières s en médiane, de 28.4
pour cent au p95 et de 55.2 pour cent au plus. La médiane et le p95 les plus bas et les plus hauts
de trois exécutions à tour de rôle, avec les bibliothèques retirées du cache de pages avant chacune,
en millisecondes.

| Mesure | Échantillons | Médiane 0.1.44 | 0.1.44 p95 | Médiane 0.1.45 | 0.1.45 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.974 à 7.784 | 9.999 à 11.043 | 7.028 à 7.173 | 7.685 à 11.003 |
| première requête d'un processus neuf | 20 | 35.262 à 37.382 | 49.304 à 58.307 | 36.252 à 36.917 | 50.879 à 59.642 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.167 à 0.200 | 0.197 à 0.252 | 0.148 à 0.176 | 0.181 à 0.231 |
| requête après une modification, 7 lignes | 300 | 6.143 à 6.203 | 9.105 à 9.381 | 6.208 à 6.450 | 7.504 à 8.737 |
| requête après une modification, 59 lignes | 300 | 7.769 à 7.912 | 8.497 à 8.912 | 7.876 à 8.159 | 9.009 à 11.254 |
| requête après une modification, erreur de type | 300 | 10.445 à 10.482 | 11.168 à 11.411 | 10.469 à 10.522 | 13.318 à 15.243 |
| requête après une modification, 196 lignes | 300 | 35.239 à 35.772 | 44.437 à 47.943 | 35.422 à 35.684 | 42.924 à 47.300 |
| requête après une modification d'un module, 101 lignes | 300 | 24.710 à 24.878 | 32.844 à 34.179 | 24.653 à 24.690 | 33.160 à 34.858 |
| requête fib(27) interprétée | 30 | 31.613 à 32.749 | 33.185 à 37.940 | 31.078 à 31.655 | 32.827 à 33.251 |
| requête arrêtée par la limite de pas | 10 | 475.449 à 491.510 | 495.587 à 503.619 | 476.523 à 486.511 | 492.364 à 579.681 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.011 à 67.030 | 68.068 à 78.263 | 67.008 à 67.049 | 67.997 à 92.767 |
| formulaire pour une affaire déjà stockée | 300 | 0.408 à 0.444 | 0.772 à 0.785 | 0.433 à 0.442 | 0.701 à 0.803 |
| liste lue depuis le stockage | 300 | 0.378 à 0.398 | 0.424 à 0.671 | 0.376 à 0.436 | 0.432 à 0.477 |

- **La requête après une modification d'une petite page se trouve au-dessus de la 0.1.44,** la
  médiane la plus basse contre la plus basse et la plus haute contre la plus haute : 6.208 à 6.450
  ms à côté de 6.143 à 6.203 ms pour 7 lignes, 7.876 à 8.159 ms à côté de 7.769 à 7.912 ms pour 59
  lignes, 0.065 à 0.247 ms ou 1.1 à 4.0 pour cent de plus. Avec les bibliothèques écrites dans le
  cache de pages juste avant, 5.496 à 5.643 ms à côté de 5.461 à 5.566 ms et 7.266 à 7.369 ms à côté
  de 7.181 à 7.269 ms, 0.035 à 0.100 ms ou 0.6 à 1.4 pour cent de plus. La recherche de l'adresse de
  la sortie standard qui reste dans chaque préparation explique environ 0.05 ms selon la sonde
  ci-dessous ; le reste n'est pas expliqué et reste ouvert pour la 0.1.46 (M18 dans
  `CONTRIBUTING.md`). Le prix de 4 à 5 ms qu'avait le premier état de W6 a disparu ; voir « Un prix
  trouvé avant le tag ».
- **Les lignes de l'interpréteur se chevauchent ou se trouvent plus bas :** fib(27) prend 31.078 à
  31.655 ms à côté de 31.613 à 32.749 ms, la requête arrêtée par la limite de pas 476.523 à 486.511
  ms à côté de 475.449 à 491.510 ms. Cela concorde avec les tours à tour de rôle plus haut.
- **Des onze programmes d'exemple, un se trouve hors des plages,** `vorgaenge.rs` avec `records.rs`
  : 0.335 à 0.340 ms avec la 0.1.45 à côté de 0.316 à 0.331 ms avec la 0.1.44, avec les mêmes pas,
  2.7 à 6.0 pour cent de plus. Les plages ne se chevauchent pas. Dans la mesure de `5fd440a0`, dont
  l'interpréteur est le même code, il se trouvait sous la 0.1.44 (0.327 à 0.342 ms à côté de 0.341 à
  0.373 ms) ; cela plaide pour une dispersion entre les exécutions sans la montrer. Non tranché ;
  c'est ouvert pour la 0.1.46 (M18 dans `CONTRIBUTING.md`).
- **Le premier démarrage avec un dossier de cache vide** prend 14.25, 14.83 et 14.78 s avec la
  0.1.45 et 14.91, 14.98 et 14.58 s avec la 0.1.44, trois démarrages chacun à tour de rôle.
- **Le binaire est plus grand de 67,440 octets** que celui de la 0.1.44 telle qu'installée,
  2,830,048 à côté de 2,762,608 octets ; aucune cause n'est avancée.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.4 à 35.7 ms en médiane
  avec un client et 35.5 à 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et
  100.3 à 102.5 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client,
  le processus d'analyse tient 62.5 à 63.6 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 133.8 MiB
  avec la 0.1.45 et 134.6 MiB avec la 0.1.44.
- **La longue exécution, quatre clients sur quatre pages,** 100,000 préparations avec la 0.1.45 et
  20,000 avec la 0.1.44 : après 20,000 les processus d'analyse tiennent ensemble 292.7 MiB de
  mémoire anonyme là où la 0.1.44 tient 277.7 MiB, et 353.5 MiB après 100,000 ; avec le serveur
  319.9, 306.1 et 380.4 MiB. Ce sont des exécutions isolées tirées de la dispersion décrite sous la
  0.1.44 (M1) ; elles ne montrent aucune différence entre les versions.
- **L'interface :** la première requête après une modification de la page de 8 lignes prend 5.985 à
  6.776 ms en médiane sur les quatre voies et les trois exécutions, là où la mesure de `5fd440a0`
  donnait 10.078 à 11.129 ms dans sa première exécution.
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 21.99 à 22.33 ms en médiane ; les deux processus d'une session tiennent 131.0 à 131.1
  MiB après son premier aperçu. Mesuré avec la compilation release du checkout de `e27d2df0`, comme
  le fait la phase.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  396 à 423 ms, les démarrages suivants prennent 134.16 à 137.40 ms ; la requête après une
  modification de la page prend 6.86 à 7.14 ms en médiane, après une modification de `Cargo.toml`
  132.59 à 133.25 ms. Avec un paquet qui a d'autres vérifications des dépassements, les démarrages
  suivants prennent 246.58 à 255.86 ms et la requête après une modification de `Cargo.toml` 245.54 à
  248.78 ms.

### Le démarrage de la 0.1.45

La 0.1.45 ne change rien au démarrage du serveur, et la mesure n'en montre rien : du démarrage du
processus à l'ouverture du port, 7.028 à 7.173 ms à côté de 6.974 à 7.784 ms, la première requête
d'un processus neuf 36.252 à 36.917 ms à côté de 35.262 à 37.382 ms, le premier démarrage avec un
dossier de cache vide 14.25 à 14.83 s à côté de 14.58 à 14.98 s. La phase `pause`, 15 démarrages par
pause avant la première requête, médianes en millisecondes :

| Pause avant la première requête, s | 0.1.44 | 0.1.45 |
| ---: | ---: | ---: |
| 0.0 | 35.1 | 35.3 |
| 0.2 | 24.5 | 24.2 |
| 0.5 | 24.7 | 24.4 |
| 1.0 | 24.3 | 24.5 |

### Un prix trouvé avant le tag

Le premier candidat de la 0.1.45, `5fd440a0`, a été mesuré de la même façon le même soir, à partir
de 17:46 (`research/2026-12-28-0.1.45/measurement-5fd440a0/`), et sa requête après une modification
prenait 9.798 à 11.651 ms pour 7 lignes et 11.480 à 13.283 ms pour 59 lignes, là où la 0.1.44
prenait 5.457 à 6.189 ms et 7.235 à 8.022 ms. Les lignes de l'interpréteur, le démarrage et le
programme de 196 lignes étaient inchangés. Ces nombres ne sont pas ceux de la 0.1.45 ; ils sont la
raison de la correction. La cause était le premier état du sauvetage W6, qui cherchait la
disposition de la sortie standard à chaque préparation et faisait calculer au compilateur les
chemins visibles de chaque crate pour le nom de `flush_buf`. Des programmes construits de la même
façon depuis `164c2e36`, `ef90dc9e` et la correction, 5 tours à tour de rôle de 100 modifications
chacun, médiane en millisecondes (`research/2026-12-28-0.1.45/edit/`) :

| Programme | avant le sauvetage | le premier état du sauvetage | 0.1.45 |
| --- | ---: | ---: | ---: |
| 7 lignes | 5.435 | 9.588 | 5.505 |
| 59 lignes | 6.963 | 11.163 | 6.989 |
| 196 lignes | 32.768 | 33.240 | 32.773 |

Une sonde de chaque partie de la recherche a donné, pour la page de 7 lignes, 2.97 ms pour
`visible_parent_map` et 0.46 ms pour la disposition du verrou ; pour la page de 196 lignes, dont la
préparation avait déjà calculé cette table, 0.32 ms en tout. La recherche de l'adresse qui reste
dans chaque préparation y a pris 0.05 ms. Comment le programme de 196 lignes en vient à calculer la
table plus tôt n'a pas été exécuté séparément.

### Les arènes du processus d'analyse

Non mesurées pour la 0.1.45. Une exécution sur `5fd440a0` existe
(`research/2026-12-28-0.1.45/measurement-5fd440a0/arenas/`) et n'est pas lue comme un résultat pour
cette version ; la mesure suit avec la 0.1.46.

### La mémoire des processus d'analyse sur macOS (la 0.1.44 telle qu'installée, mesurée pour la 0.1.45)

Exécuté par l'agent « Rusterpret Debugger » sur un Mac17,6 (Apple M5 Max, 18 processeurs logiques,
64 GiB), macOS 27.3, le 2026-12-28 à partir de 02:30, avec `rusterpret` 0.1.44 installé par
`cargo +nightly-2026-11-14 install rusterpret@0.1.44 --locked`
(`research/2026-12-28-0.1.45/mac/memory/evidence/`). La procédure de la phase `long` de
`measure.py` : quatre clients, chacun enregistre sa propre copie d'une page de 196 lignes et la
demande, 100,000 préparations en tout, un échantillon toutes les 4,000. Deux séries. Chaque
préparation a été confirmée dans le journal du serveur, aucune réponse autre que 200 et aucune
erreur de transport. Le Mac entier a utilisé 13.4 à 56.3 pour cent de ses processeurs sur 10 s,
médiane 19.1, mesure comprise.

macOS n'a pas de mémoire anonyme à lire comme Linux. Deux nombres en tiennent lieu : l'empreinte
(`phys_footprint`, la mémoire que le système impute à un processus) et la taille résidente de `ps`.
Aucun des deux n'est comparable à la mémoire anonyme des lignes Linux ci-dessus, et aucune somme ici
n'inclut le serveur.

| | série 1 | série 2 |
| --- | ---: | ---: |
| préparations, temps | 100,000 en 1,237.3 s | 100,000 en 1,004.6 s |
| empreinte de chaque processus d'analyse à partir de 20,000 préparations, MiB | 24.8 à 31.8 | 28.4 à 33.1 |
| empreinte des quatre ensemble à 20,000 et à 100,000, MiB | 108.4 et 105.8 | 117.3 et 115.2 |
| taille résidente des quatre ensemble à 20,000 et à 100,000, MiB | 433.2 et 501.5 | 481.3 et 533.7 |
| taille résidente du serveur à 100,000, MiB | 50.7 | 52.3 |

L'empreinte reste entre 24.8 et 33.1 MiB par processus et ne montre aucun palier selon la règle de
la mesure (une distance d'au moins 1 MiB entre deux paires de points dont la propre dispersion est
au plus de 0.25 MiB) ; deux processus dans chaque série se sont dispersés de plus de 3 MiB en des
points isolés et sont revenus, ce que la règle lit comme ouvert. La taille résidente augmente dans
les deux séries, de 12.3 à 20.3 MiB par processus de 20,000 à 100,000 préparations, et ne se
stabilise pas au cours de l'exécution. Ce dont elle se compose n'a pas été examiné ; c'est ouvert.

### La 0.1.45 sur un Mac, ajoutée le 2026-12-29

Des exécutions isolées de la 0.1.45 publiée sur un Mac avec Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), faites par l'agent « Rusterpret Debugger » lors de la réception du tag, non
par `measure.py` et non sur une machine connue pour être calme
(`research/2026-12-28-0.1.45/mac/v0.1.45/`).

| Quoi | Secondes | 0.1.44, deux jours avant |
| --- | ---: | ---: |
| installateur du tag, dans un emplacement vide | 25.205 | 25.90 |
| `cargo install --locked rusterpret --version 0.1.45` | 23.674 | 18.87 |
| l'installeur en une ligne du README | 25.068 | 19.10 |
| premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 12.143 | 7.872 |
| le même démarrage, jusqu'à ce que la première réponse soit complète | 12.347 | 8.015 |
| un deuxième démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 12.531 | non exécuté |
| le même démarrage, jusqu'à ce que la première réponse soit complète | 12.740 | non exécuté |

Le premier démarrage a pris 4.3 secondes de plus que celui de la 0.1.44 deux jours avant, et les
deux façons d'installer passant par cargo environ 5 secondes de plus. Les deux versions n'ont pas
tourné à tour de rôle, et le cache des fichiers du système n'a été vidé avant aucune d'elles ;
l'examinateur n'y lit aucune perte d'une version. Sous Linux, le premier démarrage est le même avec
les deux versions (voir « La mesure complète de la 0.1.45 »).

Les deux versions ont ensuite tourné à tour de rôle sur ce Mac (Mac17,6, Apple M5 Max, 18
processeurs, 64 GiB de mémoire), chacune installée depuis son tag avec
`cargo install --locked --path`, par un script de l'examinateur et non par `measure.py`
(`research/2026-12-28-0.1.45/mac/coldstart-ab/`). La page est `pub fn run() -> i32 { 6 * 7 }`.
Chaque démarrage avait un nouveau dossier de cache vide, le cache des fichiers du système a été
laissé tel quel, l'ordre au sein d'une paire changeait d'une paire à l'autre, et deux démarrages
d'échauffement par série ne sont pas comptés. Une série a utilisé la toolchain de rustup et une
autre une copie de celle-ci. Dix paires par série, la médiane et l'étendue entière en secondes ;
avec dix exécutions, aucun p95 n'est donné, et la variation est calculée sur les médianes avant
leur arrondi. Chaque démarrage a répondu 200 avec `42`.

| Série | Jusqu'à | 0.1.44 | Étendue | 0.1.45 | Étendue | Variation |
| --- | --- | ---: | --- | ---: | --- | ---: |
| toolchain de rustup | l'affichage de l'adresse | 9.132 | 8.805 à 9.793 | 9.081 | 8.839 à 9.400 | −0.55 % |
| toolchain de rustup | la première réponse complète | 9.307 | 8.969 à 9.963 | 9.252 | 9.002 à 9.566 | −0.59 % |
| une copie de la toolchain | l'affichage de l'adresse | 8.868 | 8.659 à 10.297 | 8.824 | 8.680 à 9.553 | −0.50 % |
| une copie de la toolchain | la première réponse complète | 9.037 | 8.829 à 10.503 | 8.991 | 8.842 à 9.734 | −0.51 % |

Aucune perte n'est visible sur le Mac. La règle fixée avant l'exécution lit une perte à partir de
plus de 5 pour cent en médiane avec des étendues qui ne se chevauchent pas, et « non tranché » dès
qu'une charge d'autres travaux est reconnue dans un démarrage compté. Des machines virtuelles et un
navigateur d'autres travaux ont tourné pendant chacun des 40 démarrages comptés, avec une charge de
7.4 à 12.6 sur une minute, si bien que le verdict selon la règle est « non tranché ». Les 12.1 et
12.5 secondes de la réception ne tenaient pas à la version ; la cause de ces deux démarrages n'est
pas connue.

## 0.1.44

La 0.1.44 change ce que répond une page d'un projet dans quelques cas d'une fonctionnalité instable
et rien de l'interpréteur. Avant le tag, elle a été mesurée en tours à tour de rôle de programmes
installés et avec la phase `crates` de `measure.py` ; l'exécution complète de `measure.py` suit et
sera ajoutée à cette section.

### Les programmes installés à tour de rôle dans la 0.1.44

| | |
| --- | --- |
| Date | 2026-12-27, de 16:07 à 16:14 |
| Matériel | la machine de test Linux, voir « Comment mesurer » |
| Programmes | la 0.1.40 et la 0.1.43 telles qu'installées depuis crates.io (0.1.43 : 2,732,456 octets), la 0.1.44 installée depuis sa crate empaquetée de `751b8159` hors du checkout, 2,762,512 octets, les mêmes octets qu'une compilation installée depuis le checkout |
| Charge | `fib(27)`, 30 requêtes après 3 d'échauffement, et 5 requêtes que la limite de pas termine ; chaque programme redémarré à chaque tour |
| Exécutions | 15 tours à tour de rôle, deux fois, la deuxième fois dans l'ordre inverse ; la médiane des médianes des tours |
| La machine | disque calme (pression de 0 à 3 pour cent) ; **pas calme par ailleurs :** une exécution de Miri d'un autre utilisateur a pris un des 32 processeurs pendant tout le temps, charge de 2.0 à 2.1 |

| Programme | fib(27), premier passage, ms | ordre inverse, ms | limite de pas, premier passage, ms | ordre inverse, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 32.179 (31.981 à 32.681) | 32.084 (31.801 à 32.394) | 486.597 | 485.713 |
| 0.1.43 | 32.039 (31.595 à 32.323) | 31.978 (31.671 à 32.180) | 485.783 | 484.918 |
| 0.1.44 | 32.317 (32.061 à 32.749) | 32.331 (32.001 à 33.186) | 489.880 | 488.997 |

- **fib(27) :** la 0.1.44 se trouve 0.9 et 1.1 pour cent au-dessus de la 0.1.43 et 0.4 et 0.8 pour
  cent au-dessus de la version fixe 0.1.40 ; la requête arrêtée par la limite de pas 0.8 pour cent
  au-dessus de la 0.1.43 dans les deux passages. Tout se trouve sous le seuil de 4 pour cent : aucune
  différence que cette mesure puisse distinguer.
- **Les trois programmes** ont pris environ 1.6 pour cent de plus que sur la machine calme de la
  veille (0.1.40 : 31.619 et 31.647 ms alors). C'est le processeur qu'un autre utilisateur tenait,
  ou le jour ; cela n'a pas été recherché.
  Les nombres absolus ne peuvent pas être comparés avec ceux de la veille ; les écarts à l'intérieur
  des tours le peuvent, parce que les programmes ont tourné à tour de rôle sous la même charge.
- **Dans les quatre passages, la 0.1.44 se trouve 0.4 à 1.1 pour cent au-dessus des versions avec
  lesquelles elle est comparée.** C'est nommé et non lu comme une perte : rien de l'interpréteur n'a
  changé, et c'est de la taille que M16 montre pour l'endroit où le code vient se placer.
- Aucun p95 n'est donné pour ces lignes : un tour est la médiane de 30 requêtes, et l'étendue des 15
  tours figure entre parenthèses.

### Un projet avec un crate dans la 0.1.44

Une seule mesure du candidat, pas des tours à tour de rôle : la phase `crates` de `measure.py`, trois exécutions de la 0.1.44 seule, de 16:20 à 16:22 le même
jour, le même programme, à une charge de 1.0 à 1.3 venant de la même exécution d'un autre
utilisateur ; aucune des trois attentes d'une charge inférieure à 0.9 ne l'a atteinte.

| Mesure | Nombre par exécution | Médiane, trois exécutions, ms | p95, trois exécutions, ms |
| --- | ---: | ---: | ---: |
| premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 424.58 à 426.86 | la même |
| sa préparation des dépendances, selon le journal | 1 | 416 à 418 | la même |
| démarrages suivants sur le même projet | 4 | 132.63 à 135.04 | 134.53 à 136.31 |
| leur préparation des dépendances, selon le journal | 4 | 124 à 125 | 124 à 127 |
| une requête inchangée | 2,000 | 0.42 à 0.43 | 0.51 à 0.56 |
| la première requête après une modification de la page | 200 | 6.50 à 6.66 | 7.27 à 9.76 |
| la première requête après une modification de `Cargo.toml` | 20 | 132.14 à 133.81 | 134.51 à 136.13 |

La mesure complète de la 0.1.43 a donné 392 à 412 ms pour la première préparation, 125 à 129 ms
pour les suivantes, 6.82 à 6.92 ms après une modification de la page et 131.7 à 133.4 ms après une
modification de `Cargo.toml`, un autre jour et sur une machine calme. Les deux n'ont pas été
mesurées à tour de rôle, ce n'est donc pas une comparaison.

### La mémoire des processus d'analyse, mesurée à nouveau le 2026-12-27

Une correction de ce que ce fichier disait de la mémoire des processus d'analyse sur la longue
durée. Il nommait des exécutions isolées : 319.7 MiB avec la 0.1.42 et 338.9 MiB avec la 0.1.43
après 20,000 préparations, 353.3 MiB après 100,000, et les appelait la mémoire des processus
d'analyse, bien que le serveur y fût compté. C'étaient des points d'une dispersion, et aucune
différence entre les versions.

**Cela vaut pour chaque somme de la longue exécution dans ce fichier jusqu'à la mesure complète de la
0.1.43 :** là où une phrase dit que les processus d'analyse tiennent un nombre de MiB après 20,000 ou
100,000 préparations, le nombre est la colonne « anonymous sum » de `measure.py`, qui depuis la 0.1.1
ajoute la mémoire anonyme du serveur, 19 à 29 MiB dans les exécutions du 2026-12-27, à celle des
processus d'analyse. Chacune de ces phrases renvoie ici. Les nombres n'ont pas été recalculés ; les
tableaux des exécutions sous `research/` ont la valeur de chaque processus.

Matériel comme dans « Comment mesurer » ; quatre clients sur quatre pages de 196 lignes, chaque
préparation une modification ; la mémoire anonyme du serveur et de ses quatre processus d'analyse,
lue toutes les 4,000 préparations (le serveur tient 19 à 29 MiB des sommes ci-dessous) ; la 0.1.42,
la 0.1.43 et la 0.1.44 telles qu'installées. 36 exécutions de 17:28 à 22:15 avec la phase `long` de
`measure.py` (`research/2026-12-27-0.1.45/memory/`). La machine n'était pas calme, donc aucun temps
de ces exécutions n'est donné.

| Quoi | Exécutions | Le serveur et ses quatre processus d'analyse, MiB | Un processus d'analyse, MiB |
| --- | ---: | --- | --- |
| 0.1.42 après 20,000 | 8 | 303.6 à 344.1 | 65.8 à 101.1 |
| 0.1.43 après 20,000 | 8 | 310.3 à 375.1 | 65.2 à 93.0 |
| 0.1.44 après 20,000 | 8 | 301.2 à 387.1 | 53.8 à 105.2 |
| 0.1.42 après 100,000 | 1 | 386.1 | 82.3 à 95.2 |
| 0.1.43 après 100,000 | 1 | 358.6 | 73.6 à 93.5 |
| 0.1.44 après 100,000 | 2 | 338.3 et 441.2 | 74.2 à 112.8 |
| 0.1.44 après 500,000 | 1 | 405.3 | 93.6 à 94.9 |
| 0.1.44 après 100,000 avec `MALLOC_ARENA_MAX=1` | 2 | 169.5 et 169.6 | 37.5 à 37.6 |
| 0.1.44 après 100,000 avec `MALLOC_ARENA_MAX=2` | 1 | 226.4 | 38.3 à 56.5 |
| 0.1.44 après 100,000 avec `MALLOC_ARENA_MAX=4` | 1 | 333.8 | 75.8 à 78.4 |

- **Aucune différence entre les versions.** Après 20,000 préparations, chaque version se disperse
  d'une exécution à l'autre autant que les versions sont éloignées l'une de l'autre. Cinq des
  exécutions avaient une compilation fixe à côté d'elles ; les valeurs élevées sont venues aussi
  sans elle.
- **La mémoire se tient sur des paliers.** Un processus se tient près de 73 MiB, près de 93 ou près
  de 112, et change de palier à un moment de l'exécution, vers le haut et aussi vers le bas ; la plus
  haute valeur isolée observée est 113.3 MiB. Le nombre après 20,000 en dit donc trop peu : dans
  chacune des quatre exécutions sur 100,000 sans réglage, la somme a encore augmenté, de 2 à 27 pour
  cent.
- **Les paliers sont des arènes de l'allocateur de mémoire de glibc.** Avec une arène, chaque
  processus tient 37.5 MiB sur 100,000 préparations, dans les deux exécutions, sans palier ; avec
  deux arènes, les paliers sont 38 et 56 MiB. Une arène de plus coûte environ 18 à 19 MiB, et
  l'allocateur en crée une quand deux threads du compilateur demandent au même moment, c'est
  pourquoi la hauteur est une question de moment.
- **Aucune limite supérieure n'a été observée.** Sur 500,000 préparations, aucun processus n'est
  monté au-dessus de 95.4 MiB, mais l'un a changé de palier aussi tard qu'après 400,000, et une
  autre exécution a atteint 112 MiB en 24,000. Rusterpret ne renouvelle jamais un processus
  d'analyse en raison de son âge, et `--analysis-memory` borne l'espace d'adressage à partir de
  1,024 MiB, donc elle n'arrête pas cela.
- **Pour un exploitant :** sans l'interface pour les programmes, le serveur transmet son
  environnement, et `MALLOC_ARENA_MAX` fixée pour le serveur borne les arènes des processus
  d'analyse. Ce que cela coûte en temps n'a pas été mesuré : les exécutions avec une arène ont pris
  environ 10 pour cent de plus que les autres et l'exécution avec deux non, sur une machine qui
  n'était pas calme. Derrière l'interface, la variable n'atteint pas le processus d'analyse.
- **Mesuré sous Linux avec glibc.** Non mesuré sur macOS, où cette variable n'a pas de sens.

### La 0.1.44 sur un Mac, ajoutée le 2026-12-27

Des exécutions isolées de la 0.1.44 publiée sur un Mac avec Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), faites par l'agent « Rusterpret Debugger » lors de la réception du tag, non
par `measure.py` et non sur une machine connue pour être calme
(`research/2026-12-27-0.1.44/mac/v0.1.44/`).

| Quoi | Secondes |
| --- | ---: |
| installateur du tag, dans un emplacement vide | 25.90 |
| `cargo install rusterpret@0.1.44 --locked` | 18.87 |
| l'installeur en une ligne du README | 19.10 |
| premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 7.872 |
| le même démarrage, jusqu'à ce que la première réponse soit complète | 8.015 |

### L'alignement des boucles (M16) : trouvé sous Linux, non retenu

Pas la mesure d'une release : une recherche de la cause de l'écart que la 0.1.43 a trouvé, avec des
programmes compilés à partir de la source de la 0.1.42. Matériel et méthode comme dans « Une
fonction sans signification » de la 0.1.43 : la machine de test Linux, `fib(27)`, les programmes
interrogés à tour de rôle avec `ab.py`, 15 tours, chaque exécution répétée une fois dans l'ordre
inverse ; la sortie brute dans `research/2026-12-27-0.1.44/alignment/`.

| Compilation des onze sources (une inchangée, dix avec une fonction sans signification) | Écart des médianes | Taille du programme |
| --- | ---: | ---: |
| telle que publiée | 3.7 pour cent (0.1.43) | telle que publiée |
| boucles alignées sur 64 octets (`-C llvm-args=-align-loops=64`) | 0.5 à 0.8 pour cent | 119 KB de plus |
| boucles alignées sur 32 octets, trois des sources | 0.4 à 0.6 pour cent | 39 KB de plus |
| fonctions seules alignées sur 64 octets, cinq des sources | 0.8 à 1.0 pour cent | non notée ici, voir les fichiers |
| la fonction chaude seule alignée par un attribut, cinq des sources | comme sans lui | telle que publiée |

- **Ce que cela dit :** sur cette machine, le temps de l'interpréteur bouge avec l'endroit où se
  trouve le code machine de ses boucles, et une fonction ajoutée n'importe où déplace cet endroit.
  Avec 16 octets, les compilations sont octet pour octet les compilations habituelles.
- **Dans quelles conditions :** les exécutions des onze sources avec les deux options, des fonctions
  et des boucles séparément et de l'attribut ont tourné sur une machine calme entre 02:48 et 04:19
  le 2026-12-27. L'exécution des onze sources avec les boucles seules et l'exécution des pas 32 et
  64 ont tourné de 04:27 à 05:24 pendant que la vérification quotidienne du système chargeait le
  disque ; ce sont des recherches, et les nombres de 32 octets plus haut viennent d'une telle
  exécution.
- **Sur un Mac, la même option aggrave les choses.** Cinq des sources, compilées sur un Mac avec
  Apple Silicon (`aarch64-apple-darwin`) par l'agent « Rusterpret Debugger », 15 tours, dans l'ordre
  et dans l'ordre inverse, sur une machine qui n'était pas calme (charge médiane 3.5 et 2.1) :

| Boucles alignées sur | Écart des cinq médianes, dans l'ordre et dans l'ordre inverse | Médiane, dans l'ordre et dans l'ordre inverse |
| --- | ---: | ---: |
| pas du tout | 0.983 et 1.108 ms (5.5 et 6.4 pour cent) | 18.240 et 17.471 ms |
| 32 octets | 3.250 et 3.083 ms | 20.923 et 20.489 ms |
| 64 octets | 3.030 et 2.697 ms | 18.719 et 18.125 ms |

- **Aucune compilation n'a donc été changée.** Une option dans un profil vaut pour chaque cible, et
  un manifeste qui la porte arrête chaque projet situé sous un checkout de Rusterpret (voir le
  journal des modifications). Une compilation de release de la 0.1.44 est faite comme celle de la
  0.1.43.

### Le seuil ne vaut que pour Linux sur x86_64

Le seuil de 4 pour cent repose sur onze compilations sur la machine de test Linux. Sur le Mac, les
cinq compilations sans option étaient à 5.5 et 6.4 pour cent les unes des autres, sur une machine
qui n'était pas calme. Tant qu'un essai sur un Mac calme ne donne pas son propre nombre, ce fichier
ne compare la vitesse de l'interpréteur entre deux versions sur macOS dans aucune affirmation en
dessous de cet écart (M17 de l'inventaire).

## 0.1.43

Mesuré le 2026-12-26 sur la machine Linux décrite sous 0.0.3, avec la même toolchain. **Pas la
mesure complète d'une release :** la 0.1.43 corrige deux réponses fausses, et le coordinateur a
décidé qu'elle n'attend pas `measure.py`, dont les phases suivent et seront ajoutées plus bas. Ce
qui figure ici, ce sont des tours à tour de rôle de programmes installés, et l'essai qui se trouve
derrière le seuil que la procédure de release a à partir de cette version.

### Les programmes installés à tour de rôle dans la 0.1.43

15 tours, chaque programme démarré à tour de rôle, par tour la médiane de 30 requêtes fib(27) et de
5 requêtes terminées par la limite de pas ; la médiane des tours, en millisecondes. Deux fois, la
deuxième fois dans l'ordre inverse, de 21:18 à 21:27, à une charge de 1.1 à 1.2. La 0.1.40 à la
0.1.42 telles qu'installées depuis crates.io, la 0.1.43 depuis sa crate empaquetée de `084df2e4`,
installée hors du checkout (2,732,376 octets) (`research/2026-12-26-0.1.43/rounds/`).

| Programme | fib(27), premier passage | fib(27), ordre inverse | limite de pas, premier passage | limite de pas, ordre inverse |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.619 | 31.647 | 477.877 | 480.983 |
| 0.1.41 | 31.908 | 31.997 | 485.836 | 484.701 |
| 0.1.42 | 31.919 | 31.936 | 483.655 | 482.837 |
| 0.1.43 | 31.737 | 32.028 | 483.645 | 485.103 |

- **La 0.1.43 à côté de la 0.1.42 :** fib(27) 0.6 pour cent plus bas et 0.3 pour cent plus haut, la
  limite de pas identique et 0.5 pour cent plus haut. À côté de la version fixe 0.1.40 : fib(27) 0.4
  et 1.2 pour cent plus haut, la limite de pas 1.2 et 0.9 pour cent plus haut. Tout se trouve sous
  le seuil de 4 pour cent : aucune différence que cette mesure puisse distinguer.
- **Les 3 pour cent de la 0.1.42 ne sont pas là.** La mesure complète de la 0.1.42 montrait fib(27)
  environ 3 pour cent au-dessus de la 0.1.41, et les tours de cet après-midi-là 1 à 2.5 pour cent.
  Dans ces tours-ci, les deux prennent 31.908 et 31.919 ms, puis 31.997 et 31.936 ms. Les programmes
  sont les mêmes fichiers qu'alors.
- **Un état du programme plus tôt,** avant la dernière correction de la revue, de 20:58 à 21:07 :
  31.931, 31.986, 32.033 et 31.858 ms pour les quatre versions, puis 31.625, 31.977, 31.991 et
  31.937 ms (`research/2026-12-26-0.1.43/rounds/before-f25/`).

### Une fonction sans signification (M16)

La question était de savoir de combien la vitesse d'un même interpréteur bouge quand du code est
ajouté à côté de lui. Onze programmes ont été compilés à partir de la source de la 0.1.42 avec
`cargo install --locked --path`, l'un après l'autre depuis le même dossier : la source inchangée, et
dix fois la source avec une fonction ajoutée dont rien n'a besoin, une petite (une expression) ou
une grande (une boucle à cinq bras qui formatent du texte), à l'un de cinq endroits du fichier
(devant l'interpréteur, devant les processus de l'analyse, devant la préparation des crates, devant
la ligne de commande, à la fin), appelée une fois au démarrage du programme. Le programme inchangé a
les octets de la 0.1.42 installée depuis sa crate empaquetée, et compilé deux fois, il a eu les
mêmes octets. Il a tourné comme deux des douze programmes d'un tour. 15 tours à tour de rôle, deux
fois, la deuxième fois dans l'ordre inverse, de 19:52 à 20:21, à une charge de 1.1 ; fib(27), la
médiane des tours, en millisecondes (`research/2026-12-26-0.1.43/one-function/`).

| Programme | premier passage | ordre inverse |
| --- | ---: | ---: |
| inchangé | 32.126 | 32.376 |
| inchangé, le même fichier une seconde fois | 32.589 | 32.071 |
| petite, devant l'interpréteur | 31.426 | 31.464 |
| grande, devant l'interpréteur | 31.497 | 31.558 |
| petite, devant les processus de l'analyse | 31.835 | 31.757 |
| grande, devant les processus de l'analyse | 32.033 | 31.959 |
| petite, devant la préparation des crates | 31.785 | 31.810 |
| grande, devant la préparation des crates | 32.094 | 32.065 |
| petite, devant la ligne de commande | 31.865 | 31.897 |
| grande, devant la ligne de commande | 32.032 | 32.027 |
| petite, à la fin | 31.804 | 31.814 |
| grande, à la fin | 32.060 | 31.939 |

- **Un programme à côté de lui-même :** les deux démarrages du même fichier sont à 1.4 pour cent
  l'un de l'autre dans le premier passage et à 1.0 pour cent dans le deuxième, et l'un d'eux bouge
  de 1.6 pour cent entre les passages.
- **Une fonction fait bouger l'interpréteur d'environ 2 pour cent :** avec la fonction devant
  l'interpréteur, petite ou grande, fib(27) prend 31.4 à 31.6 ms dans les deux passages, à côté de
  32.1 à 32.6 ms pour le programme inchangé. L'ordre des programmes dans un tour n'en est pas la
  cause : le passage dans l'ordre inverse montre la même chose.
- **L'écart total** des onze programmes va de 31.426 à 32.589 ms, 3.7 pour cent du plus bas.
- **Le seuil.** À partir de la 0.1.43, pour une ligne dont le temps est le temps de l'interpréteur,
  une différence entre deux versions ne compte comme une perte ou un gain qu'au-dessus de 4 pour
  cent, en tours à tour de rôle de programmes installés, répétés une fois dans l'ordre inverse. Les
  tours sont aussi exécutés face à une version fixe, la 0.1.40 telle qu'installée, avec le même
  seuil pour l'écart avec elle. La règle dit ce que cette mesure ne peut pas distinguer ; elle ne
  dit pas qu'il n'y a rien en dessous.
- **Non recherché :** quelle propriété du code machine fait bouger le temps. Les pistes pour cela,
  l'alignement de la boucle et des fonctions et l'ordre des fonctions, sont ouvertes (M16).
  **Recherché dans la 0.1.44 :** sous Linux, c'est l'endroit où se trouvent les boucles, voir
  « L'alignement des boucles » dans la 0.1.44, et le seuil n'est montré que pour Linux sur x86_64.

### La mesure complète de la 0.1.43, ajoutée le 2026-12-27

Mesuré de 23:04 le 2026-12-26 à 00:39 sur une machine calme, après la publication. Chaque phase de
`measure.py` a tourné avec les deux programmes tels qu'installés depuis crates.io, la 0.1.42 avec
2,713,472 octets et la 0.1.43 avec 2,732,456 octets ; le journal dit « built alike »
(`research/2026-12-26-0.1.43/measurement-full/`). Les 37 attentes d'une charge inférieure à 0.9
l'ont toutes atteinte, la plus longue après 125 s, et d'autres processus ont utilisé 0.02 à 0.06
processeur pendant une exécution. La pression d'entrée et de sortie que signale le noyau, lue
toutes les 30 s pendant toute l'exécution, était de 0.1 pour cent des 10 dernières s en médiane, de
32.5 pour cent au p95 et de 67.6 pour cent au plus. La médiane et le p95 les plus bas et les plus
hauts de trois exécutions à tour de rôle, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.42 | 0.1.42 p95 | Médiane 0.1.43 | 0.1.43 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.440 à 7.734 | 7.844 à 9.228 | 7.261 à 7.405 | 8.131 à 10.013 |
| première requête d'un processus neuf | 20 | 36.762 à 43.773 | 55.036 à 59.571 | 36.113 à 38.825 | 45.850 à 53.892 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.182 à 0.190 | 0.240 à 0.254 | 0.161 à 0.199 | 0.202 à 0.239 |
| requête après une modification, 7 lignes | 300 | 6.239 à 6.281 | 8.779 à 9.139 | 6.167 à 6.279 | 7.710 à 9.616 |
| requête après une modification, 59 lignes | 300 | 7.925 à 8.017 | 10.648 à 11.719 | 7.951 à 8.020 | 9.214 à 11.012 |
| requête après une modification, erreur de type | 300 | 10.395 à 10.568 | 11.598 à 14.906 | 10.399 à 10.516 | 12.537 à 15.151 |
| requête après une modification, 196 lignes | 300 | 35.620 à 36.155 | 45.862 à 48.930 | 35.727 à 36.115 | 45.803 à 50.111 |
| requête après une modification d'un module, 101 lignes | 300 | 24.802 à 24.908 | 33.791 à 34.264 | 24.771 à 24.868 | 32.709 à 33.838 |
| requête fib(27) interprétée | 30 | 31.549 à 32.250 | 33.128 à 34.580 | 31.696 à 31.764 | 32.655 à 33.166 |
| requête arrêtée par la limite de pas | 10 | 484.081 à 491.646 | 496.290 à 505.831 | 477.198 à 486.877 | 486.261 à 507.262 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 66.984 à 67.043 | 78.158 à 78.186 | 66.993 à 67.096 | 78.152 à 100.675 |
| formulaire pour une affaire déjà stockée | 300 | 0.424 à 0.460 | 0.528 à 0.769 | 0.414 à 0.422 | 0.705 à 0.735 |

- **Les médianes de dix lignes chevauchent celles de la 0.1.42, deux sont plus basses et aucune plus
  haute :** le démarrage du processus, 7.261 à 7.405 ms à côté de 7.440 à 7.734 ms, et le formulaire
  pour une affaire déjà stockée, 0.414 à 0.422 ms à côté de 0.424 à 0.460 ms. Rien n'a été changé
  pour l'un ou l'autre dans la 0.1.43, et aucun des deux n'est pris pour un gain.
- **Les lignes de l'interpréteur se chevauchent :** fib(27) prend 31.696 à 31.764 ms à côté de
  31.549 à 32.250 ms, la requête arrêtée par la limite de pas 477.198 à 486.877 ms à côté de 484.081
  à 491.646 ms. Cela concorde avec les tours à tour de rôle plus haut.
- **Des onze programmes d'exemple, un se trouve hors des plages,** `math.rs` avec 3.267 à 3.315 ms
  à côté de 3.215 à 3.252 ms, 1.6 pour cent plus haut avec les mêmes pas : sous le seuil de 4 pour
  cent, nommé et non lu comme une perte.
- **Le premier démarrage avec un dossier de cache vide** prend 14.29 à 14.96 s avec la 0.1.43 et
  14.61 à 14.74 s avec la 0.1.42, trois démarrages chacun à tour de rôle.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.4 à 35.6 ms en médiane
  avec un client et 35.5 à 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et
  100.9 à 101.6 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client, le
  processus d'analyse tient 62.2 à 62.7 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 132.2 MiB
  avec la 0.1.43 et 135.1 MiB avec la 0.1.42.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.43 et 20,000 avec la 0.1.42 : après 20,000 les processus d'analyse tiennent 338.9 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.42 tient 319.7 MiB, et 353.3 MiB après 100,000. L'un des quatre
  de la 0.1.43 se trouvait au palier supérieur d'environ 93 MiB à partir de 20,000, les autres près
  de 73 MiB, comme les quatre de la 0.1.42 (M1 de l'inventaire). **Corrigé le 2026-12-27 :** ce
  sont des exécutions isolées tirées d'une dispersion, qui ne montrent aucune différence entre les
  versions ; voir « La mémoire des processus d'analyse, mesurée à nouveau » dans la 0.1.44.
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 20.9 à 21.1 ms en médiane ; les deux processus d'une session tiennent 147.3 à 147.9
  MiB après 200 enregistrements.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  392 à 412 ms, les démarrages suivants prennent 125 à 129 ms ; la requête après une modification de
  la page prend 6.82 à 6.92 ms en médiane, après une modification de `Cargo.toml` 131.7 à 133.4 ms.
  Avec un paquet qui a d'autres vérifications des dépassements, les démarrages suivants prennent
  248.48 à 248.94 ms et la requête après une modification de `Cargo.toml` 246.29 à 248.21 ms.

### La 0.1.43 sur un Mac, ajoutée le 2026-12-26

Des exécutions isolées de la 0.1.43 publiée sur un Mac avec Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), faites par l'agent « Rusterpret Debugger » lors de la réception du tag, non
par `measure.py` et non sur une machine connue pour être calme : les deux premières installations
ont tourné côte à côte pendant un moment (`research/2026-12-26-0.1.43/mac-v0.1.43/`).

| Quoi | Secondes |
| --- | ---: |
| installateur du tag, dans un emplacement vide | 18.62 |
| `cargo install rusterpret@0.1.43 --locked` | 18.62 |
| l'installeur en une ligne du README | 18.14 |
| mise à jour depuis la 0.1.42 avec `cargo install --locked` | 17.63 |
| premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 8.702 |
| le même démarrage, jusqu'à ce que la première réponse soit complète | 8.864 |

## 0.1.42

Mesuré le 2026-12-26 sur la machine Linux décrite sous 0.0.3, avec la même toolchain, de 15:39 à
17:18, sur une machine calme : la vérification quotidienne du système s'était terminée une heure
plus tôt, les 37 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après
120 s, et d'autres processus ont utilisé 0.01 à 0.05 processeur pendant une exécution. La pression
d'entrée et de sortie que signale le noyau, lue toutes les 30 s, était de 0.1 pour cent des 10
dernières secondes en médiane, de 43.4 pour cent au p95 et de 76.0 pour cent au plus. C'est la
première mesure complète avec les deux programmes tels qu'un utilisateur les installe : chaque
phase de `measure.py` a tourné avec la 0.1.41 depuis crates.io (2,712,784 octets) et la 0.1.42
depuis sa crate empaquetée, installée hors du checkout (2,713,392 octets). Ce qui a changé sur le
chemin d'une requête : rien ; le programme diffère de la 0.1.41 par un champ de `about` et par ce
qu'il fait sur macOS (`research/2026-12-26-0.1.42/measurement/`).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-25 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec `codegen-units = 1`, installé depuis la crate empaquetée de `55c3be90`, 2,713,392 octets |
| Comparé avec | `rusterpret` 0.1.41 tel qu'installé depuis crates.io, 2,712,784 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 37 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte ; d'autres processus ont utilisé 0.01 à 0.05 processeur pendant une exécution ; aucune exécution n'a été répétée |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

### Requêtes dans la 0.1.42

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.41 | 0.1.41 p95 | Médiane 0.1.42 | 0.1.42 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.063 à 7.211 | 8.012 à 11.171 | 7.008 à 7.579 | 10.160 à 10.706 |
| première requête d'un processus neuf | 20 | 36.958 à 43.299 | 58.220 à 61.837 | 34.421 à 36.118 | 46.112 à 49.371 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.147 à 0.197 | 0.177 à 0.257 | 0.147 à 0.211 | 0.180 à 0.277 |
| requête après une modification, 7 lignes | 300 | 6.119 à 6.278 | 7.072 à 9.016 | 6.165 à 6.304 | 8.214 à 8.867 |
| requête après une modification, 59 lignes | 300 | 7.862 à 7.965 | 10.226 à 11.810 | 7.748 à 7.936 | 8.565 à 10.705 |
| requête après une modification, erreur de type | 300 | 10.369 à 10.468 | 12.930 à 14.543 | 10.408 à 10.444 | 11.381 à 14.196 |
| requête après une modification, 196 lignes | 300 | 35.498 à 35.687 | 45.312 à 47.789 | 35.496 à 35.578 | 44.973 à 47.931 |
| requête après une modification d'un module, 101 lignes | 300 | 24.590 à 24.927 | 32.646 à 34.094 | 24.713 à 24.769 | 33.436 à 34.465 |
| requête fib(27) interprétée | 30 | 31.123 à 31.776 | 32.700 à 32.940 | 32.400 à 32.751 | 33.493 à 34.334 |
| requête arrêtée par la limite de pas | 10 | 477.383 à 493.654 | 493.527 à 506.611 | 485.802 à 496.059 | 504.489 à 508.129 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 77.609 à 89.265 | 79.053 à 101.091 | 77.990 à 144.610 | 79.044 à 223.396 |
| formulaire pour une affaire déjà stockée | 300 | 0.427 à 0.447 | 0.541 à 0.766 | 0.410 à 0.440 | 0.729 à 0.786 |

- **fib(27) se trouve plus haut avec la 0.1.42, et aucune ligne de l'interpréteur n'a changé :**
  32.400 à 32.751 ms à côté de 31.123 à 31.776 ms, environ 3 pour cent. Examiné une fois de plus
  avec les programmes installés à tour de rôle, 15 tours, la médiane des tours, deux fois : 31.563
  ms avec la 0.1.40, 31.887 ms avec la 0.1.41 et 32.679 ms avec la 0.1.42, et dans le deuxième
  passage 31.451, 31.773 et 32.122 ms ; la compilation du checkout de la 0.1.42 a pris 32.120 ms
  dans ce passage, la même chose que le programme installé. L'interpréteur est donc devenu 1 à 2.5
  pour cent plus lent avec chacune des deux versions dont les changements se trouvent ailleurs. Une
  seule unité a rendu la compilation la même dans chaque dossier, comme le montrent les deux
  compilations de la 0.1.42 ; elle n'a pas tenu la vitesse de l'interpréteur à l'écart du code
  ajouté ailleurs, ce que la 0.1.40 disait qu'elle ferait. La cause n'a pas été recherchée (M16 de
  l'inventaire).
- **La requête arrêtée par la limite de pas chevauche,** 485.802 à 496.059 ms à côté de 477.383 à
  493.654 ms, et dans les tours à tour de rôle elle a pris 478.736, 476.336 et 481.956 ms, puis
  474.455, 477.209 et 485.617 ms : elle penche dans le même sens, de moins.
- **La première requête d'un processus neuf se trouve plus bas,** 34.421 à 36.118 ms à côté de
  36.958 à 43.299 ms ; pas prise pour un gain. Les dix autres lignes chevauchent.
- **Des onze programmes d'exemple, deux sont plus bas et un plus haut :** `doubled.rs` avec 0.148 à
  0.162 ms à côté de 0.167 à 0.199 ms, `abstractions.rs` avec 0.375 à 0.386 ms à côté de 0.414 à
  0.433 ms, et `details.rs` avec 0.836 à 0.857 ms à côté de 0.805 à 0.813 ms.
- **Le premier démarrage avec un dossier de cache vide** prend 14.57 à 14.86 s avec la 0.1.42 et
  14.73 à 14.83 s avec la 0.1.41, trois démarrages chacun à tour de rôle.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.3 à 35.7 ms en médiane
  avec un client et 35.4 à 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et
  98.6 à 100.9 ms pendant que chaque processeur est occupé.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 133.2 MiB
  avec la 0.1.42 et 133.1 MiB avec la 0.1.41.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.42 et 20,000 avec la 0.1.41 : après 100,000 les quatre processus d'analyse de la
  0.1.42 tiennent 94.0, 75.4, 68.0 et 93.5 MiB de mémoire anonyme, 358.6 MiB avec le serveur ;
  après 20,000 ceux de la 0.1.41 tiennent 72.3, 73.8, 73.4 et 72.4 MiB, 317.5 MiB avec le serveur
  (M1 de l'inventaire).
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 20.7 à 21.0 ms en médiane ; les deux processus d'une session tiennent 148.3 à 148.4
  MiB après 200 enregistrements.

### Une page d'un projet dans la 0.1.42

- **Un projet dont les paquets partagent les vérifications de la page, trois exécutions :** le
  premier démarrage prépare les dépendances en 436 à 458 ms, les démarrages suivants en 126 à 127
  ms ; la requête après une modification de la page prend 6.78 à 6.93 ms en médiane, après une
  modification de `Cargo.toml` 132.0 à 133.3 ms.
- **Un projet dans lequel un paquet a d'autres vérifications des dépassements, trois exécutions :**
  le premier démarrage prend 703.50 à 735.94 ms jusqu'à l'affichage de l'adresse, les démarrages
  suivants 245.98 à 249.25 ms en médiane, la requête après une modification de `Cargo.toml` 245.05
  à 247.57 ms.

### La 0.1.42 sur un Mac, ajoutée le 2026-12-26

Des exécutions isolées de la 0.1.42 publiée sur un Mac avec Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), faites par l'agent « Rusterpret Debugger » lors de la réception du tag, non
par `measure.py` et non sur une machine connue pour être calme : certaines des installations ont
chevauché la compilation d'un test (`research/2026-12-26-0.1.42/mac-v0.1.42/`).

| Quoi | Secondes |
| --- | ---: |
| installateur du tag, dans un emplacement vide | 17.080 |
| `cargo install rusterpret@0.1.42 --locked` | 17.056 |
| l'installeur en une ligne du README | 18.650 |
| mise à jour depuis la 0.1.41 avec `cargo install --locked` | 15.540 |
| premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 7.455 |
| le même démarrage, jusqu'à ce que la première réponse soit complète | 7.594 |

Le premier démarrage de la 0.1.41 avec un dossier de cache vide y a pris 7.484 s jusqu'à l'affichage
de l'adresse, un seul démarrage lui aussi.

## 0.1.41

**Pas sur une machine calme, et pas la mesure complète de la release.** La vérification quotidienne
du système (`aide`) a chargé le disque de 04:24 le 2026-12-26 jusque dans l'après-midi : aucune des
12 attentes d'une charge inférieure à 0.9 ne l'a atteinte, et la pression d'entrée et de sortie que
signale le noyau, lue toutes les 30 s, était de 67.6 pour cent des 10 dernières secondes en
médiane, de 91.5 pour cent au p95 et de 94.5 pour cent au plus. La 0.1.41 corrige une faute de
sécurité, et le coordinateur a décidé qu'elle n'attend pas un disque calme. Ce qui figure ici, ce
sont les phases `benchmarks`, `crates` et `instances` de `measure.py`, de 12:07 à 12:40 ; d'autres
processus ont utilisé 0.02 à 0.08 processeur pendant une exécution. La mesure complète suit sur un
disque calme et sera ajoutée ci-dessous.

C'est la première mesure avec les deux programmes tels qu'un utilisateur les installe : la 0.1.40
depuis crates.io (2,705,784 octets) et la 0.1.41 depuis sa crate empaquetée, installée hors du
checkout (2,712,704 octets) ; le journal nomme les deux avec les premiers chiffres de leurs hashs et
dit « built alike » (`research/2026-12-26-0.1.41/measurement-under-pressure/`). Ce qui a changé sur
le chemin d'une requête : la fermeture de la bibliothèque standard s'exécute après qu'une page a été
arrêtée à une limite ; le reste, ce sont des refus avant une préparation et une option désactivée.

### Requêtes dans la 0.1.41

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes, sous la pression nommée ci-dessus.

| Mesure | Échantillons | Médiane 0.1.40 | 0.1.40 p95 | Médiane 0.1.41 | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.917 à 6.997 | 7.660 à 11.367 | 6.957 à 7.094 | 7.827 à 10.442 |
| première requête d'un processus neuf | 20 | 36.049 à 37.556 | 48.926 à 50.612 | 35.254 à 35.891 | 37.749 à 59.295 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.147 à 0.198 | 0.181 à 0.223 | 0.169 à 0.182 | 0.221 à 0.246 |
| requête après une modification, 7 lignes | 300 | 6.229 à 6.305 | 8.925 à 9.374 | 6.146 à 6.223 | 7.192 à 9.218 |
| requête après une modification, 59 lignes | 300 | 7.851 à 8.020 | 8.775 à 10.376 | 7.905 à 8.104 | 8.935 à 11.254 |
| requête après une modification, erreur de type | 300 | 10.390 à 10.648 | 13.710 à 14.866 | 10.472 à 10.543 | 12.977 à 15.384 |
| requête après une modification, 196 lignes | 300 | 35.588 à 35.919 | 46.752 à 48.629 | 35.513 à 35.815 | 47.568 à 49.943 |
| requête après une modification d'un module, 101 lignes | 300 | 24.710 à 25.016 | 32.897 à 81.562 | 24.758 à 24.919 | 34.300 à 34.659 |
| requête fib(27) interprétée | 30 | 31.258 à 31.627 | 32.412 à 33.679 | 31.302 à 31.817 | 33.108 à 34.488 |
| requête arrêtée par la limite de pas | 10 | 482.519 à 491.702 | 494.629 à 534.813 | 472.963 à 491.730 | 492.743 à 500.573 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 167.165 à 211.928 | 199.733 à 268.426 | 133.283 à 233.704 | 156.012 à 437.192 |
| formulaire pour une affaire déjà stockée | 300 | 0.402 à 0.441 | 0.762 à 0.806 | 0.413 à 0.446 | 0.545 à 0.771 |

- **Les médianes de dix lignes chevauchent celles de la 0.1.40, deux sont plus basses et aucune
  plus haute :** la première requête d'un processus neuf, 35.254 à 35.891 ms à côté de 36.049 à
  37.556 ms, et la requête après une modification de 7 lignes, 6.146 à 6.223 ms à côté de 6.229 à
  6.305 ms. Sous cette pression, aucune des deux n'est prise pour un gain.
- **Le formulaire qui stocke une affaire montre le disque :** 133 à 234 ms avec la 0.1.41 et 167 à
  212 ms avec la 0.1.40, là où les deux prennent 78 ms sur un disque calme. Il attend `sync_all`.
- **Des onze programmes d'exemple, un est plus haut,** `collections.rs` avec 1.036 à 1.080 ms à
  côté de 1.021 à 1.028 ms, avec les mêmes pas ; non examiné.

### Une page d'un projet dans la 0.1.41

- **Un projet dont les paquets partagent les vérifications de la page, trois exécutions :** les
  démarrages suivants prennent 132.70 à 133.91 ms en médiane, la requête après une modification de
  la page 6.76 à 6.94 ms, après une modification de `Cargo.toml` 132.18 à 137.93 ms ; le premier
  démarrage a pris 673 à 1,485 ms jusqu'à l'affichage de l'adresse, sur le disque chargé.
- **Un projet dans lequel un paquet a d'autres vérifications des dépassements, trois exécutions :**
  les démarrages suivants prennent 246.08 à 250.55 ms en médiane, la requête après une modification
  de `Cargo.toml` 244.83 à 246.76 ms : comme avec la 0.1.39 et la 0.1.40.
- **La limite de mémoire d'une analyse** (`--analysis-memory 4096`) : le démarrage du serveur
  jusqu'à la première réponse d'une page a pris 41.47 ms en médiane avec elle et 40.23 ms sans, 20
  démarrages à tour de rôle sur la compilation du checkout, pendant que la revue exécutait sa suite
  sur la machine (une charge de 5 à 6). Répété sur une machine calme dans la mesure complète
  ci-dessous (`research/2026-12-26-0.1.41/analysis-memory/`).

### La mesure complète de la 0.1.41, ajoutée le 2026-12-26

Mesuré de 17:32 à 19:15 sur la machine calme, après la mesure de la 0.1.42. Chaque phase de
`measure.py` a tourné avec les deux programmes tels qu'installés depuis crates.io, la 0.1.40 avec
2,705,784 octets et la 0.1.41 avec 2,712,784 octets ; le journal dit « built alike »
(`research/2026-12-26-0.1.41/measurement-full/`). 34 des 37 attentes d'une charge inférieure à 0.9
l'ont atteinte. Les trois qui ne l'ont pas atteinte suivaient chacune une phase de la mesure
elle-même qui avait occupé chaque processeur : la deuxième et la troisième exécution de `endurance`
ont commencé à une charge de 1.16 et 1.81, la première exécution de `interface` à 2.02 après la
longue exécution. D'autres processus ont utilisé 0.02 à 0.13 processeur pendant une exécution. La
pression d'entrée et de sortie que signale le noyau, lue toutes les 30 s pendant toute l'exécution,
était de 0.2 pour cent des 10 dernières s en médiane, de 53.6 pour cent au p95 et de 70.2 pour cent
au plus. La médiane et le p95 les plus bas et les plus hauts de trois exécutions à tour de rôle, en
millisecondes ; ces chiffres remplacent ceux plus haut pour une comparaison, qui ont été pris sous
pression.

| Mesure | Échantillons | Médiane 0.1.40 | 0.1.40 p95 | Médiane 0.1.41 | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.969 à 7.285 | 7.711 à 11.144 | 6.867 à 7.103 | 7.636 à 9.402 |
| première requête d'un processus neuf | 20 | 36.399 à 38.035 | 53.353 à 61.046 | 35.968 à 37.815 | 52.196 à 53.458 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.148 à 0.159 | 0.183 à 0.224 | 0.171 à 0.209 | 0.225 à 0.250 |
| requête après une modification, 7 lignes | 300 | 6.208 à 6.281 | 7.045 à 9.018 | 6.250 à 6.358 | 8.758 à 9.268 |
| requête après une modification, 59 lignes | 300 | 7.816 à 8.042 | 8.941 à 11.622 | 7.932 à 8.034 | 8.963 à 11.137 |
| requête après une modification, erreur de type | 300 | 10.401 à 10.522 | 14.464 à 16.102 | 10.415 à 10.555 | 11.620 à 15.281 |
| requête après une modification, 196 lignes | 300 | 35.716 à 36.236 | 45.387 à 49.581 | 35.406 à 36.746 | 44.068 à 50.033 |
| requête après une modification d'un module, 101 lignes | 300 | 24.640 à 24.861 | 33.356 à 33.851 | 24.686 à 24.908 | 33.240 à 33.709 |
| requête fib(27) interprétée | 30 | 31.234 à 31.744 | 32.498 à 33.248 | 31.099 à 31.846 | 32.641 à 34.058 |
| requête arrêtée par la limite de pas | 10 | 471.059 à 482.168 | 487.590 à 499.204 | 483.371 à 489.046 | 491.090 à 502.126 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 78.121 à 89.461 | 78.983 à 101.140 | 78.106 à 211.394 | 79.029 à 245.138 |
| formulaire pour une affaire déjà stockée | 300 | 0.415 à 0.440 | 0.681 à 0.772 | 0.425 à 0.448 | 0.700 à 0.766 |

- **Les médianes de dix lignes chevauchent celles de la 0.1.40, deux sont plus hautes.** La requête
  arrêtée par la limite de pas prend 483.371 à 489.046 ms à côté de 471.059 à 482.168 ms, environ
  1.5 pour cent de plus ; fib(27) se chevauche. Les tours à tour de rôle de la 0.1.42 montrent
  l'interpréteur de la 0.1.41 plus lent d'environ 1 pour cent que celui de la 0.1.40 (M16 de
  l'inventaire), et cette ligne penche dans le même sens.
- **La requête sur une version réutilisée ne montre aucune différence entre les programmes :** elle
  est ici plus haute avec la 0.1.41, 0.171 à 0.209 ms à côté de 0.148 à 0.159 ms, et le même
  programme de 7 lignes, demandé dans le tableau des exemples des mêmes exécutions, se trouve dans
  l'autre sens, 0.148 à 0.172 ms avec la 0.1.41 à côté de 0.172 à 0.198 ms. Dans la mesure de la
  0.1.42, la même 0.1.41 installée a pris 0.147 à 0.197 ms. La ligne passe d'un niveau à l'autre
  d'une exécution à l'autre (M5 de l'inventaire).
- **Le formulaire qui stocke une affaire montre le disque dans une exécution de chaque programme :**
  une médiane de 211.394 ms dans la deuxième exécution de la 0.1.41 et de 89.461 ms dans la
  troisième de la 0.1.40, là où les autres exécutions prennent 78.1 ms. Il attend `sync_all`.
- **Des onze programmes d'exemple, trois se trouvent hors des plages :** `collections.rs` et
  `math.rs` plus bas avec la 0.1.41, 1.030 à 1.037 ms à côté de 1.043 à 1.075 ms et 3.234 à 3.246 ms
  à côté de 3.279 à 3.300 ms, et `integers.rs` plus haut, 8.624 à 9.245 ms à côté de 8.499 à 8.542
  ms, chacun avec les mêmes pas (M5 de l'inventaire).
- **Le premier démarrage avec un dossier de cache vide** prend 14.70 à 14.81 s avec la 0.1.41 et
  14.30 à 14.92 s avec la 0.1.40, trois démarrages chacun à tour de rôle.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.3 à 35.7 ms en médiane
  avec un client et 35.6 à 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et
  99.1 à 101.7 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client, le
  processus d'analyse tient 61.9 à 63.9 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 134.9 MiB
  avec la 0.1.41 et 132.3 MiB avec la 0.1.40.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.41 et 20,000 avec la 0.1.40 : après 20,000 les processus d'analyse tiennent 321.1 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.40 tient 331.9 MiB, et 364.1 MiB après 100,000 (M1 de
  l'inventaire).
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 21.8 à 21.9 ms en médiane ; les deux processus d'une session tiennent 148.3 à 163.3
  MiB après 200 enregistrements.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  398 à 431 ms, les démarrages suivants prennent 123 à 125 ms ; la requête après une modification de
  la page prend 6.80 à 6.91 ms en médiane, après une modification de `Cargo.toml` 132.6 à 133.6 ms.
  Avec un paquet qui a d'autres vérifications des dépassements, les démarrages suivants prennent
  246.32 à 255.71 ms et la requête après une modification de `Cargo.toml` 244.51 à 246.90 ms.
- **La limite de mémoire d'une analyse sur une machine calme** (`--analysis-memory 4096`) : le
  démarrage du serveur jusqu'à la première réponse d'une page a pris 42.69 ms en médiane avec elle
  et 41.42 ms sans, 20 démarrages à tour de rôle avec la 0.1.42 installée, dont le chemin sous Linux
  est celui de la 0.1.41 (`research/2026-12-26-0.1.41/analysis-memory/price-quiet.txt`). Environ 1.3
  ms par démarrage d'un serveur, comme sous charge.

## 0.1.40

**Corrigé après la publication :** les chiffres de cette section comparent des compilations de
checkouts. Les programmes installés, interrogés ensuite en 15 tours à tour de rôle, ont pris
32.185 ms (0.1.38), 31.485 ms (0.1.39) et 31.758 ms (0.1.40) pour fib(27) : avec 16 unités, chaque
compilation tombe quelque part dans un intervalle d'environ 2.5 pour cent, et la perte nommée
ci-dessous était une perte de la compilation du checkout de la 0.1.39, non du programme que les
utilisateurs ont installé (changelog, « Publication de la 0.1.40 »).

Mesuré le 2026-12-25 et le 2026-12-26 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain que la 0.1.39, sur une machine calme. Ce qui a changé : aucune ligne du programme ; sa
compilation release est une seule unité (`codegen-units = 1`) là où elle était découpée en 16. Pour
la première fois, les deux programmes d'une mesure sont compilés de la même façon : chaque phase de
`measure.py` a tourné sur la compilation release de `c674ffa8`, dont le programme est celui du tag,
face à la compilation release du checkout de la 0.1.38 (`e5876431`), de 21:04 à 22:38 : les 37
attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 115 s, et
d'autres processus ont utilisé 0.01 à 0.04 processeur pendant une exécution, comptés désormais dans
chaque phase (voir le journal des modifications). La pression d'entrée et de sortie que signale le
noyau, lue toutes les 30 s, était de 0.1 pour cent des 10 dernières secondes en médiane, de 38.9
pour cent au p95 et de 71.9 pour cent au plus. La même chose face à la compilation release de la
0.1.39 (`4dfd9470`, 3,081,352 octets) a tourné de 00:25 à 02:05 : les 38 attentes ont toutes
atteint la charge, la plus longue après 185 s ; une exécution de la phase `reread` a été répétée,
car d'autres processus avaient utilisé 1.41 processeur pendant celle-ci, et d'autres processus ont
utilisé 0.02 à 0.04 processeur pendant les exécutions conservées ; la pression était de 0.1 pour
cent en médiane, de 40.7 pour cent au p95 et de 68.9 pour cent au plus
(`research/2026-12-25-0.1.40/`).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-25 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec `codegen-units = 1`, binaire de 2,705,688 octets, la compilation du commit `c674ffa8` |
| Comparé avec | les compilations release des checkouts de la 0.1.38 (`e5876431`, 3,036,104 octets) et de la 0.1.39 (`4dfd9470`, 3,081,352 octets), valeurs par défaut de cargo |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 37 et les 38 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte ; d'autres processus ont utilisé 0.01 à 0.04 processeur pendant les exécutions conservées ; dans la deuxième mesure, une exécution de `reread` a été répétée |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

### Requêtes dans la 0.1.40

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.38 | 0.1.38 p95 | Médiane 0.1.40 | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.955 à 7.089 | 7.686 à 11.188 | 7.049 à 7.577 | 8.001 à 9.904 |
| première requête d'un processus neuf | 20 | 36.181 à 43.890 | 51.057 à 61.108 | 35.597 à 44.195 | 50.947 à 55.521 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.160 à 0.184 | 0.209 à 0.239 | 0.190 à 0.197 | 0.227 à 0.234 |
| requête après une modification, 7 lignes | 300 | 6.171 à 6.234 | 6.761 à 9.340 | 6.080 à 6.322 | 7.052 à 9.504 |
| requête après une modification, 59 lignes | 300 | 7.810 à 8.056 | 9.233 à 10.997 | 7.909 à 7.914 | 8.829 à 19.594 |
| requête après une modification, erreur de type | 300 | 10.374 à 10.582 | 11.533 à 12.017 | 10.464 à 10.625 | 11.568 à 13.794 |
| requête après une modification, 196 lignes | 300 | 35.543 à 36.896 | 45.275 à 50.656 | 35.370 à 35.937 | 43.212 à 48.640 |
| requête après une modification d'un module, 101 lignes | 300 | 24.566 à 25.006 | 32.645 à 34.363 | 24.746 à 24.852 | 26.301 à 34.802 |
| requête fib(27) interprétée | 30 | 31.138 à 32.143 | 32.538 à 42.855 | 31.251 à 31.602 | 32.593 à 32.647 |
| requête arrêtée par la limite de pas | 10 | 476.649 à 487.668 | 489.447 à 519.144 | 476.515 à 482.145 | 484.635 à 494.499 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 78.093 à 78.177 | 78.975 à 89.184 | 78.085 à 78.101 | 79.206 à 89.947 |
| formulaire pour une affaire déjà stockée | 300 | 0.408 à 0.438 | 0.640 à 0.777 | 0.415 à 0.436 | 0.659 à 0.716 |

- **Les médianes de onze lignes chevauchent celles de la 0.1.38,** dont fib(27), 31.251 à 31.602
  ms à côté de 31.138 à 32.143 ms, et la requête arrêtée par la limite de pas, 476.515 à 482.145 ms
  à côté de 476.649 à 487.668 ms : les deux lignes dans lesquelles la 0.1.39 se trouvait 3.9 et 2.5
  pour cent plus haut, compilation contre compilation.
- **Une ligne est plus haute : la requête sur une version réutilisée de 7 lignes,** 0.190 à 0.197
  ms à côté de 0.160 à 0.184 ms. Des onze programmes d'exemple, deux sont plus hauts, `shapes.rs`
  avec 0.372 à 0.396 ms à côté de 0.346 à 0.369 ms et `integers.rs` avec 8.563 à 8.638 ms à côté de
  8.331 à 8.476 ms, ainsi que la liste lue depuis le stockage, 0.392 à 0.404 ms à côté de 0.373 à 0.390
  ms. Examiné avec 15 tours à tour de rôle par programme, les trois compilations l'une après l'autre
  dans chaque tour, la médiane des tours : la page de 7 lignes 0.345 ms avec la 0.1.38, 0.344 ms
  avec la 0.1.39 et 0.345 ms avec la 0.1.40 ; `shapes.rs` 0.538, 0.539 et 0.540 ms ; `math.rs`
  3.406, 3.372 et 3.400 ms ; `integers.rs` 8.723, 8.772 et 8.857 ms. Trois des quatre sont donc les
  mêmes, et `integers.rs` est, compilé comme une seule unité, 1.5 pour cent plus lent que la 0.1.38
  et 1.0 pour cent plus lent que la 0.1.39, dans la dispersion de ses tours (8.648 à 9.116, 8.678 à
  8.925 et 8.735 à 9.475 ms). Une seule unité rend à fib(27) et à la limite de pas la vitesse de la
  0.1.38 et ne rend pas chaque programme plus rapide (`interpreter-speed/rounds-7-pages.txt`).

Face à la compilation release de la 0.1.39 :

| Mesure | Échantillons | Médiane 0.1.39 | 0.1.39 p95 | Médiane 0.1.40 | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.019 à 7.049 | 7.827 à 7.840 | 7.042 à 7.219 | 7.967 à 8.006 |
| première requête d'un processus neuf | 20 | 37.140 à 39.416 | 47.076 à 59.883 | 36.040 à 46.635 | 49.816 à 59.186 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.163 à 0.183 | 0.215 à 0.227 | 0.159 à 0.207 | 0.209 à 0.262 |
| requête après une modification, 7 lignes | 300 | 6.153 à 6.313 | 7.138 à 8.637 | 6.229 à 6.333 | 6.976 à 8.897 |
| requête après une modification, 59 lignes | 300 | 7.936 à 8.083 | 9.190 à 11.022 | 7.912 à 8.060 | 9.032 à 11.495 |
| requête après une modification, erreur de type | 300 | 10.352 à 10.613 | 11.123 à 15.514 | 10.316 à 10.501 | 11.000 à 11.784 |
| requête après une modification, 196 lignes | 300 | 35.883 à 36.007 | 47.265 à 49.326 | 35.720 à 35.817 | 43.931 à 49.109 |
| requête après une modification d'un module, 101 lignes | 300 | 24.629 à 24.805 | 33.080 à 33.883 | 24.552 à 24.939 | 32.611 à 34.918 |
| requête fib(27) interprétée | 30 | 31.692 à 32.241 | 32.830 à 36.758 | 31.089 à 31.117 | 32.559 à 32.773 |
| requête arrêtée par la limite de pas | 10 | 486.391 à 491.181 | 493.962 à 506.474 | 472.841 à 477.433 | 484.453 à 490.227 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.156 à 78.110 | 78.979 à 79.062 | 77.784 à 78.124 | 78.990 à 79.306 |
| formulaire pour une affaire déjà stockée | 300 | 0.415 à 0.457 | 0.743 à 0.777 | 0.419 à 0.443 | 0.524 à 0.791 |

- **Trois lignes sont plus basses avec la 0.1.40 et aucune plus haute :** fib(27), 31.089 à 31.117
  ms à côté de 31.692 à 32.241 ms, la requête arrêtée par la limite de pas, 472.841 à 477.433 ms à
  côté de 486.391 à 491.181 ms, et la requête après une modification de 196 lignes, 35.720 à 35.817
  ms à côté de 35.883 à 36.007 ms. C'est la perte de la 0.1.39, rendue.
- **Des onze programmes d'exemple, deux sont plus hauts qu'avec la 0.1.39 :** `system.rs`, dont les
  pas diffèrent d'une exécution à l'autre, avec 0.495 à 0.519 ms à côté de 0.480 à 0.487 ms, et
  `math.rs` avec 3.232 à 3.250 ms à côté de 3.115 à 3.219 ms ; face à la 0.1.38, `math.rs` se
  chevauchait, et dans les 15 tours à tour de rôle il a pris 3.400 ms à côté de 3.372 ms pour la
  0.1.39, 0.8 pour cent de plus.
- **Le premier démarrage avec un dossier de cache vide** prend 14.49 à 14.79 s avec la 0.1.40 et
  14.69 à 14.85 s avec la 0.1.38, trois démarrages chacun à tour de rôle ; dans la deuxième mesure
  14.49 à 14.79 s à côté de 14.64 à 14.83 s avec la 0.1.39.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.3 à 35.6 ms en médiane
  avec un client et 35.5 à 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et
  97.9 à 101.7 ms pendant que chaque processeur est occupé.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 135.1 MiB
  avec la 0.1.40 et 135.7 MiB avec la 0.1.38.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.40 et 20,000 avec la 0.1.38 : après 100,000 les quatre processus d'analyse de la
  0.1.40 tiennent 75.0, 73.4, 73.5 et 93.2 MiB de mémoire anonyme, 343.5 MiB avec le serveur ;
  après 20,000 ceux de la 0.1.38 tiennent 92.9, 73.9, 73.0 et 93.1 MiB, 361.0 MiB avec le serveur.
  Dans la deuxième mesure, ceux de la 0.1.40 tiennent 92.4, 93.4, 92.2 et 87.0 MiB après 100,000,
  393.4 MiB avec le serveur, et ceux de la 0.1.39 72.7, 65.3, 57.0 et 86.9 MiB après 20,000 : le
  même programme, à 50 MiB d'écart entre deux exécutions (M1 de l'inventaire : les marches d'environ
  19 MiB viennent à un autre moment dans chaque exécution).
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 20.8 à 21.1 ms en médiane, et 21.5 à 21.7 ms dans la deuxième mesure ; les deux
  processus d'une session tiennent 147.6 à 162.6 MiB après 200 enregistrements.

### Une page d'un projet dans la 0.1.40

- **Un projet dont les paquets partagent les vérifications de la page, trois exécutions :** le
  premier démarrage prépare les dépendances en 425 à 429 ms, les démarrages suivants en 125 à 128
  ms ; la requête après une modification de la page prend 6.86 à 6.96 ms en médiane, après une
  modification de `Cargo.toml` 131.8 à 132.2 ms.
- **Un projet dans lequel un paquet a d'autres vérifications des dépassements, trois exécutions :**
  le premier démarrage prend 707.99 à 805.61 ms jusqu'à l'affichage de l'adresse, les démarrages
  suivants 243.77 à 249.33 ms en médiane, la requête après une modification de la page 6.82 à 6.97
  ms, après une modification de `Cargo.toml` 245.94 à 246.79 ms : comme avec la 0.1.39.

### La compilation et l'installation dans la 0.1.40

- **La compilation du programme** prend 23.5 s depuis un répertoire cible vide là où la compilation
  de la 0.1.39 prenait 16.9 s, une exécution chacune sur la machine calme.
- **Une installation** avec `cargo install --locked --path` dans un répertoire vide, avec un
  répertoire cible vide, trois fois chacune à tour de rôle : 24.2 à 24.4 s avec la 0.1.40 et 17.1 à
  17.5 s avec la 0.1.39, 7 s ou 41 pour cent de plus. Le crate tel qu'empaqueté s'installe en 24.5 s
  hors du checkout, et son premier démarrage avec un dossier de cache vide affiche l'adresse après
  14.9 s (`research/2026-12-25-0.1.40/installation.txt`). L'installeur en une ligne télécharge le
  crate avant la même compilation ; son temps avec la 0.1.40 figure dans le journal des
  modifications, sous la publication.
- **Ajouté le 2026-12-26, sur un Mac** (M5 Max, `aarch64-apple-darwin`, sur secteur, avec d'autres
  travaux sur la machine et sans exécution calme de référence ; `research/2026-12-25-0.1.40/mac-published/`) :
  `cargo install --locked`, quatre installations appariées chacune, les téléchargements chauds, a
  pris 11.326 s avec la 0.1.39 et 15.477 s avec la 0.1.40 en médiane, 4.157 s ou 36.7 pour cent de
  plus. fib(27), 120 requêtes chacun aux deux programmes installés, a pris 21.637 ms avec la 0.1.39
  et 20.668 ms avec la 0.1.40 en médiane, 22.945 et 21.909 ms au p95 : 4.1 pour cent de moins avec
  une seule unité.

## 0.1.39

Mesuré le 2026-12-25 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.38,
sur une machine calme, juste après `testctl.py full` : les 12 attentes d'une charge inférieure à 0.9
l'ont toutes atteinte, la plus longue après 35 s, et d'autres processus ont utilisé 0.03 à 0.45
processeur pendant une exécution. La pression d'entrée et de sortie que signale le noyau, lue toutes
les 30 s, était de 0.9 pour cent des 10 dernières secondes en médiane et de 55.6 pour cent au plus,
à des moments où une exécution lisait la bibliothèque qu'elle avait retirée du cache de pages. Ce
qui a changé sur le chemin d'une requête : rien pour un projet dont les paquets partagent les
vérifications des dépassements de la page ; pour un projet dont les paquets diffèrent, cargo est
interrogé une fois par préparation des dépendances sur l'identité qu'il donne à chaque crate dans
une compilation, et ne démarre aucun compilateur pour cela. Les phases `benchmarks`, `crates` et
`instances` de `measure.py` ont tourné contre la 0.1.38 telle qu'installée depuis crates.io, de
15:50 à 16:07, sur la compilation release de `4dfd9470`, dont le programme est celui du tag. Les
phases `crates` et `instances` ne mesurent que le nouveau programme, elles ont donc tourné une fois
de plus de 16:10 à 16:11 sur la compilation release de `e5876431`, le programme de la 0.1.38
(`research/2026-12-25-0.1.39/measurement/`, là `older-0.1.38-build/`).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-25 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 3,081,352 octets, la compilation du commit `4dfd9470` |
| Comparé avec | `rusterpret` 0.1.38 tel qu'installé depuis crates.io, 3,036,296 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 12 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte ; d'autres processus ont utilisé 0.03 à 0.45 processeur pendant une exécution ; aucune exécution n'a été répétée |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

### Requêtes dans la 0.1.39

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.38 | 0.1.38 p95 | Médiane 0.1.39 | 0.1.39 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.127 à 7.586 | 7.726 à 10.107 | 7.029 à 7.614 | 7.871 à 10.873 |
| première requête d'un processus neuf | 20 | 37.561 à 38.710 | 40.800 à 60.001 | 37.694 à 39.608 | 51.813 à 62.215 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.160 à 0.163 | 0.194 à 0.223 | 0.149 à 0.181 | 0.177 à 0.230 |
| requête après une modification, 7 lignes | 300 | 6.284 à 6.349 | 7.318 à 8.985 | 6.179 à 6.246 | 8.392 à 9.215 |
| requête après une modification, 59 lignes | 300 | 7.790 à 8.033 | 8.583 à 9.089 | 7.934 à 7.973 | 9.000 à 10.945 |
| requête après une modification, erreur de type | 300 | 10.397 à 10.475 | 11.384 à 14.649 | 10.381 à 10.471 | 11.826 à 15.251 |
| requête après une modification, 196 lignes | 300 | 35.289 à 35.610 | 43.203 à 47.128 | 35.655 à 36.062 | 45.438 à 48.703 |
| requête après une modification d'un module, 101 lignes | 300 | 24.771 à 24.943 | 33.921 à 34.040 | 24.786 à 24.819 | 33.597 à 34.239 |
| requête fib(27) interprétée | 30 | 31.762 à 31.955 | 32.996 à 33.581 | 31.993 à 32.148 | 32.905 à 38.998 |
| requête arrêtée par la limite de pas | 10 | 479.142 à 485.841 | 489.443 à 500.221 | 481.632 à 494.895 | 500.155 à 523.376 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 77.749 à 78.125 | 78.873 à 78.996 | 67.697 à 78.084 | 78.898 à 79.050 |
| formulaire pour une affaire déjà stockée | 300 | 0.425 à 0.438 | 0.739 à 0.778 | 0.421 à 0.436 | 0.754 à 0.770 |

- **Les médianes de neuf lignes chevauchent celles de la 0.1.38, une est plus basse et deux sont
  plus hautes avec la 0.1.39.** Plus basse : la requête après une modification de 7 lignes, 6.179 à
  6.246 ms à côté de 6.284 à 6.349 ms. Plus hautes : la requête après une modification de 196
  lignes, 35.655 à 36.062 ms à côté de 35.289 à 35.610 ms, et fib(27), 31.993 à 32.148 ms à côté de
  31.762 à 31.955 ms, 0.04 à 0.77 ms et 0.04 à 0.39 ms de plus, environ 1 et 0.7 pour cent. Aucune
  des deux n'a été examinée, et la cause est ouverte (M13 de l'inventaire). Pour l'ordre de grandeur
  seulement, non comme explication, puisque les deux programmes ont tourné dans la même fenêtre : la
  compilation de la 0.1.38 a pris 35.376 à 35.884 ms et 30.232 à 31.088 ms dans ces deux lignes le
  matin. Le fib(27) natif dans le processus du test se chevauche, 0.535 à 0.547 ms dans les passages
  de la 0.1.39 à côté de 0.523 à 0.556 ms dans ceux de la 0.1.38.
- **Répétée de 18:08 à 18:22, la phase `benchmarks` seule,** les 6 attentes atteintes, d'autres
  processus à 0.03 à 0.04 processeur (`repeated/` dans le dossier de la mesure) : la requête après
  une modification de 196 lignes se chevauche, 35.483 à 35.874 ms à côté de 35.446 à 35.643 ms, et
  fib(27) se chevauche de 0.05 ms, 31.783 à 32.417 ms à côté de 31.140 à 31.830 ms. Deux lignes qui
  se chevauchaient dans la première mesure sont plus hautes dans celle-ci : la requête arrêtée par la
  limite de pas, 486.584 à 486.645 ms à côté de 472.075 à 484.745 ms, et le démarrage du processus,
  7.282 à 7.464 ms à côté de 6.969 à 7.071 ms. Dans les deux mesures, les deux requêtes qui ne font
  qu'interpréter penchent vers le haut avec la 0.1.39, de 1 pour cent au plus ; savoir si c'est le
  programme reste ouvert et sera circonscrit dans la prochaine version (M13).
- **Corrigé le 2026-12-26, après la publication de la 0.1.40 :** ce qui suit vaut pour les deux
  compilations des checkouts. Telle qu'installée depuis crates.io, la 0.1.39 a pris 31.485 ms pour
  fib(27) et la 0.1.38 32.185 ms, la médiane de 15 tours à tour de rôle : la 0.1.39 installée
  n'était pas plus lente (changelog de la 0.1.40, « Publication »).
- **Ajouté le 2026-12-26, la cause :** avec les deux programmes compilés de la même façon, comme
  compilations release de leurs checkouts, la 0.1.39 a pris 31.998 ms pour fib(27) là où la 0.1.38
  a pris 31.279 ms, la médiane de 15 tours à tour de rôle, et 482.641 ms à côté de 475.868 ms à la
  limite de pas. Aucune ligne de l'interpréteur ne diffère entre les deux ; le nouveau code de la
  préparation avait déplacé la façon dont le compilateur découpe le programme en 16 unités d'une
  compilation release. Compilées comme une seule unité, la 0.1.39 et la 0.1.38 ont pris
  31.374 et 31.336 ms. La 0.1.40 est compilée comme une seule unité (voir là). Les chiffres du tableau ci-dessus comparent
  la compilation du checkout de la 0.1.39 avec la 0.1.38 telle qu'installée, deux compilations qui
  diffèrent, c'est pourquoi ils montraient moins (`research/2026-12-25-0.1.40/interpreter-speed/`).
- **Des onze programmes d'exemple, deux sont plus bas et aucun n'est plus haut,** avec les mêmes pas
  : `abstractions.rs`, 0.377 à 0.381 ms à côté de 0.383 à 0.392 ms, et `math.rs`, 3.196 à 3.244 ms à
  côté de 3.259 à 3.310 ms.
- **Le binaire est plus grand de 45,056 octets** que celui de la 0.1.38 telle qu'installée.

### Une page d'un projet dans la 0.1.39

Trois exécutions chacune, en millisecondes ; un démarrage est mesuré jusqu'à l'affichage de
l'adresse, la valeur la plus basse et la plus haute des trois exécutions. « 0.1.38 » est la
compilation release de `e5876431`, mesurée trois minutes après la 0.1.39 avec le même `measure.py`.

| Mesure | Échantillons | 0.1.38 | 0.1.39 |
| --- | ---: | ---: | ---: |
| les paquets partagent les vérifications de la page (`crates`) : premier démarrage | 1 | 405.16 à 1,675.66 | 421.49 à 450.17 |
| démarrages suivants, médiane | 4 | 131.63 à 133.90 | 132.63 à 134.36 |
| une requête inchangée, médiane | 2,000 | 0.42 à 0.44 | 0.42 à 0.51 |
| requête après une modification de la page, médiane | 200 | 6.83 à 6.99 | 6.77 à 6.92 |
| requête après une modification de `Cargo.toml`, médiane | 20 | 131.50 à 132.50 | 131.34 à 132.71 |
| un paquet avec d'autres vérifications des dépassements (`instances`) : premier démarrage | 1 | 587.78 à 602.33 | 701.35 à 723.14 |
| démarrages suivants, médiane | 4 | 129.74 à 131.28 | 244.17 à 245.90 |
| une requête inchangée, médiane | 2,000 | 0.43 à 0.44 | 0.42 à 0.55 |
| requête après une modification de la page, médiane | 200 | 6.86 à 6.92 | 6.75 à 6.96 |
| requête après une modification de `Cargo.toml`, médiane | 20 | 130.24 à 131.21 | 243.12 à 244.29 |

- **Un projet dont les paquets partagent les vérifications de la page ne paie rien** pour le choix
  de l'exportateur : chaque ligne se chevauche. Le premier des trois premiers démarrages de la
  0.1.38 a pris 1,675.66 ms, les deux autres 405.16 et 429.34 ms ; cela n'a pas été examiné.
- **Un projet dans lequel un paquet a d'autres vérifications des dépassements paie environ 113 ms
  par préparation des dépendances** pour l'appel qui demande les identités à cargo : les démarrages
  suivants prennent 244.17 à 245.90 ms à côté de 129.74 à 131.28 ms, la requête après une
  modification de `Cargo.toml` 243.12 à 244.29 ms à côté de 130.24 à 131.21 ms, le premier démarrage
  701.35 à 723.14 ms à côté de 587.78 à 602.33 ms. Une requête après une modification de la page et
  une requête inchangée ne paient rien. C'est le chiffre que demandait M12 de l'inventaire : le
  programme est `examples/crates` avec `[profile.dev.package.strsim] overflow-checks = false`, une
  dépendance ; un projet avec plus de paquets n'a pas été mesuré.
- **Les deux programmes ne font pas le même travail dans la seconde moitié du tableau :** la 0.1.38
  choisissait l'exportateur d'une instance partagée autrement que la 0.1.39 et répondait à une telle
  instance différemment d'un démarrage à l'autre. La différence est le prix de l'appel, non une perte
  de vitesse dans le même travail.

## 0.1.38

Mesuré le 2026-12-25 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.37,
sur une machine calme : un redémarrage à 05:31 avait mis fin à la vérification quotidienne du
système, les 9 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 30
s, et d'autres processus ont utilisé 0.03 à 0.45 processeur pendant une exécution. La pression
d'entrée et de sortie que signale le noyau, lue toutes les 30 s, était de 2.1 pour cent des 10
dernières secondes en médiane et de 42.2 pour cent au plus, à des moments où une exécution lisait la
bibliothèque qu'elle avait retirée du cache de pages. Ce qui a changé sur le chemin d'une requête :
rien pour un projet dont les paquets partagent les vérifications des dépassements de la page ; pour
un projet dont les paquets diffèrent, le compilateur est interrogé sur les instances que chaque
crate exporte. Les phases `benchmarks` et `crates` de `measure.py` ont tourné contre la 0.1.37 telle
qu'installée depuis crates.io, de 08:40 à 08:54, sur la compilation release de `e5876431`, dont le
programme est celui du tag (`research/2026-12-24-0.1.38/measurement/`).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-25 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 3,036,104 octets, la compilation du commit `e5876431` |
| Comparé avec | `rusterpret` 0.1.37 tel qu'installé depuis crates.io, 2,952,240 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 9 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte ; d'autres processus ont utilisé 0.03 à 0.45 processeur pendant une exécution ; aucune exécution n'a été répétée |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

### Requêtes dans la 0.1.38

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.37 | 0.1.37 p95 | Médiane 0.1.38 | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.752 à 7.336 | 10.373 à 11.021 | 7.122 à 7.142 | 7.766 à 9.073 |
| première requête d'un processus neuf | 20 | 35.607 à 37.700 | 46.288 à 51.981 | 37.050 à 49.078 | 58.654 à 59.400 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.146 à 0.169 | 0.182 à 0.230 | 0.161 à 0.189 | 0.203 à 0.241 |
| requête après une modification, 7 lignes | 300 | 6.129 à 6.334 | 7.866 à 20.316 | 6.134 à 6.300 | 8.635 à 9.441 |
| requête après une modification, 59 lignes | 300 | 7.880 à 7.996 | 8.789 à 11.268 | 7.867 à 7.975 | 9.022 à 11.609 |
| requête après une modification, erreur de type | 300 | 10.423 à 10.568 | 11.734 à 25.377 | 10.391 à 10.432 | 11.078 à 14.910 |
| requête après une modification, 196 lignes | 300 | 35.474 à 35.578 | 45.376 à 46.983 | 35.376 à 35.884 | 44.233 à 49.116 |
| requête après une modification d'un module, 101 lignes | 300 | 24.765 à 24.943 | 33.476 à 34.668 | 24.664 à 24.818 | 31.752 à 33.239 |
| requête fib(27) interprétée | 30 | 31.199 à 31.603 | 32.820 à 37.698 | 30.232 à 31.088 | 31.599 à 32.729 |
| requête arrêtée par la limite de pas | 10 | 468.910 à 487.772 | 494.761 à 498.330 | 475.254 à 480.590 | 482.513 à 487.034 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.107 à 67.132 | 78.274 à 78.911 | 67.122 à 67.154 | 78.471 à 78.576 |
| formulaire pour une affaire déjà stockée | 300 | 0.398 à 0.442 | 0.758 à 0.809 | 0.438 à 0.441 | 0.759 à 0.795 |

- **Les médianes de onze lignes chevauchent celles de la 0.1.37, et une est plus basse avec la
  0.1.38 :** fib(27), 30.232 à 31.088 ms à côté de 31.199 à 31.603 ms. Le fib(27) natif dans le
  processus du test, qui n'exécute aucun code de Rusterpret, est plus haut dans les mêmes
  exécutions, 0.662 à 0.669 ms à côté de 0.633 à 0.649 ms, ce n'est donc pas un gain de la 0.1.38
  (M5 de l'inventaire). Aucune ligne n'est plus haute.
- **Des onze programmes d'exemple, aucun ne sort du lot,** avec les mêmes pas.
- **Le binaire est plus grand de 83,864 octets** que celui de la 0.1.37 ; l'analyse des instances
  que chaque crate exporte est du code nouveau, aucune autre cause n'est avancée.

### Une page d'un projet dans la 0.1.38

- **La phase `crates`, trois exécutions du nouveau programme,** un projet dont les paquets partagent
  les réglages de la page : le premier démarrage prépare les dépendances en 383 à 611 ms, les
  démarrages suivants en 121 à 124 ms ; la requête après une modification de la page prend 6.92 à
  6.95 ms en médiane, après une modification de `Cargo.toml` 127.8 à 128.7 ms, là où la 0.1.37
  prenait 132.1 à 133.2 ms le soir du 2026-12-24 ; une requête inchangée 0.44 à 0.54 ms.
- **Un projet dont les paquets ont d'autres vérifications des dépassements** n'a pas été mesuré : un
  tel projet était refusé avec 501 jusqu'à la 0.1.37, il n'y a donc rien à comparer, et son prix, le
  compilateur interrogé sur les instances que chaque crate exporte dans un dossier de compilation
  propre, reste ouvert (M12 de l'inventaire).

### La mesure complète de la 0.1.38, ajoutée le 2026-12-25

Mesuré de 16:30 à 18:06 sur la machine calme. Chaque phase de `measure.py` a tourné contre la
0.1.37 telle qu'installée depuis crates.io, sur la compilation release de `e5876431`, dont le
programme est celui du tag, un binaire de 3,036,104 octets
(`research/2026-12-24-0.1.38/measurement-full/`). Les 34 attentes d'une charge inférieure à 0.9
l'ont toutes atteinte, la plus longue après 135 s. D'autres processus ont utilisé 0.03 à 0.46
processeur pendant une exécution des phases jusqu'à `long` et de `crates`. Dans les trois
exécutions de `interface` et de `playground`, `measure.py` a compté 0.95 à 1.02 processeur comme
utilisé par d'autres ; les deux phases ont été relancées de 18:23 à 18:27 avec le même compte, 0.96
à 1.01, alors que la liste des processus ne montrait aucun autre travail, si bien que ce compte
vient de la mesure et non d'un autre programme. Pourquoi elle compte ainsi n'a pas été examiné
(`repeated/`). La pression d'entrée et de sortie que signale le noyau, lue toutes les 30 s pendant
toute l'exécution, était de 0.1 pour cent des 10 dernières s en médiane, de 43.5 pour cent au p95 et
de 77.5 pour cent au plus, dans des moments où une exécution lisait la bibliothèque qu'elle avait
retirée du cache de pages. La médiane et le p95 les plus bas et les plus hauts de trois exécutions à
tour de rôle, en millisecondes ; ces chiffres s'ajoutent à ceux plus haut, qui ont eux aussi été
pris sur une machine calme.

| Mesure | Échantillons | Médiane 0.1.37 | 0.1.37 p95 | Médiane 0.1.38 | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.329 à 7.532 | 7.885 à 11.029 | 7.033 à 7.534 | 8.212 à 10.548 |
| première requête d'un processus neuf | 20 | 37.635 à 37.808 | 50.510 à 56.503 | 37.178 à 44.109 | 51.383 à 60.904 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.176 à 0.187 | 0.232 à 0.245 | 0.170 à 0.198 | 0.220 à 0.254 |
| requête après une modification, 7 lignes | 300 | 6.171 à 6.256 | 7.843 à 9.345 | 6.227 à 6.358 | 9.396 à 9.657 |
| requête après une modification, 59 lignes | 300 | 7.803 à 7.954 | 9.885 à 11.166 | 7.964 à 7.976 | 11.416 à 11.576 |
| requête après une modification, erreur de type | 300 | 10.446 à 10.585 | 11.508 à 14.637 | 10.412 à 10.612 | 11.478 à 14.798 |
| requête après une modification, 196 lignes | 300 | 35.674 à 35.928 | 45.602 à 47.815 | 35.700 à 35.996 | 46.077 à 48.457 |
| requête après une modification d'un module, 101 lignes | 300 | 24.748 à 25.040 | 33.849 à 34.213 | 24.873 à 25.100 | 32.985 à 35.054 |
| requête fib(27) interprétée | 30 | 30.852 à 33.396 | 32.373 à 38.930 | 31.188 à 31.475 | 32.391 à 33.357 |
| requête arrêtée par la limite de pas | 10 | 479.547 à 510.676 | 488.802 à 532.450 | 478.779 à 479.909 | 486.494 à 495.580 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 77.940 à 78.142 | 78.890 à 79.084 | 78.014 à 78.185 | 78.903 à 79.126 |
| formulaire pour une affaire déjà stockée | 300 | 0.433 à 0.439 | 0.756 à 0.781 | 0.408 à 0.435 | 0.616 à 0.754 |

- **Les médianes de onze lignes chevauchent celles de la 0.1.37.** La requête après une
  modification de 59 lignes est plus haute avec la 0.1.38, 7.964 à 7.976 ms à côté de 7.803 à 7.954
  ms ; dans la mesure du matin, les deux se chevauchaient, 7.867 à 7.975 ms à côté de 7.880 à 7.996
  ms, si bien que les deux ensemble ne montrent aucune différence entre les programmes. fib(27), qui
  était plus bas avec la 0.1.38 le matin, se chevauche ici.
- **Des onze programmes d'exemple, deux se trouvent hors des plages,** tous deux plus hauts avec la
  0.1.38 : `abstractions.rs` avec 0.380 à 0.384 ms à côté de 0.373 à 0.379 ms, avec les mêmes pas,
  et `system.rs` avec 0.488 à 0.524 ms à côté de 0.476 à 0.485 ms, dont les pas diffèrent d'une
  exécution à l'autre. Le matin, aucun ne se trouvait hors des plages (M5 de l'inventaire).
- **Le premier démarrage avec un dossier de cache vide** prend 14.12 à 14.63 s avec la 0.1.38 et
  14.37 à 14.56 s avec la 0.1.37, trois démarrages chacun à tour de rôle.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.3 à 35.5 ms en médiane
  avec un client et 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et 98.4 à
  101.7 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client, le
  processus d'analyse tient 62.6 à 63.6 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 131.3 MiB
  avec la 0.1.38 et 130.7 MiB avec la 0.1.37.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.38 et 20,000 avec la 0.1.37 : après 20,000 les processus d'analyse tiennent 345.5 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.37 tient 303.8 MiB, et 358.4 MiB après 100,000, là où la 0.1.37
  tenait 383.2 MiB le 2026-12-24. La mémoire anonyme d'un processus d'analyse évolue par marches
  d'environ 19 MiB, la plupart des lectures vers 53, 73 et 92 MiB et quelques-unes entre deux
  marches : après 20,000 les quatre de la 0.1.37 se trouvaient à
  73.2, 72.8, 59.8 et 72.4 MiB et les quatre de la 0.1.38 à 72.8, 83.2, 73.9 et 92.1 MiB, l'un
  d'eux à 91.8 MiB dès la première lecture ; après 100,000 ceux de la 0.1.38 se trouvaient à 73.2,
  92.5, 74.1 et 92.5 MiB. Une exécution chacune ne montre pas si la 0.1.38 atteint une marche plus
  tôt : avec la 0.1.37, trois des quatre se trouvaient à la marche la plus haute après 100,000 le
  2026-12-24 (M1 de l'inventaire).
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 20.8 à 20.9 ms en médiane, là où la 0.1.37 prenait 22.0 à 22.2 ms le 2026-12-24 ; les
  deux processus d'une session tiennent 147.6 à 163.1 MiB après 200 enregistrements. Relancé : 20.8
  à 20.9 ms et 148.0 à 162.3 MiB.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  422 à 450 ms, les démarrages suivants en 124 à 125 ms, là où la 0.1.37 prenait 123 à 124 ms ; la
  requête après une modification de la page prend 6.87 à 6.93 ms en médiane, après une modification
  de `Cargo.toml` 131.0 à 132.1 ms, là où la 0.1.37 prenait 132.1 à 133.2 ms.

## 0.1.37

Mesuré le 2026-12-24 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.36.
Ce qui a changé sur le chemin d'une requête : une requête après une modification du manifeste ou
d'une configuration de cargo demande `cargo config get --show-origin` une fois de plus et écrit
l'instantané ; une requête après une modification d'une page, non. **Cette mesure n'a pas tourné sur
une machine calme, et ce n'est pas la mesure complète de la version.** La vérification quotidienne
que le système fait de ses fichiers (`aide`) tournait et chargeait le disque (la pression d'entrée
et de sortie que signale le noyau était de 58 à 65 pour cent à la fin), et aucune des 9 attentes
d'une charge inférieure à 0.9 ne l'a atteinte. Les phases `benchmarks` et `crates` de `measure.py`
ont tourné contre la 0.1.36 telle qu'installée depuis crates.io, de 05:54 à 06:22, sur la
compilation release de `3760904c`, dont le programme est celui du tag
(`research/2026-12-24-0.1.37/measurement/`). Les deux programmes ont tourné à tour de rôle, si bien
que le disque a pesé sur les deux de la même façon : **les médianes peuvent être comparées, les p95
et les valeurs les plus hautes ne le peuvent pas.** Pendant la première exécution de l'ancien
programme, les tests d'une autre branche ont tourné sur la même machine pendant quelques minutes ;
d'autres processus ont utilisé 0.16 processeur dans cette exécution. La mesure complète, prise le
même soir sans `aide`, est la dernière partie de cette section.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,951,976 octets, la compilation du commit `3760904c` |
| Comparé avec | `rusterpret` 0.1.36 tel qu'installé depuis crates.io, 2,875,848 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | aucune des 9 attentes d'une charge inférieure à 0.9 ne l'a atteinte, la charge était de 1.29 à 1.87 au début d'une exécution ; d'autres processus ont utilisé 0.05 à 0.23 processeur pendant une exécution ; aucune exécution n'a été répétée |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

### Requêtes dans la 0.1.37

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.36 | 0.1.36 p95 | Médiane 0.1.37 | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.554 à 7.817 | 8.394 à 10.052 | 7.212 à 7.435 | 7.981 à 11.035 |
| première requête d'un processus neuf | 20 | 36.120 à 45.146 | 48.248 à 60.048 | 36.451 à 44.995 | 49.482 à 60.851 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.168 à 0.199 | 0.199 à 0.243 | 0.149 à 0.164 | 0.183 à 0.228 |
| requête après une modification, 7 lignes | 300 | 6.181 à 6.259 | 8.504 à 9.287 | 6.177 à 6.280 | 8.741 à 9.406 |
| requête après une modification, 59 lignes | 300 | 7.812 à 7.928 | 8.576 à 10.919 | 7.821 à 8.056 | 8.799 à 9.943 |
| requête après une modification, erreur de type | 300 | 10.492 à 10.553 | 14.803 à 16.040 | 10.336 à 10.534 | 13.489 à 15.456 |
| requête après une modification, 196 lignes | 300 | 35.599 à 36.169 | 44.948 à 55.345 | 35.384 à 36.098 | 47.123 à 49.515 |
| requête après une modification d'un module, 101 lignes | 300 | 24.602 à 24.823 | 33.863 à 35.314 | 24.665 à 24.767 | 32.685 à 35.317 |
| requête fib(27) interprétée | 30 | 31.471 à 31.710 | 32.802 à 34.769 | 30.843 à 31.467 | 32.255 à 32.595 |
| requête arrêtée par la limite de pas | 10 | 481.791 à 488.226 | 491.775 à 496.542 | 471.717 à 484.402 | 485.967 à 491.291 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 122.540 à 177.658 | 144.855 à 268.522 | 122.607 à 166.506 | 135.039 à 211.573 |
| formulaire pour une affaire déjà stockée | 300 | 0.409 à 0.427 | 0.689 à 0.718 | 0.409 à 0.440 | 0.681 à 0.803 |

- **Les médianes de neuf lignes chevauchent celles de la 0.1.36, et trois sont plus basses avec la
  0.1.37 :** le démarrage du processus, 7.212 à 7.435 ms à côté de 7.554 à 7.817 ms, la requête sur
  une version réutilisée, 0.149 à 0.164 ms à côté de 0.168 à 0.199 ms, et fib(27), 30.843 à 31.467
  ms à côté de 31.471 à 31.710 ms. Aucune ligne n'est plus haute. Les requêtes qui ne font
  qu'interpréter bougent de quelques pour cent d'une compilation à l'autre (M5 de l'inventaire), ce
  n'est donc pas un gain de la 0.1.37.
- **Le disque se voit dans les deux programmes de la même façon :** le formulaire qui stocke une
  affaire prend 122.540 à 177.658 ms et 122.607 à 166.506 ms en médiane, là où il prenait 77 à 78 ms
  sur la machine calme.
- **Des onze programmes d'exemple, deux sortent du lot,** avec les mêmes pas : `abstractions.rs` est
  plus haut avec la 0.1.37, 0.381 à 0.409 ms à côté de 0.375 à 0.379 ms, et `math.rs` plus bas,
  3.103 à 3.183 ms à côté de 3.192 à 3.224 ms. Le fib(27) natif dans le processus du test, qui
  n'exécute aucun code de Rusterpret, est aussi plus haut, 0.547 à 0.552 ms à côté de 0.521 à 0.545
  ms.
- **Le binaire est plus grand de 76,128 octets** que celui de la 0.1.36 ; aucune cause n'est
  avancée.

### Une page d'un projet dans la 0.1.37

- **La phase `crates`, trois exécutions du nouveau programme :** la requête après une modification
  de `Cargo.toml` prend 134.74 à 135.34 ms en médiane, là où la 0.1.36 prenait 120.4 à 121.7 ms sur
  la machine calme ; c'est le prix de l'instantané, un appel de cargo de plus. Les démarrages
  suivants préparent les dépendances en 129 à 200 ms (dans deux exécutions 129 ms, dans une 200 ms),
  la requête après une modification de la page prend 6.85 à 7.04 ms, une requête inchangée 0.42 à
  0.50 ms.
- **En chemin, avant toute publication,** la mesure a trouvé que la première version de l'instantané
  relançait le processus d'analyse à chaque modification de `Cargo.toml`, 170 ms au lieu de 120 ms ;
  la cause et la correction se trouvent sous 0.1.37 dans le changelog et dans
  `research/2026-12-24-snapshot/pwd-and-the-analysis.md`.

### La mesure complète de la 0.1.37, ajoutée le 2026-12-24

Mesuré dans la fenêtre du soir, de 20:55 à 22:43, après que la vérification quotidienne du système a
chargé le disque du matin jusqu'au soir. Chaque phase de `measure.py` a tourné contre la 0.1.36
telle qu'installée depuis crates.io, sur la compilation release de `3760904c`, dont le programme est
celui du tag, un binaire de 2,951,976 octets (`research/2026-12-24-0.1.37/measurement-full/`). 32
des 35 attentes d'une charge inférieure à 0.9 l'ont atteinte ; les trois qui ne l'ont pas atteinte
se trouvaient avant la deuxième et la troisième exécution de `endurance` (charge 1.26 et 3.46) et
avant la première exécution de `interface` (charge 2.15), et d'autres processus ont utilisé 0.02 à
0.40 processeur pendant une exécution. La pression d'entrée et de sortie que signale le noyau, lue
toutes les 30 s pendant toute l'exécution, était de 2.8 pour cent des 10 dernières s en médiane, de
65 pour cent au p95 et de 81.6 pour cent au plus ; elle a été la plus haute pendant cinq minutes
après la première exécution de `endurance`, pendant que la deuxième attendait. La première passe
s'est terminée à 21:14 dans la phase `written` : le processus d'analyse d'un serveur de la 0.1.37
qui venait d'être arrêté par KILL a écrit sa graine dans le dossier de cache en cours de
suppression. Ses trois exécutions du benchmark ont été gardées et les autres phases relancées ; la
cause est une constatation pour la 0.1.38 (voir le changelog). La médiane et le p95 les plus bas et
les plus hauts de trois exécutions à tour de rôle, en millisecondes ; ces chiffres remplacent ceux
plus haut, qui ont été pris sous la charge du disque.

| Mesure | Échantillons | Médiane 0.1.36 | 0.1.36 p95 | Médiane 0.1.37 | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.928 à 7.174 | 8.019 à 10.885 | 7.410 à 7.529 | 10.661 à 11.400 |
| première requête d'un processus neuf | 20 | 36.594 à 38.299 | 47.690 à 56.919 | 37.163 à 48.687 | 54.498 à 60.175 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.149 à 0.192 | 0.188 à 0.244 | 0.148 à 0.179 | 0.193 à 0.249 |
| requête après une modification, 7 lignes | 300 | 6.118 à 6.216 | 6.807 à 9.192 | 6.174 à 6.353 | 6.711 à 10.064 |
| requête après une modification, 59 lignes | 300 | 7.803 à 7.942 | 8.471 à 9.156 | 7.713 à 7.969 | 8.237 à 22.775 |
| requête après une modification, erreur de type | 300 | 10.449 à 10.528 | 11.339 à 14.120 | 10.244 à 10.587 | 14.156 à 26.989 |
| requête après une modification, 196 lignes | 300 | 35.471 à 35.738 | 45.541 à 48.441 | 35.253 à 35.651 | 46.940 à 48.627 |
| requête après une modification d'un module, 101 lignes | 300 | 24.593 à 24.770 | 33.307 à 33.936 | 24.492 à 24.638 | 33.110 à 34.033 |
| requête fib(27) interprétée | 30 | 36.626 à 37.695 | 37.548 à 38.658 | 31.155 à 31.647 | 32.896 à 40.685 |
| requête arrêtée par la limite de pas | 10 | 568.137 à 580.722 | 574.692 à 590.688 | 476.503 à 484.981 | 486.623 à 504.963 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.886 à 78.123 | 78.884 à 80.250 | 67.864 à 78.121 | 78.920 à 79.050 |
| formulaire pour une affaire déjà stockée | 300 | 0.413 à 0.436 | 0.747 à 0.765 | 0.406 à 0.438 | 0.678 à 0.768 |

- **Les médianes de neuf lignes chevauchent celles de la 0.1.36.** Le démarrage du processus est
  plus haut avec la 0.1.37, 7.410 à 7.529 ms à côté de 6.928 à 7.174 ms ; dans la mesure du matin,
  il était plus bas, 7.212 à 7.435 ms à côté de 7.554 à 7.817 ms, si bien que les deux ensemble ne
  montrent aucune différence entre les programmes.
- **fib(27) et la requête arrêtée par la limite de pas sont plus basses avec la 0.1.37,** 31.155 à
  31.647 ms à côté de 36.626 à 37.695 ms et 476.503 à 484.981 ms à côté de 568.137 à 580.722 ms. Ce
  n'est pas un gain de la 0.1.37 : la même 0.1.36 installée a pris 31.471 à 31.710 ms et 481.791 à
  488.226 ms le matin, et sa compilation du tag 31.609 à 32.701 ms et 477.603 à 489.563 ms le
  2026-12-23. Ce soir-là, les trois exécutions de la 0.1.36 installée ont été plus lentes dans les
  requêtes qui ne font qu'interpréter ; aucune cause n'est avancée.
- **Des onze programmes d'exemple, deux se trouvent hors des plages,** tous deux plus bas avec la
  0.1.37 et avec les mêmes pas : `doubled.rs` avec 0.148 à 0.149 ms à côté de 0.160 à 0.195 ms, et
  `numbers.rs` avec 0.442 à 0.449 ms à côté de 0.452 à 0.490 ms (M5 de l'inventaire).
- **Le premier démarrage avec un dossier de cache vide** prend 14.59 à 15.02 s avec la 0.1.37 et
  14.31 à 15.22 s avec la 0.1.36, trois démarrages chacun à tour de rôle.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.0 à 35.5 ms en médiane
  avec un client et 35.6 à 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et
  97.8 à 99.9 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client, le
  processus d'analyse tient 62.6 à 81.8 MiB de mémoire anonyme ; dans l'une des trois exécutions,
  c'est environ 20 MiB de plus que dans les autres (M1 de l'inventaire).
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 127.8 MiB
  avec la 0.1.37 et 131.7 MiB avec la 0.1.36.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.37 et 20,000 avec la 0.1.36 : après 20,000 les processus d'analyse tiennent 304.6 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.36 tient 315.5 MiB, et 383.2 MiB après 100,000, là où la 0.1.36
  tenait 339.5 MiB le 2026-12-23. Dans cette exécution, trois des quatre processus d'analyse de la
  0.1.37 tenaient à la fin environ 20 MiB de plus que le quatrième, la marche de M1 de l'inventaire.
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 22.0 à 22.2 ms en médiane, là où la 0.1.36 prenait 20.9 à 21.1 ms le 2026-12-23 ; les
  deux processus d'une session tiennent 148.1 à 163.5 MiB après 200 enregistrements.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  386 à 430 ms, les démarrages suivants en 123 à 124 ms, là où la 0.1.36 prenait 111 à 117 ms ; la
  requête après une modification de la page prend 6.73 à 6.97 ms en médiane, après une modification
  de `Cargo.toml` 132.1 à 133.2 ms, là où la 0.1.36 prenait 120.4 à 121.7 ms : le prix de
  l'instantané, comme le matin.

## 0.1.36

Mesuré le 2026-12-23 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.35.
Ce qui a changé sur le chemin d'une requête : rien n'est censé changer ; les appels de cargo portent
plus de surcharges et les flags vérifiés, la règle des noms cachés lit une table, et les
vérifications des dépassements de la bibliothèque standard suivent la page. **Cette mesure n'a pas
tourné sur une machine calme, et ce n'est pas la mesure complète de la version.** La vérification
quotidienne que le système fait de ses fichiers (`aide`) tournait depuis 03:34 et chargeait le
disque : la pression d'entrée et de sortie que signale le noyau (`/proc/pressure/io`) était de 33 à
50 pour cent et de 90 pour cent à sa fin, et aucune des 16 attentes d'une charge inférieure à 0.9 ne
l'a atteinte. Les phases `benchmarks`, `starts` et `crates` de `measure.py` ont tourné contre la
0.1.35 telle qu'installée depuis crates.io, de 12:36 à 13:15, sur la compilation de `bbd8773e`, dont
le programme est celui du tag (`research/2026-12-23-0.1.36/measurement/`). Les deux programmes ont
tourné à tour de rôle, si bien que le disque a pesé sur les deux de la même façon : **les médianes
peuvent être comparées, les p95 et les valeurs les plus hautes ne le peuvent pas.** La mesure
complète, prise le même soir sans `aide`, est la dernière partie de cette section.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,875,832 octets, la compilation du commit `bbd8773e` |
| Comparé avec | `rusterpret` 0.1.35 tel qu'installé depuis crates.io, 2,796,608 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | aucune des 16 attentes d'une charge inférieure à 0.9 ne l'a atteinte, la charge était de 1.55 à 6.95 au début d'une exécution ; d'autres processus ont utilisé 0.13 à 0.90 processeur pendant une exécution du benchmark et 0.70 à 2.27 pendant une de `crates` ; aucune exécution n'a été répétée |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

### Requêtes dans la 0.1.36

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.35 | 0.1.35 p95 | Médiane 0.1.36 | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.202 à 7.444 | 7.980 à 8.381 | 7.043 à 7.573 | 8.112 à 10.036 |
| première requête d'un processus neuf | 20 | 37.002 à 39.542 | 48.318 à 52.061 | 35.817 à 38.213 | 51.747 à 61.092 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.147 à 0.209 | 0.180 à 0.253 | 0.148 à 0.165 | 0.187 à 0.226 |
| requête après une modification, 7 lignes | 300 | 6.282 à 6.339 | 8.214 à 9.060 | 6.003 à 6.363 | 8.175 à 10.012 |
| requête après une modification, 59 lignes | 300 | 7.941 à 7.974 | 8.961 à 11.712 | 7.938 à 8.062 | 9.030 à 34.231 |
| requête après une modification, erreur de type | 300 | 10.484 à 10.710 | 13.714 à 14.785 | 9.962 à 10.636 | 11.056 à 44.530 |
| requête après une modification, 196 lignes | 300 | 35.897 à 37.926 | 48.367 à 116.833 | 35.075 à 36.395 | 46.690 à 51.749 |
| requête après une modification d'un module, 101 lignes | 300 | 24.704 à 25.029 | 32.938 à 34.573 | 24.229 à 24.825 | 32.785 à 34.680 |
| requête fib(27) interprétée | 30 | 31.690 à 32.252 | 32.831 à 34.761 | 31.920 à 32.178 | 33.454 à 34.775 |
| requête arrêtée par la limite de pas | 10 | 485.179 à 491.650 | 499.208 à 503.501 | 490.350 à 496.424 | 499.143 à 505.397 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 144.611 à 189.219 | 167.538 à 884.718 | 144.717 à 189.014 | 166.969 à 244.713 |
| formulaire pour une affaire déjà stockée | 300 | 0.426 à 0.434 | 0.497 à 0.565 | 0.425 à 0.441 | 0.599 à 0.748 |

- **Les médianes de chaque ligne chevauchent celles de la 0.1.35.** Aucune ligne n'est plus haute
  avec la 0.1.36.
- **Le disque se voit dans les deux programmes de la même façon :** le formulaire qui stocke une
  affaire prend 144.611 à 189.219 ms et 144.717 à 189.014 ms en médiane, là où la 0.1.34 et la
  0.1.33 prenaient 78 ms sur la machine calme, et les p95 de plusieurs lignes s'étalent sur un
  multiple de leur médiane.
- **Les onze programmes d'exemple** font les mêmes pas avec les deux programmes. Les médianes de
  huit se recouvrent, et trois sont plus basses avec la 0.1.36 : `integers.rs` avec 8.508 à 8.560 ms
  à côté de 8.611 à 8.937 ms, `collections.rs` avec 1.024 à 1.029 ms à côté de 1.033 à 1.075 ms, et
  `details.rs` avec 0.809 à 0.810 ms à côté de 0.824 à 0.864 ms. Les requêtes qui ne font
  qu'interpréter bougent de quelques pour cent d'une compilation à l'autre (M5 de l'inventaire), ce
  n'est donc pas un gain de la 0.1.36.
- **Le premier démarrage avec un dossier de cache vide** a pris 15.12 à 17.80 s avec la 0.1.35 et
  15.12 à 17.83 s avec la 0.1.36, trois démarrages chacun à tour de rôle, 104,914,179 octets dans le
  dossier de cache.

### Une page d'un projet dans la 0.1.36

- **La phase `crates`, une exécution sur trois :** la requête après une modification de la page
  prend 7.15 ms en médiane, après une modification de `Cargo.toml` 120.20 ms ; les démarrages
  suivants préparent les dépendances en 115 ms, une requête inchangée prend 0.48 ms. D'autres
  processus ont utilisé 0.83 processeur pendant cette exécution. Les deux autres exécutions ont été
  davantage perturbées, avec 0.70 et 2.27 processeurs utilisés par d'autres et des démarrages
  suivants de 336 ms et 1.5 s en médiane, et ne sont pas citées ; les trois se trouvent dans le
  dossier de la mesure.

### La mesure complète de la 0.1.36, ajoutée le 2026-12-23

Mesuré dans la fenêtre du soir, de 20:15 à 21:56, sur la machine calme : la vérification quotidienne
du système s'était terminée à 16:54, les 34 attentes d'une charge inférieure à 0.9 l'ont toutes
atteinte, la plus longue après 195 s, et d'autres processus ont utilisé 0.02 à 0.06 processeur
pendant une exécution. Chaque phase de `measure.py` a tourné contre la 0.1.35 telle qu'installée
depuis crates.io, sur la compilation release du tag `5621704`, un binaire de 2,875,832 octets
(`research/2026-12-23-0.1.36/measurement-full/`). La médiane et le p95 les plus bas et les plus
hauts de trois exécutions à tour de rôle, en millisecondes ; ces chiffres remplacent ceux plus haut,
qui ont été pris sous la charge du disque.

| Mesure | Échantillons | Médiane 0.1.35 | 0.1.35 p95 | Médiane 0.1.36 | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.044 à 7.331 | 8.138 à 10.242 | 7.227 à 7.709 | 7.833 à 10.245 |
| première requête d'un processus neuf | 20 | 37.063 à 39.879 | 52.815 à 61.550 | 37.534 à 44.512 | 56.206 à 60.976 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.170 à 0.207 | 0.219 à 0.274 | 0.165 à 0.188 | 0.213 à 0.244 |
| requête après une modification, 7 lignes | 300 | 6.289 à 6.325 | 8.481 à 9.364 | 6.114 à 6.263 | 7.144 à 9.476 |
| requête après une modification, 59 lignes | 300 | 7.975 à 8.097 | 10.086 à 11.552 | 7.920 à 7.980 | 11.005 à 11.623 |
| requête après une modification, erreur de type | 300 | 10.448 à 10.558 | 14.825 à 15.614 | 10.408 à 10.542 | 11.649 à 15.565 |
| requête après une modification, 196 lignes | 300 | 35.400 à 36.327 | 45.798 à 51.973 | 35.667 à 35.874 | 47.533 à 48.794 |
| requête après une modification d'un module, 101 lignes | 300 | 24.829 à 24.898 | 33.083 à 33.597 | 24.790 à 25.018 | 35.377 à 37.553 |
| requête fib(27) interprétée | 30 | 31.476 à 31.882 | 32.949 à 40.521 | 31.609 à 32.701 | 34.136 à 39.423 |
| requête arrêtée par la limite de pas | 10 | 487.992 à 492.727 | 492.865 à 509.213 | 477.603 à 489.563 | 494.104 à 510.528 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 68.292 à 78.022 | 78.928 à 107.185 | 77.415 à 78.188 | 78.960 à 111.942 |
| formulaire pour une affaire déjà stockée | 300 | 0.428 à 0.440 | 0.766 à 0.799 | 0.418 à 0.441 | 0.760 à 0.765 |

- **Les médianes de chaque ligne chevauchent celles de la 0.1.35 sauf une,** qui est plus basse avec
  la 0.1.36 : la requête après une modification de 7 lignes, 6.114 à 6.263 ms à côté de 6.289 à
  6.325 ms. Le formulaire qui stocke une affaire est revenu à 77.415 à 78.188 ms.
- **Des onze programmes d'exemple, deux se trouvent hors des plages,** avec les mêmes pas :
  `collections.rs` est plus haut avec la 0.1.36, 1.062 à 1.080 ms à côté de 1.034 à 1.040 ms, et
  `waiting.rs` plus bas, 0.226 à 0.236 ms à côté de 0.240 à 0.275 ms. Les requêtes qui ne font
  qu'interpréter bougent de quelques pour cent d'une compilation à l'autre (M5 de l'inventaire).
- **Le premier démarrage avec un dossier de cache vide** prend 14.87 à 14.91 s avec la 0.1.36 et
  14.87 à 15.00 s avec la 0.1.35, trois démarrages chacun à tour de rôle.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.2 à 35.4 ms en médiane
  avec un client et 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et 97.6 à
  100.9 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client, le
  processus d'analyse tient 62.3 à 63.5 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 133.9 MiB
  avec la 0.1.36 et 134.2 MiB avec la 0.1.35.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.36 et 20,000 avec la 0.1.35 : après 20,000 les processus d'analyse tiennent 317.7 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.35 tient 319.3 MiB, et 339.5 MiB après 100,000.
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 20.9 à 21.1 ms en médiane ; les deux processus d'une session tiennent 147.4 à 147.9
  MiB après 200 enregistrements.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  406 à 422 ms, les démarrages suivants en 111 à 117 ms ; la requête après une modification de la
  page prend 6.84 à 6.91 ms en médiane, après une modification de `Cargo.toml` 120.4 à 121.7 ms.

## 0.1.35

Mesuré le 2026-12-23 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.34.
Ce qui a changé : la commande `cache`, un verrou `in-use` que tient chaque processus de serveur et
d'analyse, une ligne sur les bibliothèques des autres versions après l'adresse, et une seconde
analyse quand la bibliothèque n'est plus là. **Ce n'est pas la mesure complète de la version.** La
vérification quotidienne que le système fait de ses fichiers (`aide`) a tourné à partir de 03:33
pendant des heures en chargeant le disque, si bien que les phases de `measure.py` n'ont pas tourné
sur le code du tag. Ce qui figure ici, comme l'a décidé le coordinateur :

- la phase `benchmarks` et `crates` de `measure.py` contre la 0.1.34 telle qu'installée depuis
  crates.io, de 02:57 à 03:23, avant `aide`, sur la compilation de `6dbfb71` ; le chemin d'une
  requête n'a pas changé depuis, le démarrage si
  (`research/2026-12-23-0.1.35/measurement-6dbfb71/`) ;
- le démarrage, mesuré à tour de rôle avec la 0.1.34 sur le code du tag, 60 démarrages chacun,
  pendant que `aide` tournait (`research/2026-12-23-0.1.35/start/`).

La mesure complète, prise le soir du même jour, est la dernière partie de cette section.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo ; binaire de 2,795,872 octets sur le code du tag |
| Comparé avec | `rusterpret` 0.1.34 tel qu'installé depuis crates.io, 2,718,136 octets |
| Charge | dans la phase `benchmarks`, les 17 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, d'autres processus ont utilisé 0.10 à 0.12 processeur pendant une exécution ; les démarrages à tour de rôle ont tourné sous une charge de 2.3 à 2.4 pendant que `aide` tournait, la même pour les deux programmes |

### Requêtes dans la 0.1.35

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, sur `6dbfb71` ; la
médiane et le p95 les plus bas et les plus hauts des trois exécutions, en millisecondes. La ligne du
démarrage est laissée de côté ici, voir plus bas.

| Mesure | Échantillons | Médiane 0.1.34 | 0.1.34 p95 | Médiane 0.1.35 | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| première requête d'un processus neuf | 20 | 35.317 à 36.434 | 37.439 à 53.234 | 35.808 à 36.207 | 43.733 à 50.666 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.167 à 0.169 | 0.204 à 0.241 | 0.148 à 0.188 | 0.167 à 0.224 |
| requête après une modification, 7 lignes | 300 | 6.183 à 6.185 | 8.484 à 9.045 | 6.153 à 6.192 | 6.838 à 8.687 |
| requête après une modification, 59 lignes | 300 | 7.787 à 7.900 | 10.408 à 10.742 | 7.806 à 7.922 | 8.264 à 10.991 |
| requête après une modification, erreur de type | 300 | 10.413 à 10.612 | 11.019 à 14.625 | 10.596 à 10.651 | 11.016 à 14.749 |
| requête après une modification, 196 lignes | 300 | 35.316 à 35.776 | 44.566 à 49.141 | 35.805 à 37.762 | 49.237 à 50.450 |
| requête après une modification d'un module, 101 lignes | 300 | 24.507 à 24.934 | 33.022 à 34.286 | 24.543 à 24.754 | 32.877 à 34.390 |
| requête fib(27) interprétée | 30 | 31.895 à 32.140 | 33.120 à 33.788 | 31.094 à 31.774 | 32.634 à 42.595 |
| requête arrêtée par la limite de pas | 10 | 469.032 à 486.033 | 495.650 à 502.575 | 477.896 à 485.999 | 486.603 à 497.005 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 77.869 à 78.055 | 78.989 à 79.093 | 77.629 à 78.074 | 78.998 à 79.034 |
| formulaire pour une affaire déjà stockée | 300 | 0.436 à 0.456 | 0.759 à 0.778 | 0.407 à 0.432 | 0.587 à 0.766 |

- **Les médianes se recouvrent avec la 0.1.34 dans chaque ligne sauf trois.** Plus haute avec la
  0.1.35 : la requête après une modification du programme de 196 lignes, 35.805 à 37.762 ms à côté
  de 35.316 à 35.776 ms, la médiane la plus basse 0.03 ms au-dessus de la plus haute de la 0.1.34,
  et son p95 avec 49.237 à 50.450 à côté de 44.566 à 49.141 ms. Plus basses : la requête fib(27)
  interprétée, 31.094 à 31.774 à côté de 31.895 à 32.140 ms, et le formulaire pour une affaire déjà
  stockée, 0.407 à 0.432 à côté de 0.436 à 0.456 ms. Rien n'a changé sur ces chemins ; les lignes ne
  sont pas cernées davantage ici.
- **Les onze programmes d'exemple** font les mêmes pas, et chaque médiane se recouvre.
- **La phase `crates` :** la requête après une modification de la page prend 6.86 à 6.97 ms en
  médiane, après une modification de `Cargo.toml` 115.5 à 116.9 ms, une requête inchangée 0.43 à
  0.51 ms.

### Le démarrage dans la 0.1.35

Le temps entre le démarrage du processus et l'affichage de l'adresse, 60 démarrages de chaque
programme à tour de rôle sur la même page, en millisecondes, sur le code du tag :

| Dossier de cache | Médiane / p95 / plus bas 0.1.34 | Médiane / p95 / plus bas 0.1.35 |
| --- | --- | --- |
| utilisé : cette version et la 0.1.34 avec les dépendances de nombreux projets | 7.59 / 8.30 / 6.23 | 7.61 / 8.39 / 6.48 |
| un dossier d'une autre version | 7.63 / 8.27 / 6.41 | 7.61 / 8.17 / 6.76 |
| chaque version seule | 7.49 / 8.22 / 6.87 | 7.51 / 8.25 / 6.87 |

- **Le démarrage est aussi rapide qu'avec la 0.1.34.** Avec la ligne sur les autres versions avant
  l'adresse, il ne l'était pas : 8.68 / 9.20 / 7.77 ms dans le dossier de cache utilisé et 8.04 /
  8.59 / 7.23 ms seule, et en additionnant les dossiers entiers des autres versions, 1,002 à 1,005
  ms dans la phase `benchmarks`. Le port est ouvert aussi tôt dans tous les cas, 7.54 à 7.64 ms en
  médiane.

### La mesure complète de la 0.1.35, ajoutée le 2026-12-23

Mesuré dans la fenêtre du soir du 2026-12-23, de 21:57 à 23:52, sur la machine calme, après la
mesure de la 0.1.36 : les 36 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus
longue après 110 s, et d'autres processus ont utilisé 0.02 à 0.45 processeur pendant une exécution ;
une exécution de `endurance` a été répétée pour cette raison. Chaque phase de `measure.py` a tourné
contre la 0.1.34 telle qu'installée depuis crates.io, sur la compilation release du code du tag, un
binaire de 2,795,872 octets (`research/2026-12-23-0.1.35/measurement-full/`). La première passe
s'est terminée dans la phase `older_written`, quand le processus d'analyse de la 0.1.34 a déposé un
dossier dans le dossier de cache en cours de suppression, ce que la 0.1.35 ne fait plus ; ses trois
exécutions du benchmark et de `written` ont été gardées et les autres phases ont tourné de nouveau.
La médiane et le p95 les plus bas et les plus hauts de trois exécutions à tour de rôle, en
millisecondes.

| Mesure | Échantillons | Médiane 0.1.34 | 0.1.34 p95 | Médiane 0.1.35 | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.057 à 7.277 | 8.249 à 10.807 | 7.061 à 7.172 | 8.096 à 10.197 |
| première requête d'un processus neuf | 20 | 35.558 à 36.049 | 47.246 à 48.381 | 35.965 à 43.713 | 49.696 à 58.220 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.150 à 0.198 | 0.196 à 0.233 | 0.168 à 0.200 | 0.224 à 0.246 |
| requête après une modification, 7 lignes | 300 | 6.205 à 6.266 | 8.824 à 9.521 | 6.145 à 6.283 | 6.682 à 8.773 |
| requête après une modification, 59 lignes | 300 | 7.791 à 7.998 | 9.936 à 11.646 | 7.785 à 7.955 | 8.665 à 10.726 |
| requête après une modification, erreur de type | 300 | 10.299 à 10.606 | 11.571 à 15.582 | 10.260 à 10.438 | 10.986 à 12.047 |
| requête après une modification, 196 lignes | 300 | 35.338 à 35.862 | 43.377 à 48.786 | 35.520 à 35.708 | 45.043 à 48.296 |
| requête après une modification d'un module, 101 lignes | 300 | 24.635 à 24.770 | 33.181 à 33.791 | 24.739 à 24.909 | 33.610 à 33.969 |
| requête fib(27) interprétée | 30 | 31.370 à 32.299 | 32.837 à 39.577 | 30.454 à 31.091 | 31.465 à 32.505 |
| requête arrêtée par la limite de pas | 10 | 485.772 à 490.188 | 491.559 à 503.514 | 466.326 à 474.515 | 478.916 à 482.372 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.625 à 78.070 | 78.890 à 78.958 | 67.818 à 78.058 | 78.942 à 79.025 |
| formulaire pour une affaire déjà stockée | 300 | 0.408 à 0.440 | 0.557 à 0.765 | 0.399 à 0.436 | 0.713 à 0.771 |

- **Les médianes de chaque ligne chevauchent celles de la 0.1.34 sauf deux,** toutes deux plus
  basses avec la 0.1.35 : fib(27) avec 30.454 à 31.091 ms à côté de 31.370 à 32.299 ms, et la
  requête arrêtée par la limite de pas avec 466.326 à 474.515 ms à côté de 485.772 à 490.188 ms. La
  requête après une modification de 196 lignes, qui se trouvait plus haut dans la mesure avant le
  tag, chevauche : 35.520 à 35.708 ms à côté de 35.338 à 35.862 ms.
- **Des onze programmes d'exemple, deux se trouvent hors des plages,** tous deux plus bas avec la
  0.1.35 et avec les mêmes pas : `numbers.rs` avec 0.441 à 0.449 ms à côté de 0.451 à 0.459 ms, et
  `collections.rs` avec 0.998 à 1.006 ms à côté de 1.030 à 1.064 ms (M5 de l'inventaire).
- **Le premier démarrage avec un dossier de cache vide** prend 14.58 à 14.95 s avec la 0.1.35 et
  14.50 à 14.74 s avec la 0.1.34, trois démarrages chacun à tour de rôle.
- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.3 à 35.6 ms en médiane
  avec un client et 35.6 à 35.7 ms avec quatre clients sur quatre pages sur une machine au repos, et
  98.0 à 101.3 ms pendant que chaque processeur est occupé.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 136.0 MiB
  avec la 0.1.35 et 134.3 MiB avec la 0.1.34.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.35 et 20,000 avec la 0.1.34 : après 20,000 les processus d'analyse tiennent 327.5 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.34 tient 317.1 MiB, et 361.8 MiB après 100,000. Dans cette
  exécution, deux des quatre processus d'analyse de la 0.1.35 tenaient environ 20 MiB de plus que
  les autres ; dans l'exécution de la 0.1.36, un seul, après 88,000 préparations (M1 de
  l'inventaire).
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 20.8 à 21.0 ms en médiane.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  411 à 451 ms, les démarrages suivants en 109 à 110 ms ; la requête après une modification de la
  page prend 6.80 à 6.96 ms en médiane, après une modification de `Cargo.toml` 116.2 à 117.0 ms.

## 0.1.34

Mesuré le 2026-12-22 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.33.
Ce qui a changé : derrière l'interface, la session d'une page associe `/<placeholder>` à
`<placeholder>`, et un argument qui n'est pas de l'UTF-8 est refusé au démarrage ; ni l'un ni
l'autre ne se trouve sur le chemin d'une requête sans l'interface. Les phases `benchmarks` et
`crates` de `measure.py` ont tourné contre la 0.1.33 telle qu'installée depuis crates.io, de 23:02 à
23:19, sur la compilation de `5571a8c`, dont le programme est celui du candidat. Deux programmes se
trouvaient en dehors ; trois programmes puis six, tous compilés de la même façon, ont ensuite été
comparés à tour de rôle (`research/2026-12-22-0.1.34/three-arms/`).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,717,992 octets, la compilation du commit `5571a8c` |
| Comparé avec | `rusterpret` 0.1.33 tel qu'installé depuis crates.io, 2,713,144 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 9 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 75 s ; d'autres processus ont utilisé 0.10 à 0.12 processeur pendant une exécution du benchmark et 0.01 à 0.03 pendant une de `crates`, et aucune exécution n'a été répétée |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

### Requêtes dans la 0.1.34

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.33 | 0.1.33 p95 | Médiane 0.1.34 | 0.1.34 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.964 à 7.032 | 8.269 à 10.328 | 6.989 à 7.089 | 8.249 à 10.111 |
| première requête d'un processus neuf | 20 | 34.948 à 36.442 | 51.165 à 52.440 | 35.162 à 36.531 | 48.529 à 52.470 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.167 à 0.184 | 0.219 à 0.227 | 0.147 à 0.167 | 0.189 à 0.225 |
| requête après une modification, 7 lignes | 300 | 6.205 à 6.310 | 7.075 à 7.913 | 6.196 à 6.218 | 6.802 à 9.026 |
| requête après une modification, 59 lignes | 300 | 7.885 à 8.011 | 8.862 à 10.640 | 7.870 à 8.004 | 10.676 à 11.305 |
| requête après une modification, erreur de type | 300 | 10.411 à 10.445 | 11.435 à 15.476 | 10.329 à 10.463 | 11.123 à 15.016 |
| requête après une modification, 196 lignes | 300 | 35.219 à 35.470 | 44.595 à 46.087 | 35.244 à 35.757 | 40.631 à 48.344 |
| requête après une modification d'un module, 101 lignes | 300 | 24.460 à 24.876 | 33.341 à 35.091 | 24.607 à 24.947 | 28.556 à 34.323 |
| requête fib(27) interprétée | 30 | 30.618 à 30.803 | 31.885 à 34.906 | 30.758 à 32.084 | 32.114 à 36.194 |
| requête arrêtée par la limite de pas | 10 | 470.065 à 480.351 | 485.464 à 506.744 | 475.533 à 499.927 | 481.583 à 511.830 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 77.321 à 78.069 | 78.875 à 79.026 | 77.950 à 78.060 | 78.940 à 79.205 |
| formulaire pour une affaire déjà stockée | 300 | 0.410 à 0.438 | 0.511 à 0.771 | 0.417 à 0.429 | 0.743 à 0.761 |

- **Les médianes de chaque ligne chevauchent celles de la 0.1.33,** et la requête sur une version
  réutilisée est plus basse avec la 0.1.34, à la valeur qu'elles partagent près : 0.147 à 0.167 ms à
  côté de 0.167 à 0.184 ms. Un p95 se trouve en dehors : la requête après une modification de 59
  lignes, 10.676 à 11.305 ms à côté de 8.862 à 10.640 ms, avec la même médiane.
- **Des onze programmes d'exemple, deux se trouvent en dehors,** tous deux plus hauts avec la 0.1.34
  : `collections.rs` avec 1.043 à 1.052 ms à côté de 0.997 à 1.027 ms, et `integers.rs` avec 8.544 à
  9.272 ms à côté de 8.425 à 8.452 ms en médiane. Les pas sont les mêmes.
- **Cela suit la compilation, pas le code.** Six programmes compilés de la même façon, 300 requêtes
  inchangées par page et par programme, six tours à tour de rôle sous une charge inférieure à 0.9 :
  `integers.rs` prend 8.429 à 8.863 ms avec la 0.1.33 telle qu'installée, 8.325 à 9.113 ms avec la
  0.1.33 compilée depuis son tag, 8.532 à 9.122 ms avec le code de la 0.1.33 et seulement le numéro
  0.1.34, 8.620 à 9.124 ms avec la 0.1.34 sans le changement des arguments, 8.337 à 8.437 ms avec la
  0.1.34 sans le changement derrière l'interface, et 8.515 à 8.666 ms avec la 0.1.34. Le code de la
  0.1.33 sous un autre numéro se place là où se place la 0.1.34, et la 0.1.34 sans son changement
  derrière l'interface se place là où commence la 0.1.33 compilée depuis son tag. C'est le point
  ouvert M5 de l'inventaire : les requêtes qui ne font qu'interpréter bougent de quelques pour cent
  d'une compilation à l'autre.

### Une page d'un projet dans la 0.1.34

- **La phase `crates`, trois exécutions :** la requête après une modification de la page prend 6.89
  à 6.99 ms en médiane, après une modification de `Cargo.toml` 115.8 à 117.8 ms ; les démarrages
  suivants préparent les dépendances en 109 à 119 ms, une requête inchangée prend 0.43 à 0.49 ms.

## 0.1.33

Mesuré le 2026-12-22 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.32.
Ce qui a changé : une page qui est le fichier d'une cible de son paquet est compilée sous le nom que
cargo donne à cette cible. Les phases `benchmarks` et `crates` de `measure.py` ont tourné contre la
0.1.32 telle qu'installée depuis crates.io, de 20:36 à 20:53, sur le programme qui est publié ; les
autres phases n'ont pas tourné, parce que rien de ce qu'elles mesurent n'a changé. Avant cela, le
coût du nom a été mesuré sur une page d'un projet, à tour de rôle avec la 0.1.32
(`research/2026-12-22-0.1.33/cost/`).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,712,920 octets, la compilation du commit `8c51c10`, le programme qui est publié |
| Comparé avec | `rusterpret` 0.1.32 tel qu'installé depuis crates.io, 2,694,128 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 9 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 130 s ; d'autres processus ont utilisé 0.03 à 0.05 processeur pendant une exécution retenue, et aucune exécution n'a été répétée |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

### Requêtes dans la 0.1.33

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes. Ces pages sont des fichiers isolés et gardent le nom
`rusterpret_source`.

| Mesure | Échantillons | Médiane 0.1.32 | 0.1.32 p95 | Médiane 0.1.33 | 0.1.33 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.936 à 7.001 | 8.088 à 11.212 | 6.957 à 7.705 | 7.672 à 10.816 |
| première requête d'un processus neuf | 20 | 34.807 à 37.783 | 48.995 à 51.218 | 35.024 à 36.822 | 48.317 à 53.183 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.164 à 0.206 | 0.228 à 0.246 | 0.161 à 0.203 | 0.224 à 0.234 |
| requête après une modification, 7 lignes | 300 | 6.194 à 6.257 | 7.999 à 9.430 | 6.160 à 6.319 | 8.585 à 8.933 |
| requête après une modification, 59 lignes | 300 | 7.915 à 8.064 | 9.574 à 11.746 | 7.949 à 8.044 | 9.071 à 11.170 |
| requête après une modification, erreur de type | 300 | 10.455 à 10.575 | 11.397 à 14.329 | 10.461 à 10.616 | 12.310 à 15.621 |
| requête après une modification, 196 lignes | 300 | 35.547 à 35.754 | 44.571 à 47.546 | 35.334 à 35.797 | 44.283 à 45.227 |
| requête après une modification d'un module, 101 lignes | 300 | 24.892 à 25.008 | 34.189 à 35.367 | 24.890 à 25.070 | 33.218 à 34.461 |
| requête fib(27) interprétée | 30 | 31.060 à 33.169 | 32.533 à 34.644 | 31.532 à 31.918 | 32.353 à 33.194 |
| requête arrêtée par la limite de pas | 10 | 476.036 à 501.862 | 489.463 à 511.486 | 482.320 à 490.384 | 489.696 à 495.885 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.744 à 78.030 | 78.995 à 79.045 | 67.700 à 77.731 | 79.007 à 79.081 |
| formulaire pour une affaire déjà stockée | 300 | 0.412 à 0.434 | 0.701 à 0.762 | 0.404 à 0.436 | 0.568 à 0.766 |

- **Chaque ligne chevauche la 0.1.32.** Les onze programmes d'exemple prennent le même nombre de pas
  dans les deux, sauf `system.rs`, dont le nombre varie d'une exécution à l'autre avec les deux.

### Une page d'un projet qui a un nom à elle dans la 0.1.33

- **La phase `crates`, trois exécutions,** un projet avec `strsim` dont la page est sa bibliothèque
  et porte le nom `crate_page` depuis cette version : la requête après une modification de la page
  prend 6.92 à 7.01 ms en médiane, après une modification de `Cargo.toml` 116.3 à 117.7 ms ; les
  démarrages suivants préparent les dépendances en 109 ms.
- **Le coût du nom,** une page d'un projet avec des types génériques de la bibliothèque, trois
  programmes à tour de rôle, six tours, les dossiers des pages tournant entre eux : la 0.1.32 telle
  qu'installée, la 0.1.32 compilée sur cette machine depuis son tag, et la 0.1.33. La requête après
  une modification prend 24.812 à 25.510 ms, 24.660 à 25.827 ms et 24.645 à 26.068 ms en médiane,
  qui se chevauchent. La première requête après un démarrage prend 59.189 à 61.587 ms, 58.173 à
  61.699 ms et 62.751 à 63.607 ms : 2 à 4 ms de plus, une fois, parce que 104 fonctions de la
  bibliothèque au lieu de 61 sont traduites. Deux passages antérieurs avec un dossier à lui pour
  chaque programme ont donné la modification 1.5 ms plus basse puis 1.2 ms plus haute avec la 0.1.33
  ; cela suivait le dossier.

## 0.1.32

Mesuré le 2026-12-22 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.31.
Ce qui a changé : la façon dont un démarrage et une requête attendent la préparation de la
bibliothèque standard ; une requête à un serveur dont la bibliothèque est préparée exécute le même
code, à un regard de plus sur l'état de la bibliothèque près. Les phases `benchmarks`, `starts` et
`pause` de `measure.py` ont tourné contre la 0.1.31 telle qu'installée depuis crates.io, de 16:54 à
17:17, sur le programme qui est publié ; les autres phases n'ont pas tourné, parce que rien de ce
qu'elles mesurent n'a changé. Ensuite, un démarrage à froid et la première requête ont été mesurés à
tour de rôle avec la 0.1.31, ainsi que la première requête après un démarrage sans la bibliothèque
(`research/2026-12-22-0.1.32/`).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,694,152 octets, la compilation du commit `d2a08c3`, le programme qui est publié |
| Comparé avec | `rusterpret` 0.1.31 tel qu'installé depuis crates.io, 2,684,312 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 14 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 75 s ; d'autres processus ont utilisé 0.11 à 0.19 processeur pendant une exécution retenue (une exécution qui a vu 1.44 a été répétée) |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Une première exécution de ces phases à partir de 16:14 a été écartée : la revue a compilé et testé
sur la machine pendant ce temps.

### Requêtes dans la 0.1.32

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.31 | 0.1.31 p95 | Médiane 0.1.32 | 0.1.32 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.066 à 7.523 | 7.541 à 10.254 | 6.933 à 7.046 | 7.868 à 8.059 |
| première requête d'un processus neuf | 20 | 36.085 à 48.341 | 50.483 à 59.702 | 34.479 à 40.201 | 44.145 à 51.458 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.169 à 0.205 | 0.237 à 0.257 | 0.189 à 0.207 | 0.244 à 0.255 |
| requête après une modification, 7 lignes | 300 | 6.154 à 6.252 | 8.403 à 9.638 | 6.192 à 6.276 | 8.466 à 9.327 |
| requête après une modification, 59 lignes | 300 | 7.829 à 7.954 | 8.736 à 10.011 | 7.840 à 7.943 | 8.701 à 9.038 |
| requête après une modification, erreur de type | 300 | 10.299 à 10.555 | 10.888 à 13.461 | 10.506 à 10.663 | 11.499 à 12.322 |
| requête après une modification, 196 lignes | 300 | 35.271 à 35.917 | 46.475 à 49.359 | 35.940 à 36.650 | 48.490 à 49.994 |
| requête après une modification d'un module, 101 lignes | 300 | 24.822 à 25.034 | 33.782 à 35.144 | 24.504 à 24.817 | 28.492 à 35.079 |
| requête fib(27) interprétée | 30 | 30.900 à 31.813 | 32.257 à 33.051 | 30.687 à 30.931 | 31.791 à 41.035 |
| requête arrêtée par la limite de pas | 10 | 473.261 à 490.688 | 485.665 à 500.624 | 470.691 à 481.656 | 487.708 à 491.964 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.111 à 77.522 | 79.033 à 100.813 | 67.188 à 68.250 | 78.952 à 112.097 |
| formulaire pour une affaire déjà stockée | 300 | 0.428 à 0.444 | 0.730 à 0.769 | 0.414 à 0.437 | 0.500 à 0.765 |

- **Chaque ligne se chevauche ou se trouve plus bas avec la 0.1.32, sauf une :** la requête après
  une modification de 196 lignes se trouvait de 0.02 à 1.38 ms plus haut, 35.940 à 36.650 ms à côté
  de 35.271 à 35.917 ms. Regardé une fois de plus, trois programmes à tour de rôle sur cette seule
  ligne, cinq tours de 300 modifications chacun, l'ordre changé à chaque tour
  (`research/2026-12-22-0.1.32/three-arms/`) : la 0.1.31 telle qu'installée, la 0.1.31 compilée sur
  cette machine depuis son tag, et la 0.1.32 ont donné des médianes de 32.860 à 34.925 ms, 32.684 à
  34.450 ms et 32.552 à 34.239 ms. Elles se chevauchent ; c'est la dispersion entre les exécutions.
- Les onze programmes d'exemple prennent le même nombre de pas dans les deux, sauf `system.rs`, dont
  le nombre varie d'une exécution à l'autre avec les deux.

### Démarrages dans la 0.1.32

- **Le premier démarrage avec un dossier du cache vide,** avec la préparation de la bibliothèque
  standard, a pris 14.58 à 14.95 s avec la 0.1.32 et 14.32 à 14.81 s avec la 0.1.31 dans la phase
  `starts`, et 14.736 à 14.785 s à côté de 14.923 à 15.054 s mesuré ensuite à tour de rôle
  (`research/2026-12-22-0.1.32/cold/`). La première requête qui le suit a pris 116.9 à 124.4 ms avec
  la 0.1.32 et 117.2 à 121.1 ms avec la 0.1.31. Le démarrage avant l'adresse est le même code dans
  les deux.
- **Une requête qui prépare la bibliothèque après un démarrage sans elle,** nouvelle dans la
  0.1.32 : un démarrage qui trouve le verrou tenu par un autre processus plus longtemps que
  `--cargo-limit 30` ouvre son port après 30.011 à 30.049 s ; une fois le verrou rendu, la première
  requête lance la préparation en arrière-plan et reçoit sa réponse après 14.807 à 15.124 s, le
  temps d'une préparation, et la requête suivante après 0.454 à 0.505 ms. Trois exécutions isolées.
- **La pause avant la première requête** est comme avec la 0.1.31 : 34.6 ms en médiane sans pause et
  25.2 à 25.5 ms après 0.2 à 1 seconde, à côté de 35.4 et 25.3 à 26.0 ms.

## 0.1.31

Mesuré le 2026-12-22 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.30.
Ce qui a changé : derrière l'interface, plus aucun texte d'une réponse n'est fouillé ni remplacé ;
aucune ligne de l'interpréteur ni de la préparation d'une page n'a changé. Chaque phase de
`measure.py` a tourné, contre la 0.1.30 telle qu'installée depuis crates.io, de 12:44 à 14:27 ;
`install` n'a pas tourné, parce que ni l'installeur ni la toolchain n'ont changé.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,684,368 octets, la compilation du commit `bdb1562`, le programme qui est publié |
| Comparé avec | `rusterpret` 0.1.30 tel qu'installé depuis crates.io, 2,686,800 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 35 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 130 s ; d'autres processus ont utilisé 0.07 à 0.20 processeur pendant une exécution retenue (trois exécutions ont été répétées) |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Les phases ont tourné sur un arbre de travail à elles dans lequel rien n'a été édité, et tant
qu'elles tournaient le développeur n'a rien compilé ni testé. La sortie brute et le rapport sont
dans `research/2026-12-22-0.1.31/measurement/`.

### Requêtes dans la 0.1.31

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.30 | 0.1.30 p95 | Médiane 0.1.31 | 0.1.31 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.764 à 7.097 | 8.405 à 10.537 | 7.118 à 7.405 | 8.010 à 11.079 |
| première requête d'un processus neuf | 20 | 34.671 à 37.335 | 41.169 à 58.245 | 36.426 à 42.127 | 50.427 à 51.618 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.159 à 0.197 | 0.189 à 0.230 | 0.171 à 0.207 | 0.219 à 0.233 |
| requête après une modification, 7 lignes | 300 | 6.205 à 6.283 | 8.456 à 8.964 | 6.181 à 6.295 | 8.761 à 25.585 |
| requête après une modification, 59 lignes | 300 | 7.824 à 8.057 | 11.215 à 11.939 | 7.892 à 7.958 | 9.014 à 11.991 |
| requête après une modification, erreur de type | 300 | 10.434 à 10.583 | 14.819 à 27.453 | 10.399 à 10.595 | 12.804 à 16.100 |
| requête après une modification, 196 lignes | 300 | 35.550 à 36.546 | 45.105 à 52.464 | 35.360 à 36.137 | 46.021 à 48.693 |
| requête après une modification d'un module, 101 lignes | 300 | 24.625 à 24.824 | 33.432 à 34.222 | 24.790 à 25.086 | 32.784 à 35.233 |
| requête fib(27) interprétée | 30 | 30.593 à 31.087 | 32.379 à 43.819 | 31.341 à 31.717 | 32.417 à 42.063 |
| requête arrêtée par la limite de pas | 10 | 472.433 à 474.635 | 478.384 à 492.987 | 478.006 à 485.586 | 490.520 à 492.748 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.078 à 67.362 | 78.308 à 97.760 | 67.060 à 67.549 | 78.810 à 111.586 |
| formulaire pour une affaire déjà stockée | 300 | 0.417 à 0.432 | 0.489 à 0.763 | 0.390 à 0.425 | 0.511 à 0.749 |

- **La requête après une modification est aussi rapide qu'avec la 0.1.30 :** les plages des trois
  exécutions se chevauchent dans les cinq lignes d'une modification. Les onze programmes d'exemple
  prennent le même nombre de pas avec les deux, sauf `system.rs`, dont le nombre varie d'une
  exécution à l'autre avec les deux.
- **Trois lignes se trouvent plus haut avec la 0.1.31 et hors des plages :** le démarrage du
  processus de 0.02 à 0.64 ms, fib(27) de 0.25 à 1.12 ms et la requête arrêtée par la limite de pas
  de 3 à 13 ms. La 0.1.31 ne change aucune ligne qu'un démarrage ou l'interpréteur exécute. Regardé
  une fois de plus, trois programmes à tour de rôle, six tours, l'ordre changé à chaque tour
  (`research/2026-12-22-0.1.31/three-arms/`) : la 0.1.30 telle qu'installée, la 0.1.30 compilée sur
  cette machine depuis son tag, et la 0.1.31. Les médianes du démarrage se trouvent à 6.620 à 7.258
  ms, 6.619 à 7.281 ms et 6.636 à 7.315 ms, celles de fib(27) à 30.578 à 31.560 ms, 31.327 à 32.088
  ms et 31.139 à 31.921 ms. Toutes se chevauchent, et pour fib(27) la 0.1.31 se trouve entre les
  deux compilations de la 0.1.30 : la différence suit la compilation du programme, comme dans les
  mesures de la 0.1.28 et de la 0.1.29, pas le code. Une requête arrêtée par la limite de pas,
  exécutée ensuite de la même manière avec une page à elle, a donné des médianes de 423.000 à
  439.708 ms, 423.369 à 437.587 ms et 429.373 à 437.976 ms, qui se chevauchent elles aussi.
- Dans chaque exécution des deux programmes, une première requête d'un processus neuf a pris environ
  une seconde (1,156 à 1,200 ms avec la 0.1.31), comme dans les versions précédentes.
- La bibliothèque écrite de nouveau a pris 14.21 à 14.91 s avec la 0.1.31 et 14.58 à 14.77 s avec la
  0.1.30.

### Derrière l'interface, et une supposition juste à côté d'une fausse dans la 0.1.31

- **`interface`, trois exécutions :** une écriture et une exécution de 8 lignes par l'API HTTP
  prennent 6.520 à 6.575 ms en médiane, de 196 lignes 34.398 à 34.538 ms (la 0.1.30 dans sa propre
  mesure : 6.436 à 6.657 ms et 33.322 à 34.619 ms) ; une page inchangée de 8 lignes 0.416 à 0.423
  ms. La recherche de chemins dans chaque réponse a disparu et ne se voit dans aucun de ces nombres.
- **Le temps d'une supposition juste à côté d'une fausse** (P9 de l'inventaire, jamais mesuré
  auparavant ; `research/2026-12-22-0.1.31/timing/`) : par `evaluate` derrière l'interface, une page
  avec le chemin supposé dans un `compile_error!` et une page qui nomme un fichier par lui, pour le
  dossier du cache, le cargo home et la toolchain, 1,000 paires chacun à tour de rôle sur une
  machine au repos. Les médianes se trouvent à 4.689 à 5.092 ms, et la médiane de la supposition
  juste diffère de celle de la fausse de -0.021 à +0.013 ms, trois fois sous 0.005 ms, sans
  direction : cinq différences sur six disent que la supposition juste est plus rapide, une dit plus
  lente. Une première exécution de 300 paires sous charge a donné -0.024 à +0.059 ms. Aucune
  différence qu'un programme pourrait lire en quelques milliers de requêtes n'apparaît ; une plus
  petite n'est pas exclue par là.

### Endurance, le playground et un projet avec un crate dans la 0.1.31

- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.2 à 35.5 ms en médiane
  avec un client et 35.6 à 35.8 ms avec quatre clients sur quatre pages sur une machine au repos, et
  97.9 à 100.8 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client, le
  processus d'analyse tient 62.2 à 63.5 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes, le processus d'analyse 134.6 MiB
  avec la 0.1.31 et 137.2 MiB avec la 0.1.30.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.31 et 20,000 avec la 0.1.30 : après 20,000 les processus d'analyse tiennent 311.3 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.30 tient 337.6 MiB, et 343.5 MiB après 100,000. Ce que les
  processus tiennent en plus depuis la 0.1.27 est inchangé et pas expliqué (M1 de l'inventaire).
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 21.7 à 22.2 ms en médiane ; les deux processus d'une session tiennent 130.5 à 130.6
  MiB après le premier aperçu.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  381 à 417 ms, les démarrages suivants en 106 à 110 ms ; la requête après une modification de la
  page prend 6.85 à 6.94 ms en médiane, après une modification de `Cargo.toml` 116.2 à 116.6 ms.

## 0.1.30

Mesuré le 2026-12-22 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.29.
Ce qui a changé : le lieu d'une charge lancée dans un crate est lu dans la bibliothèque, ce qui
ajoute deux fonctions de la bibliothèque à la graine, et un élément dans `.ctors` ou `.dtors` est
refusé. Chaque phase de `measure.py` a tourné, contre la 0.1.29 telle qu'installée depuis
crates.io, de 02:44 à 04:26 ; `install` n'a pas tourné, parce que ni l'installeur ni la toolchain
n'ont changé.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,687,080 octets, la compilation du commit `9a0ad0c` ; le programme publié en diffère par le lieu d'une charge lancée là où l'appelant est suivi, qu'aucune requête mesurée ne prend, et par une phrase de la description du schéma de sortie, 2,686,760 octets |
| Comparé avec | `rusterpret` 0.1.29 tel qu'installé depuis crates.io, 2,682,048 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 35 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 145 s ; d'autres processus ont utilisé 0.02 à 0.08 processeur pendant une exécution retenue (une exécution qui a vu 0.65 a été répétée) |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Les phases ont tourné sur un arbre de travail à elles dans lequel rien n'a été édité, et tant
qu'elles tournaient le développeur n'a rien compilé ni testé. La sortie brute et le rapport sont
dans `research/2026-12-22-0.1.30/measurement/`.

### Requêtes dans la 0.1.30

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.29 | 0.1.29 p95 | Médiane 0.1.30 | 0.1.30 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.287 à 7.571 | 8.120 à 11.395 | 6.973 à 7.587 | 8.173 à 10.882 |
| première requête d'un processus neuf | 20 | 35.516 à 42.543 | 51.285 à 57.866 | 35.068 à 42.250 | 48.937 à 50.911 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.145 à 0.171 | 0.181 à 0.227 | 0.147 à 0.171 | 0.190 à 0.220 |
| requête après une modification, 7 lignes | 300 | 6.187 à 6.284 | 7.074 à 8.829 | 6.151 à 6.162 | 6.625 à 8.792 |
| requête après une modification, 59 lignes | 300 | 7.944 à 8.043 | 11.206 à 11.706 | 7.881 à 8.014 | 9.072 à 11.433 |
| requête après une modification, erreur de type | 300 | 10.332 à 10.527 | 11.733 à 13.676 | 10.407 à 10.495 | 11.343 à 14.744 |
| requête après une modification, 196 lignes | 300 | 35.294 à 35.997 | 43.898 à 48.903 | 35.295 à 36.017 | 45.284 à 48.325 |
| requête après une modification d'un module, 101 lignes | 300 | 24.789 à 24.997 | 32.481 à 33.119 | 24.587 à 24.785 | 32.456 à 33.759 |
| requête fib(27) interprétée | 30 | 31.585 à 32.115 | 33.054 à 33.608 | 31.843 à 33.747 | 32.679 à 51.376 |
| requête arrêtée par la limite de pas | 10 | 479.079 à 494.404 | 493.574 à 500.550 | 487.900 à 493.148 | 491.964 à 499.315 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.075 à 67.392 | 78.366 à 104.258 | 67.038 à 67.184 | 78.059 à 78.598 |
| formulaire pour une affaire déjà stockée | 300 | 0.409 à 0.450 | 0.645 à 0.749 | 0.410 à 0.441 | 0.584 à 0.784 |

- **Aucune requête n'est plus lente qu'avec la 0.1.29 :** les plages des trois exécutions se
  chevauchent dans chaque ligne sauf deux, la requête après une modification de 7 lignes et d'un
  module, où la 0.1.30 se trouve 0.03 et 0.004 ms plus bas. Les onze programmes d'exemple prennent le
  même nombre de pas avec les deux, sauf `system.rs`, dont le nombre varie d'une exécution à l'autre
  avec les deux.
- Dans chaque exécution des deux programmes, une première requête d'un processus neuf a pris environ
  une seconde (1,163 à 1,204 ms avec la 0.1.30), comme dans les versions précédentes.
- La bibliothèque écrite de nouveau a pris 14.64 à 14.90 s avec la 0.1.30 et 14.47 à 14.79 s avec
  la 0.1.29.

### Les requêtes sur le code final de la 0.1.30

La mesure ci-dessus a tourné sur `9a0ad0c`, avant la correction de F8, qui a changé deux endroits de
l'interpréteur qui ne s'exécutent qu'après un panic ; ses nombres absolus restent ceux du tableau
ci-dessus. La phase `benchmarks` a tourné deux fois de plus sur le code final (`2415a1f`, le
programme de `dba962d`), à tour de rôle avec la 0.1.29 telle qu'installée, trois exécutions chacune
(`research/2026-12-22-0.1.30/measurement-final/`, `measurement-quiet/`) :

- **Sous charge sur le disque,** de 08:26 à 08:48, pendant que la vérification quotidienne du
  système (`aide`) lisait le disque : la pression sur celui-ci était de 30 à 92 pour cent pour au
  moins un processus (médiane 65), aucune des six attentes d'une charge inférieure à 0.9 ne l'a
  atteinte (1.00 à 1.67), et d'autres processus ont utilisé 0.08 à 0.10 processeur. Ses temps ne
  sont pas des nombres pour ce tableau. Les onze programmes d'exemple prennent le même nombre de pas
  qu'avec la 0.1.29 ; treize lignes sur quatorze se chevauchent ou se trouvent plus bas avec la
  0.1.30, et la requête après une modification de 59 lignes se trouvait plus haut, 7.988 à 8.028 ms
  en médiane à côté de 7.826 à 7.927 ms.
- **Sur une machine au repos,** de 10:22 à 10:37, les six attentes ont toutes atteint leur seuil :
  la même ligne était à 0.003 ms d'écart, 7.933 à 8.051 ms à côté de 7.866 à 7.930 ms ; toutes les
  autres lignes se chevauchent ou se trouvent plus bas avec la 0.1.30 (fib(27) 31.375 à 31.422 ms à
  côté de 32.068 à 32.426 ms). Dans la première exécution au repos, sur `9a0ad0c`, cette ligne était
  dans l'autre sens, 7.881 à 8.014 ms à côté de 7.944 à 8.043 ms.
- **Trois programmes à tour de rôle sur cette seule ligne,** de 10:38 à 10:40 : la 0.1.29 telle
  qu'installée, la compilation de `9a0ad0c` et celle de `dba962d`, cinq tours de 300 modifications
  chacun, l'ordre changé à chaque tour, une page servie comme un seul fichier, à une charge de 1.94
  à 2.10 qui est surtout l'exécution elle-même (`research/2026-12-22-0.1.30/three-arms/`). Les
  médianes des tours se situent à 6.823 à 6.945 ms, 6.856 à 6.894 ms et 6.845 à 6.968 ms, et se
  chevauchent. La requête après une modification de 59 lignes est aussi rapide qu'avec la 0.1.29 ;
  ce que montraient les exécutions précédentes est la dispersion entre les exécutions, environ 0.1
  ms.

### Endurance, l'interface, le playground et un projet avec un crate dans la 0.1.30

- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.3 à 35.7 ms en médiane
  avec un client et 35.6 ms avec quatre clients sur quatre pages sur une machine au repos, et 97.9 à
  102.0 ms pendant que chaque processeur est occupé. Après 5,001 préparations d'un client, le
  processus d'analyse tient 62.3 à 63.6 MiB de mémoire anonyme.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.5 MiB de mémoire anonyme avec les deux programmes. Le processus d'analyse tient 140.5
  MiB avec la 0.1.30 et 170.9 MiB avec la 0.1.29 dans cette exécution, là où la 0.1.29 tenait 134.8
  MiB dans sa propre mesure : ce nombre varie entre des exécutions du même programme de plus que ce
  qui sépare les deux programmes.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.30 et 20,000 avec la 0.1.29 : après 20,000 les processus d'analyse tiennent 339.5 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.29 tient 308.3 MiB, et 361.6 MiB après 100,000 (la 0.1.29 dans sa
  propre mesure : 335.9 et 379.1 MiB). Deux des quatre processus se tiennent à environ 93 MiB et
  deux à 74 MiB ; ce que les processus tiennent en plus depuis la 0.1.27 est inchangé et pas
  expliqué (M1 de l'inventaire).
- **`interface`, trois exécutions :** une écriture et une exécution de 8 lignes par l'API HTTP
  prennent 6.436 à 6.657 ms en médiane, de 196 lignes 33.322 à 34.619 ms ; une page inchangée de 8
  lignes 0.422 à 0.423 ms.
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 22.0 à 22.3 ms en médiane ; les deux processus d'une session tiennent 130.7 à 130.8
  MiB après le premier aperçu.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  376 à 423 ms, les démarrages suivants en 107 à 110 ms ; la requête après une modification de la
  page prend 6.83 à 6.88 ms en médiane, après une modification de `Cargo.toml` 115.3 à 116.7 ms.

### Une table de hachage comme dans le programme natif, mesurée et non retenue

La bibliothèque standard est préparée avec `--cfg miri`, sous lequel `hashbrown` prend son groupe
générique de 8 octets. Une variante qui prépare `hashbrown` sans cette marque
(`research/2026-12-22-0.1.30/hashbrown/`) donne la table du programme natif : un ensemble de 1 à 7
éléments a une capacité de 14 comme en natif là où il en a 7 maintenant, et une map avec un hacheur
fixe est parcourue dans l'ordre natif aussi à partir de 100 entrées. La page de la variante, qui
remplit une `HashMap` et un `HashSet`, a pris avec x = 1,000 17.9 ms avec la variante et 12.3 à 12.6
ms sans, 42 à 45 pour cent de plus, parce que le groupe SSE2 tourne sous forme d'opérations
vectorielles interprétées. Non retenue : Rust ne promet aucune des deux valeurs.

## 0.1.29

Mesuré le 2026-12-21 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.28.
Ce qui a changé : derrière l'interface, l'analyse utilise une seconde bibliothèque préparée dont les
fichiers nomment la toolchain par le substitut, et le chargeur mène ce substitut aux sources de la
bibliothèque ; sans l'interface rien n'a changé. Chaque phase de `measure.py` a tourné, contre la
0.1.28 telle qu'installée depuis crates.io, de 18:56 à 20:41 ; `install` n'a pas tourné, parce que
ni l'installeur ni la toolchain n'ont changé. Avant cela, les coûts de la seconde bibliothèque et la
requête après un enregistrement derrière l'interface ont été mesurés à tour de rôle
(`research/2026-12-21-0.1.29/arms/`).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,679,920 octets, la compilation du commit `388afb0` |
| Comparé avec | `rusterpret` 0.1.28 tel qu'installé depuis crates.io, 2,674,992 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 35 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 120 s ; d'autres processus ont utilisé 0.02 à 0.13 processeur pendant une exécution retenue (une exécution qui a vu 0.87 a été répétée) |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Les phases ont tourné sur un arbre de travail à elles dans lequel rien n'a été édité, et tant
qu'elles tournaient le développeur n'a rien compilé ni testé. La sortie brute et le rapport sont
dans `research/2026-12-21-0.1.29/measurement/`.

### Requêtes dans la 0.1.29

Trois exécutions du benchmark par programme à tour de rôle, sans l'interface, la bibliothèque
retirée du cache de pages avant chaque exécution. La médiane et le p95 les plus bas et les plus
hauts des trois exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.28 | 0.1.28 p95 | Médiane 0.1.29 | 0.1.29 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 7.095 à 7.104 | 8.254 à 11.053 | 6.949 à 7.511 | 7.780 à 11.301 |
| première requête d'un processus neuf | 20 | 35.507 à 36.591 | 51.382 à 55.106 | 35.776 à 48.184 | 46.919 à 57.695 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.176 à 0.208 | 0.233 à 0.253 | 0.163 à 0.189 | 0.219 à 0.260 |
| requête après une modification, 7 lignes | 300 | 6.200 à 6.276 | 7.738 à 9.163 | 6.245 à 6.309 | 7.106 à 9.258 |
| requête après une modification, 59 lignes | 300 | 7.945 à 8.016 | 9.402 à 11.289 | 7.802 à 7.975 | 9.181 à 9.533 |
| requête après une modification, erreur de type | 300 | 10.459 à 10.604 | 11.294 à 14.736 | 10.417 à 10.532 | 12.316 à 21.480 |
| requête après une modification, 196 lignes | 300 | 35.721 à 36.549 | 48.569 à 49.085 | 35.255 à 35.928 | 44.695 à 48.794 |
| requête après une modification d'un module, 101 lignes | 300 | 24.810 à 25.060 | 33.400 à 35.015 | 24.780 à 25.057 | 30.652 à 34.022 |
| requête fib(27) interprétée | 30 | 30.361 à 30.930 | 31.957 à 37.162 | 31.493 à 31.909 | 32.972 à 52.726 |
| requête arrêtée par la limite de pas | 10 | 463.834 à 471.770 | 478.719 à 485.665 | 477.124 à 479.737 | 485.871 à 507.706 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.097 à 67.123 | 78.291 à 78.840 | 67.112 à 67.151 | 78.257 à 100.647 |
| formulaire pour une affaire déjà stockée | 300 | 0.398 à 0.429 | 0.516 à 0.733 | 0.427 à 0.433 | 0.740 à 0.765 |

- **La requête après une modification est aussi rapide qu'avec la 0.1.28 ;** sans l'interface le
  programme prend la même bibliothèque et le même chemin.
- **Deux requêtes qui ne font qu'interpréter sont plus lentes dans cette exécution :** fib(27)
  d'environ 1 ms (31.5 à 31.9 à côté de 30.4 à 30.9 ms) et la requête arrêtée par la limite de pas
  d'environ 10 ms (477.1 à 479.7 à côté de 463.8 à 471.8 ms). La 0.1.29 ne change aucune ligne de
  l'interpréteur ; dans la mesure de la 0.1.28, la requête arrêtée par la limite de pas était plus
  lente pour la 0.1.28 à côté de la 0.1.27 de la même façon, sans changement de l'interpréteur non
  plus, et fib(27) se chevauchait. Cela a été examiné une fois de plus et pas poursuivi : la
  différence suit la compilation du programme, pas le code d'une requête.
- Dans chaque exécution des deux programmes, une première requête d'un processus neuf a pris environ
  une seconde, comme dans les versions précédentes.
- Le premier démarrage avec un dossier de cache vide a pris 14.79 à 14.95 s avec la 0.1.29 et 14.78
  à 15.09 s avec la 0.1.28, trois démarrages chacune à tour de rôle sans l'interface ; 104,914,179
  octets dans le dossier de cache avec les deux. Une compilation release depuis un dossier cible
  propre a pris 14.78 s.

### Les deux bibliothèques préparées dans la 0.1.29

Trois tours à tour de rôle avec la 0.1.28 telle qu'installée (`arms/starts.txt`), chaque démarrage
avec une page de 3 lignes, secondes jusqu'à ce que l'adresse soit affichée, charge de 1.8 à 6.5 :

| Cas | 0.1.28 | 0.1.29 |
| --- | ---: | ---: |
| premier démarrage, sans l'interface | 14.78 à 14.86 | 14.68 à 15.04 |
| premier démarrage, avec l'interface | 14.57 à 14.88 | 14.69 à 14.97 |
| un démarrage dans l'autre voie après le premier | 0.01 | 14.55 à 15.00 |
| un démarrage ultérieur dans l'une ou l'autre voie | 0.01 | 0.01 |
| le dossier de cache après les deux voies | 106,497,245 octets | 211,147,114 octets |
| un démarrage après une mise à jour depuis la 0.1.28, sans l'interface | | 14.19 à 14.84 |
| la même chose, avec l'interface | | 14.29 à 14.90 |

Après une mise à jour depuis la 0.1.28 avec les deux voies utilisées, le dossier de cache contient
317,644,359 octets : le dossier de la 0.1.28 et les deux de la 0.1.29.

### Derrière l'interface dans la 0.1.29

À tour de rôle avec la 0.1.28, avec l'interface, millisecondes, médiane et p95 de toutes les
requêtes réunies (`arms/`) :

| Mesure | Requêtes | 0.1.28 | 0.1.29 |
| --- | ---: | ---: | ---: |
| enregistrement et requête, 8 lignes | 1,800 | 6.070 / 7.080 | 6.079 / 6.808 |
| enregistrement et requête, 190 lignes | 1,800 | 10.236 / 11.197 | 10.268 / 11.173 |
| enregistrement et requête, une erreur de type qui cite une ligne de la bibliothèque | 1,200 | 12.26 à 12.76 en médiane par tour | 12.25 à 12.43 en médiane par tour |
| 24 pages enregistrées à tour de rôle, médiane des blocs | 6,000 | 14.864 / 16.710 | 14.984 / 16.694 |

Les processus d'analyse tiennent la même mémoire, 80.5 à 94.4 MiB à côté de 80.9 à 94.7 MiB anonymes
après 1,000 préparations de 24 pages. Les trois exécutions de `interface` donnent 6.484 à 6.591 ms
en médiane pour une écriture et une exécution par l'API HTTP de 8 lignes.

### Endurance, le playground et un projet avec un crate dans la 0.1.29

- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.4 à 35.6 ms en médiane
  avec un client et avec quatre clients sur quatre pages sur une machine au repos, et 98.4 à 100.8
  ms pendant que chaque processeur est occupé.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.4 MiB de mémoire anonyme, comme la 0.1.28 ; le processus d'analyse 134.8 MiB à côté de
  138.0 MiB.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** 100,000 préparations
  avec la 0.1.29 et 20,000 avec la 0.1.28 : après 20,000 les processus d'analyse tiennent 335.9 MiB
  de mémoire anonyme (le serveur compris, voir la correction du 2026-12-27 dans la 0.1.44) là où la 0.1.28 tient 319.1 MiB, et 379.1 MiB après 100,000, avec trois des
  quatre processus à environ 93 MiB ; la quatrième arène de l'allocateur de la 0.1.27 est toujours
  là.
- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 21.7 à 22.1 ms en médiane ; les deux processus d'une session tiennent 130.6 MiB après
  le premier aperçu.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  375 à 410 ms, les démarrages suivants en 108 à 135 ms ; la requête après une modification de la
  page prend 6.85 à 6.95 ms en médiane, après une modification de `Cargo.toml` 115.8 à 117.8 ms.

### La quatrième arène de l'allocateur, mesurée après la publication de la 0.1.29

Depuis la 0.1.27 les processus d'analyse de quatre clients sur quatre pages tiennent plus de mémoire
qu'avec la 0.1.26. Mesuré le 2026-12-22 de 00:05 à 02:02 (`research/2026-12-22-0.1.30/`) :

- **D'où vient la quatrième arène.** Pour chaque analyse le processus d'analyse démarre trois
  threads : un auxiliaire du jobserver, le thread du compilateur et un deuxième thread de son pool ;
  le thread du compilateur envoie la réponse en avance, et la réponse finale suit quand l'analyse
  est revenue. En deux tours de six minutes, environ 39,000 préparations chacun, aucun processus
  d'analyse de la 0.1.26 n'a pris de quatrième arène de glibc, et cinq sur huit de la 0.1.29 en ont
  pris une, après 4,676 à 31,808 requêtes ; dans trois des cinq, trois threads du compilateur
  vivaient à ce moment, là où une analyse en a deux. Le thread du pool de la dernière analyse était
  encore en vie quand l'analyse suivante a démarré ses threads. Jusqu'à la 0.1.26 le serveur ne
  recevait sa réponse qu'une fois le programme écrit, ce qui laissait à ce thread le temps de se
  terminer.
- **Une variante qui attend ces threads,** au plus 5 ms avant chaque analyse, mesurée en alternance
  avec la 0.1.29 et la 0.1.26, 55,000 préparations chacune, deux tours : aucun processus d'analyse
  n'a pris de quatrième arène, et les quatre tenaient à la fin 323.0 et 287.3 MiB de mémoire anonyme
  là où la 0.1.29 tenait 346.6 et 307.1 MiB et la 0.1.26 259.3 et 269.7 MiB. Une copie avec un
  compteur a attendu avant 211 analyses sur 55,000, 146 µs en médiane et au plus 1.8 ms. La requête
  après un enregistrement était aussi rapide ; quatre clients sans pause sur une page ont pris 0.4
  ms de plus en médiane et 1 ms de plus au p95 dans les deux tours.
- **Non retenue :** avec trois arènes un processus d'analyse tient encore 73 à 82 MiB là où la
  0.1.26 tenait 54 à 71 MiB, donc la quatrième arène n'est qu'une partie de la différence, et la
  variante coûte un peu là où quatre clients partagent une page. Le reste de la différence n'a pas
  été expliqué ; aucune version n'a été publiée pour cela.

## 0.1.28

Mesuré le 2026-12-21 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.27.
Ce qui a changé sur le chemin d'une requête : un processus d'analyse note le hash de chaque crate et
traduit de nouveau une page quand un crate a été compilé de nouveau, et le chargeur lit le type d'un
fichier sur son descripteur et, quand le fichier ne s'ouvre pas, dans ses métadonnées. Chaque phase
de `measure.py` a tourné, contre la 0.1.27 telle qu'installée depuis crates.io, de 15:47 à 17:25 ;
`install` n'a pas tourné, parce que ni l'installeur ni la toolchain n'ont changé. Les mesures de la
mémoire sur 100,000 préparations et de la variante à deux arènes suivent les tables.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,674,800 octets, la compilation du commit `3f7c208`, dont le programme est celui de `d3e909d` avec le numéro 0.1.28 |
| Comparé avec | `rusterpret` 0.1.27 tel qu'installé depuis crates.io, 2,652,520 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | les 34 attentes d'une charge inférieure à 0.9 l'ont toutes atteinte, la plus longue après 115 s ; d'autres processus ont utilisé 0.03 à 0.20 processeur pendant une exécution |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Les phases ont tourné sur un arbre de travail à elles dans lequel rien n'a été édité, et tant
qu'elles tournaient le développeur n'a rien compilé ni testé. La sortie brute et le rapport sont
dans `research/2026-12-21-0.1.28/measurement/`.

### Requêtes dans la 0.1.28

Trois exécutions du benchmark par programme à tour de rôle, la bibliothèque retirée du cache de
pages avant chaque exécution. La médiane et le p95 les plus bas et les plus hauts des trois
exécutions, en millisecondes.

| Mesure | Échantillons | Médiane 0.1.27 | 0.1.27 p95 | Médiane 0.1.28 | 0.1.28 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.967 à 7.429 | 7.990 à 8.927 | 6.956 à 7.319 | 7.965 à 9.970 |
| première requête d'un processus neuf | 20 | 35.257 à 35.670 | 49.913 à 51.976 | 35.445 à 37.257 | 47.426 à 51.407 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.172 à 0.181 | 0.228 à 0.239 | 0.157 à 0.205 | 0.189 à 0.229 |
| requête après une modification, 7 lignes | 300 | 6.109 à 6.205 | 7.167 à 9.090 | 6.110 à 6.256 | 6.903 à 8.486 |
| requête après une modification, 59 lignes | 300 | 7.866 à 8.019 | 8.834 à 10.654 | 7.917 à 8.020 | 10.707 à 10.897 |
| requête après une modification, erreur de type | 300 | 10.397 à 10.583 | 11.804 à 15.274 | 10.440 à 10.544 | 11.425 à 14.598 |
| requête après une modification, 196 lignes | 300 | 35.719 à 35.914 | 46.193 à 48.754 | 35.573 à 35.818 | 45.520 à 48.097 |
| requête après une modification d'un module, 101 lignes | 300 | 24.509 à 24.773 | 29.116 à 33.654 | 24.687 à 24.871 | 32.534 à 33.756 |
| requête fib(27) interprétée | 30 | 30.909 à 31.215 | 32.128 à 32.516 | 30.979 à 31.710 | 32.614 à 32.695 |
| requête arrêtée par la limite de pas | 10 | 468.167 à 477.335 | 475.801 à 517.916 | 477.806 à 484.861 | 490.605 à 493.063 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.064 à 67.088 | 78.125 à 78.167 | 67.050 à 67.079 | 78.030 à 78.300 |
| formulaire pour une affaire déjà stockée | 300 | 0.393 à 0.431 | 0.492 à 0.756 | 0.399 à 0.435 | 0.730 à 0.762 |

- **La requête après une modification est aussi rapide qu'avec la 0.1.27 :** les plages des médianes
  se recouvrent dans chaque ligne d'une modification ; pour le module de 101 lignes la médiane est plus haute de 0.1 à
  0.2 ms (24.687 à 24.871 à côté de 24.509 à 24.773 ms), et pour 59 lignes le p95 est plus haut
  (10.707 à 10.897 à côté de 8.834 à 10.654 ms). La requête arrêtée par la limite de pas a pris
  477.8 à 484.9 ms en médiane à côté de 468.2 à 477.3 ms ; rien de cette version ne touche
  l'interpréteur.
- Dans chaque exécution des deux programmes, une première requête d'un processus neuf a pris environ
  une seconde, comme dans les versions précédentes (la valeur la plus haute, 1,023 à 1,087 ms avec
  la 0.1.28).
- Le premier démarrage avec un dossier de cache vide a pris 14.06 à 14.95 s avec la 0.1.28 et 14.74
  à 14.98 s avec la 0.1.27, trois démarrages chacune à tour de rôle, à une charge de 1.0 à 1.8 ;
  104,914,179 octets dans le dossier de cache avec les deux. Une compilation release depuis un
  dossier cible propre a pris 14.74 s à une charge de 1.0.

### Endurance, de nombreuses pages et la longue exécution dans la 0.1.28

- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.3 à 35.6 ms en médiane
  avec un client et 35.5 à 35.8 ms avec quatre clients sur quatre pages sur une machine au repos, et
  97.9 à 101.0 ms pendant que chaque processeur est occupé.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  à la fin 43.4 MiB de mémoire anonyme, comme la 0.1.27 dans la même exécution ; le processus
  d'analyse 139.3 MiB à côté de 134.7 MiB.
- **La longue exécution de `measure.py`, quatre clients sur quatre pages,** sur 100,000 préparations
  avec la 0.1.28 et 20,000 avec la 0.1.27 : après 20,000 les processus d'analyse tiennent ensemble
  342.9 MiB de mémoire anonyme là où la 0.1.27 tient 355.8 MiB ; sur 100,000 la somme varie entre
  296.5 et 382.5 MiB, avec trois des quatre processus à environ 93 MiB à la fin.
- **La même charge à tour de rôle avec la 0.1.26 et la 0.1.27, 100,000 préparations chacune, deux
  tours** (`research/2026-12-21-0.1.28/long/hundred-thousand.txt`, une page de 196 lignes sur quatre
  pages, la somme de la mémoire anonyme des quatre processus d'analyse, médiane des 50,000
  dernières) :

| Tour | 0.1.26 | 0.1.27 |
| ---: | ---: | ---: |
| 1 | 301.4 MiB | 359.2 MiB |
| 2 | 287.9 MiB | 348.2 MiB |

  La 0.1.27 est plus haute de 19 à 21 pour cent et au plus haut à la fin ; le plateau est plus haut,
  il n'est pas seulement atteint plus tôt. Dans deux ou trois des quatre processus de la 0.1.27,
  l'allocateur de glibc garde une quatrième arène de threads, qu'aucun processus de la 0.1.26 n'a à
  aucun moment. La 0.1.28 ne change rien à cela.

### Le même appel par quatre voies dans la 0.1.28

Trois exécutions de `interface` avec la 0.1.28 seule. La requête après un enregistrement par l'API
HTTP prend 6.170 à 6.258 ms en médiane pour 8 lignes et 35.081 à 35.166 ms pour 196 lignes ; une
requête inchangée par MCP sur l'entrée standard 0.098 à 0.102 ms pour 8 lignes. Les trois exécutions
et les temps de chaque voie sont dans `research/2026-12-21-0.1.28/measurement/`.

### Le playground et un projet avec un crate dans la 0.1.28

- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 22.8 à 23.0 ms en médiane, à côté de 22.7 à 22.9 ms pour la même page depuis `serve` ;
  les deux processus d'une session tiennent 130.8 MiB après le premier aperçu.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en
  393 à 422 ms, les démarrages suivants en 108 à 110 ms ; la requête après une modification de la
  page prend 6.82 à 7.00 ms en médiane, après une modification de `Cargo.toml` 116.2 à 117.1 ms.

### Un crate compilé de nouveau dans la 0.1.28

Le projet de `research/2026-12-21-0.1.28/recompiled/`, un crate d'une source de répertoire dont la
description et le corps changent, cinq démarrages par programme à tour de rôle, la préparation de la
page après le changement telle que le serveur la journalise
(`research/2026-12-21-0.1.28/reset/prepared.txt`) :

| Programme | Première préparation | Après que le crate a été compilé de nouveau | Fonctions de bibliothèque traduites de nouveau |
| --- | ---: | ---: | ---: |
| 0.1.27 | 135 à 143 ms | 18 à 23 ms, avec l'ancien code | 0 |
| 0.1.28 | 133 à 141 ms | 93 à 120 ms | 1,006 |

Le prix de la correction est de 75 à 100 ms une fois, après que cargo a compilé de nouveau un crate :
le processus d'analyse traduit à neuf la graine et la page. Le temps que cargo prend lui-même pour
le crate s'y ajoute, avec les deux programmes.

### La variante à deux arènes, mesurée et non retenue

`MALLOC_ARENA_MAX=2` pour le processus d'analyse, posé par le serveur là où l'opérateur ne l'a pas
posé, mesuré à tour de rôle contre le candidat `d3e909d` de 13:38 à 14:42
(`research/2026-12-21-0.1.28/arena/`). Millisecondes, médiane et p95, toutes les requêtes de tous
les tours réunies :

| Mesure | Requêtes | Candidat | Variante |
| --- | ---: | ---: | ---: |
| enregistrement et requête, 8 lignes, sans pause | 1,800 | 6.066 / 6.983 | 6.266 / 6.989 |
| enregistrement et requête, 190 lignes, sans pause | 1,800 | 10.235 / 10.962 | 10.371 / 11.658 |
| enregistrement et requête, 8 lignes, pause de 0.2 s | 600 | 7.711 / 9.055 | 7.876 / 8.965 |
| enregistrement et requête, 190 lignes, pause de 0.2 s | 600 | 11.710 / 12.549 | 11.751 / 12.800 |
| 24 pages enregistrées à tour de rôle, médiane des blocs | 6,000 | 14.896 / 16.541 | 14.964 / 16.901 |

Avec la variante, chaque processus d'analyse garde une seule arène de threads, et quatre clients sur
quatre pages tiennent 182.1 et 194.1 MiB sur 50,000 préparations là où le candidat tient 320.5 et
295.7 MiB et la 0.1.26 308.4 et 264.9 MiB. Une nouvelle page (13.2 à 14.6 à côté de 14.0 à 15.3 ms)
et la première requête après un démarrage (33.0 à côté de 34.5 à 35.2 ms) ont été plus rapides avec
la variante, une requête inchangée identique. La requête après un enregistrement sans pause a été
plus lente en médiane dans chacun des six tours, de 0.1 à 0.2 ms, et c'est l'étape qu'un développeur
répète ; la variante a été laissée de côté.

## 0.1.27

Mesuré le 2026-12-21 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la
0.1.26. Ce qui a changé : un processus d'analyse répond avant que le compilateur démonte sa session,
le serveur garde les fonctions de bibliothèque de la graine une fois par processus d'analyse, et
l'attente du démontage de la dernière analyse est bornée à une seconde. Chaque phase de
`measure.py` a tourné, contre la 0.1.26 telle qu'installée depuis crates.io, de 04:08 à 06:21 ;
`install` n'a pas tourné, parce que ni l'installeur ni la toolchain n'ont changé. Avant cela, chaque
changement a été mesuré à tour de rôle contre la version d'avant lui avec les scripts de
`research/2026-12-21-0.1.27/`, et ces chiffres suivent les tables de `measure.py`.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,652,456 octets, la compilation du commit `786a9b9`, dont le programme est celui de `3da49fa` |
| Comparé avec | `rusterpret` 0.1.26 tel qu'installé depuis crates.io, 2,610,768 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | sur 35 attentes d'une charge inférieure à 0.9, 7 l'ont atteinte et 28 ont mesuré après 60 s (une après 300 s) à une charge de 1.1 à 3.9 ; d'autres processus ont utilisé 0.05 à 0.38 processeur pendant une exécution. D'environ 04:05 à 05:30 la vérification quotidienne d'AIDE a lu le disque |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Les phases ont tourné sur un arbre de travail à elles dans lequel rien n'a été édité, et tant
qu'elles tournaient le développeur n'a rien compilé ni testé. La limite d'arrière-plan de la session
a mis fin à la passe dans la deuxième exécution de `playground` ; `playground` et `crates` ont
ensuite tourné de nouveau en entier. La sortie brute et le rapport sont dans
`research/2026-12-21-0.1.27/measurement/`.

### Requêtes dans la 0.1.27

Trois exécutions du benchmark par programme à tour de rôle, la bibliothèque retirée du cache de pages
avant chaque exécution. La médiane et le p95 les plus bas et les plus hauts des trois exécutions, en
millisecondes.

| Mesure | Échantillons | Médiane 0.1.26 | 0.1.26 p95 | Médiane 0.1.27 | 0.1.27 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| du démarrage du processus à l'ouverture du port | 20 | 6.925 à 7.208 | 7.519 à 8.069 | 6.966 à 7.364 | 8.395 à 10.255 |
| première requête d'un processus neuf | 20 | 36.594 à 49.597 | 52.487 à 54.824 | 36.341 à 43.904 | 49.786 à 51.099 |
| requête sur une version réutilisée, 7 lignes | 5,000 | 0.172 à 0.198 | 0.215 à 0.239 | 0.145 à 0.172 | 0.180 à 0.231 |
| requête après une modification, 7 lignes | 300 | 6.515 à 6.869 | 7.788 à 9.141 | 6.123 à 6.320 | 7.809 à 9.359 |
| requête après une modification, 59 lignes | 300 | 8.260 à 8.534 | 9.269 à 11.615 | 7.840 à 8.038 | 10.693 à 11.474 |
| requête après une modification, erreur de type | 300 | 10.481 à 10.551 | 11.343 à 16.096 | 10.406 à 10.570 | 11.456 à 12.423 |
| requête après une modification, 196 lignes | 300 | 36.825 à 37.214 | 43.351 à 48.528 | 35.560 à 35.962 | 45.387 à 47.603 |
| requête après une modification d'un module, 101 lignes | 300 | 25.541 à 25.787 | 28.147 à 32.438 | 24.710 à 24.836 | 32.867 à 34.833 |
| requête fib(27) interprétée | 30 | 31.136 à 31.843 | 33.251 à 33.888 | 31.236 à 31.431 | 32.310 à 47.791 |
| requête arrêtée par la limite de pas | 10 | 476.739 à 481.643 | 485.687 à 498.060 | 475.698 à 479.679 | 486.841 à 503.020 |
| formulaire qui stocke une affaire (`sync_all`) | 300 | 67.069 à 67.081 | 77.843 à 78.173 | 67.058 à 167.697 | 78.216 à 201.163 |
| formulaire pour une affaire déjà stockée | 300 | 0.413 à 0.428 | 0.749 à 0.764 | 0.393 à 0.429 | 0.556 à 0.754 |

- **La requête après une modification est plus rapide de 0.4 à 1.3 ms en médiane,** l'étape de la
  réponse en avance : 6.515 à 6.869 ms sont devenus 6.123 à 6.320 ms pour 7 lignes et 36.825 à
  37.214 ms sont devenus 35.560 à 35.962 ms pour 196 lignes. Le p95 est à peu près le même ; pour le
  module de 101 lignes il est plus haut (32.867 à 34.833 à côté de 28.147 à 32.438 ms).
- **Le formulaire qui stocke une affaire** a pris 167.7 ms en médiane dans une exécution de la 0.1.27
  et 67 ms dans les autres ; il attend `sync_all` sur le disque rotatif, et la 0.1.26 a pris 111 à
  134 ms en médiane dans ses exécutions avec la bibliothèque écrite de nouveau (`older_written`),
  pendant qu'AIDE lisait ce disque. Cela n'a pas été examiné davantage : rien de cette version ne
  touche le stockage d'un formulaire.
- Dans chaque exécution des deux programmes, une première requête d'un processus neuf a pris 964 à
  1,034 ms, comme dans les versions précédentes.
- Le premier démarrage avec un dossier de cache vide a pris 14.71 à 15.48 s avec la 0.1.27 et 14.77
  à 15.26 s avec la 0.1.26, trois démarrages chacune à tour de rôle, à une charge de 1.9 à 4.0 ;
  104,914,179 octets dans le dossier de cache avec les deux. Une compilation release depuis un
  dossier cible propre a pris 14.64 s à une charge de 2.7.

### Endurance, de nombreuses pages et la longue exécution dans la 0.1.27

- **`endurance`, trois exécutions :** une préparation de 196 lignes prend 35.3 à 35.7 ms en médiane
  avec un client et 35.6 à 35.8 ms avec quatre clients sur quatre pages sur une machine calme, et
  98.3 à 100.7 ms pendant que chaque processeur est occupé.
- **24 pages, chacune demandée une fois et modifiée deux fois, avec l'interface :** le serveur tient
  43.4 MiB de mémoire anonyme à la fin là où la 0.1.26 tient 82.7 MiB dans la même passe ; le
  processus d'analyse 132.7 MiB à côté de 136.3 MiB. Pendant la première passe le serveur grandit de
  1.3 MiB par page là où la 0.1.26 grandit de 3.0 MiB.
- **La longue exécution, quatre clients sur quatre pages,** pour 100,000 préparations avec la 0.1.27
  et 20,000 avec la 0.1.26 : après 20,000 les processus d'analyse tiennent ensemble 322.1 MiB de
  mémoire anonyme là où la 0.1.26 tient 279.0 MiB, et le serveur 51.5 MiB à côté de 45.9 MiB. Sur
  100,000 la somme varie entre 277.4 et 387.8 MiB, par paliers d'environ 19 MiB dans un processus à
  la fois qui redescendent en partie, et finit à 385.1 MiB ; la 0.1.0 variait entre 312.7 et 360.0
  MiB dans sa propre exécution de ce genre. Pourquoi la 0.1.27 est plus haute après 20,000 n'a pas
  été trouvé. Avec un client et une page (`endurance`) le processus d'analyse tient 61.6 à 62.3 MiB
  de la 1,000e à la 3,000e préparation, et dans une exécution sur trois il fait ensuite un tel palier
  d'environ 20 MiB.

### Le même appel par quatre voies dans la 0.1.27

Trois exécutions de `interface` avec la 0.1.27 seule. La première requête après un changement par
l'API HTTP prend 6.810 ms en médiane pour 8 lignes dans la première exécution et 37.131 ms pour 196
lignes ; la passe de la 0.1.26 avait 7.237 à 7.622 ms et 37.044 à 37.541 ms, trois exécutions,
mesurées un autre jour. Les trois exécutions et les temps de chaque voie sont dans
`research/2026-12-21-0.1.27/measurement/`.

### Le playground et un projet avec un crate dans la 0.1.27

- **Le playground, trois exécutions de 15 sessions :** un enregistrement jusqu'à ce que l'aperçu le
  montre prend 22.7 à 22.9 ms en médiane, à côté de 22.7 à 22.9 ms pour la même page depuis `serve` ;
  les deux processus d'une session tiennent 130.6 à 130.7 MiB après le premier aperçu.
- **Un projet avec un crate, trois exécutions :** le premier démarrage prépare les dépendances en 459
  à 530 ms, les démarrages suivants en 109 à 111 ms en médiane ; la requête après un changement de la
  page prend 6.81 à 6.89 ms en médiane, après un changement de `Cargo.toml` 115.7 à 116.6 ms.

### Sur un Mac dans la 0.1.27

L'agent « Rusterpret Debugger » a mesuré sur un MacBook avec Apple M5 Max (macOS 27.3) à tour de rôle
contre la 0.1.26 telle qu'installée depuis crates.io le candidat `6992aa6`, dont le programme ne
diffère de celui publié que par les deux corrections de la revue, avec les scripts de cette section
(`research/2026-12-21-0.1.27/mac-6992aa6/`). Médiane et p95 en ms, 0.1.26 → 0.1.27 :

| Mesure | Requêtes | Médiane | p95 |
| --- | ---: | ---: | ---: |
| 8 lignes, sans pause | 1,800 | 2.435 → 2.322 | 3.043 → 2.496 |
| 190 lignes, sans pause | 1,800 | 4.930 → 4.799 | 5.232 → 5.589 |
| 8 lignes, pause de 0.2 s | 600 | 13.446 → 12.835 | 15.330 → 14.610 |
| 190 lignes, pause de 0.2 s | 600 | 19.334 → 18.527 | 21.223 → 20.260 |
| 8 lignes, pause de 1 s | 240 | 14.582 → 13.912 | 15.803 → 15.232 |
| 190 lignes, pause de 1 s | 240 | 20.329 → 19.420 | 21.880 → 20.812 |
| la première requête d'une nouvelle page | 240 | 8.055 → 6.676 | 9.437 → 7.903 |
| 24 pages à tour de rôle | 3,000 | 8.540 → 7.069 | 9.057 → 7.698 |

La médiane est plus basse partout ; le p95 est plus bas dans chaque ligne sauf une : 190 lignes sans
pause, 5.232 → 5.589 ms. La mémoire résidente du serveur après 1,000 changements de 24 pages était de
86.0 à 87.2 MiB avec la 0.1.26 et de 34.8 à 34.9 MiB avec la 0.1.27, trois exécutions chacune ;
macOS ne donne pas de mémoire anonyme.

### La requête après un enregistrement à tour de rôle, 0.1.26 et 0.1.27

Pas une phase de `measure.py` : le script `turn27.py` de `research/2026-12-21-0.1.27/early/` démarre
un programme après l'autre sur le même port, dans un ordre qui change à chaque tour, enregistre une
page par l'API HTTP et chronomètre la requête qui suit ; chaque réponse est vérifiée pour son statut
et pour `fresh`. Les pages ont 8 et 190 lignes. Une pause avant chaque enregistrement laisse le
processeur abaisser sa fréquence, comme il le fait pendant qu'un développeur lit. Regroupé sur tous
les tours, en millisecondes, la 0.1.26 telle que compilée depuis son commit à côté du programme de
chaque étape.

La réponse avant le démontage (`fe70317` à côté de la 0.1.26), le 21 décembre de 01:00 à 01:29,
charge de 0.06 à 2.25 :

| Pause | Page | Requêtes | Médiane | p95 | p99 |
| --- | --- | ---: | ---: | ---: | ---: |
| aucune | 8 lignes | 1,800 | 6.579 → 6.053 | 7.379 → 7.071 | 9.314 → 8.922 |
| aucune | 190 lignes | 1,800 | 11.024 → 10.181 | 11.856 → 10.971 | 15.321 → 14.511 |
| 0.2 s | 8 lignes | 600 | 8.820 → 7.339 | 12.461 → 9.980 | 13.404 → 10.832 |
| 0.2 s | 190 lignes | 600 | 12.858 → 11.277 | 19.063 → 12.692 | 19.711 → 16.066 |
| 1 s | 8 lignes | 240 | 8.791 → 7.936 | 12.032 → 10.344 | 13.037 → 11.632 |
| 1 s | 190 lignes | 240 | 13.068 → 11.804 | 19.211 → 13.274 | 19.677 → 16.291 |

La graine tenue une fois par processus d'analyse (`5ec3c32` à côté de `6480c9c`, qui a la réponse
avant le démontage), le 21 décembre de 02:13 à 02:27, charge de 0.05 à 2.3 :

| Mesure | Requêtes | Médiane | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| une page de 8 lignes, sans pause | 1,800 | 6.140 → 6.143 | 7.295 → 6.880 | 9.367 → 8.908 |
| une page de 190 lignes, sans pause | 1,800 | 10.324 → 10.305 | 11.238 → 11.048 | 14.860 → 14.903 |
| une page de 8 lignes, pause de 0.2 s | 600 | 7.929 → 7.794 | 10.714 → 9.753 | 11.703 → 11.461 |
| une page de 190 lignes, pause de 0.2 s | 600 | 11.843 → 11.714 | 13.259 → 13.775 | 15.956 → 16.788 |
| la première requête d'une nouvelle page | 240 | 18.965 → 15.102 | 22.529 → 17.416 | 28.725 → 19.949 |

Avec 24 pages enregistrées à tour de rôle, trois exécutions de 1,000 préparations par programme, la
médiane d'un bloc de 250 est passée de 16.9 à 17.9 ms à 13.3 à 15.3 ms et le p95 de 19.7 à 20.5 ms à
16.1 à 17.4 ms : jusqu'à la 0.1.26 chacune de ces préparations envoyait de nouveau la graine, parce
qu'un processus d'analyse garde le stock de 16 pages.

Ce qui a été vu et pas expliqué :

- Une requête du programme avec la graine a pris 315 ms et une 34 ms, pour la page de 8 lignes sans
  pause, 2 sur 1,800 ; la plus haute de l'autre programme y était de 10.7 ms. Dans 3,600 requêtes de
  plus sur six exécutions aucune n'a pris plus de 20 ms, et le journal du serveur ne montre aucun
  redémarrage et aucune page à qui l'on a redemandé. Observé, non reproductible.
- Une requête de la forme de laboratoire de la réponse en avance a pris 110 ms, 1 sur 1,800.
- Avec la réponse avant le démontage, le p95 de la page de 190 lignes sans pause était plus haut que
  celui de la 0.1.26 dans 6 tours sur 16 de 300 enregistrements, jusqu'à 14.9 ms à côté d'au plus
  12.7 ms, bien que plus bas sur l'ensemble des tours. Des marques dans le processus d'analyse placent
  les requêtes lentes, d'environ 4.5 ms chacune et souvent nombreuses à la suite, dans l'analyse
  elle-même : son thread tourne d'autant plus longtemps sur le processeur, n'attend pas plus
  longtemps d'en avoir un, a autant de défauts de page et utilise les mêmes arènes de l'allocateur.
  Son cœur tourne à 2.2 à 2.4 GHz du début à la fin de l'analyse au lieu de 4.3 GHz (gouverneur
  `schedutil`). Pourquoi la réponse en avance rend cela plus fréquent n'a pas été trouvé.

### Après un démontage qui ne se termine pas dans la 0.1.27

Une porte retient le processus d'analyse après sa réponse à une page, de sorte que son démontage ne
se termine jamais ; puis une autre page est demandée. Dix exécutions avec la compilation release de
`6992aa6`, charge de 4.0 à 4.1 : l'autre page répond 200 avec le bon résultat après 1,039 à 1,056 ms,
médiane 1,045.7 ms, ce qui est la limite d'une seconde et un nouveau processus d'analyse, et la
sortie du serveur nomme le démontage. La page demandée avant répond ensuite en 0.6 à 1.0 ms.

### Mémoire avec de nombreuses pages dans la 0.1.27

`memory27.py` de `research/2026-12-21-0.1.27/memory/` enregistre et demande des pages à tour de rôle
par l'API HTTP et lit `/proc/<pid>/status` du serveur et du processus d'analyse après chaque bloc.

- **Le processus d'analyse ne grandit pas.** Une page enregistrée 3,000 fois avec la 0.1.26 : 121.7
  MiB résidents et 55.7 MiB anonymes de la 250e préparation à la 3,000e. 24 pages à tour de rôle :
  134.6 à 135.3 MiB résidents, 73.7 à 74.3 MiB anonymes. Il tient environ 11 MiB de plus après de
  nombreuses préparations qu'après sa première, et environ 1.7 MiB par page dont il garde le stock.
- **Le serveur tenait environ 2.2 MiB par page jusqu'à la 0.1.26,** la graine copiée pour chaque
  page : 4.4 MiB anonymes avant la première page et 57.2 MiB après 24 pages demandées une fois ; avec
  24 pages enregistrées 1,000 fois, 60.4 à 110.0 MiB anonymes dans six exécutions (86 à 136 MiB
  résidents). Avec la graine tenue une fois par processus d'analyse : 9.8 à 13.0 MiB anonymes (35 à
  39 MiB résidents) dans six exécutions.
- **Le processus d'analyse avec 24 pages, six exécutions par programme, anonyme :** 70.9 à 80.4 MiB
  sans le changement et 68.6 à 94.7 MiB avec lui. Les plages se recouvrent, les valeurs les plus
  hautes du nouveau programme sont venues dans les trois premières exécutions et les plus basses dans
  les trois dernières ; une dispersion entre exécutions dont la cause n'a pas été cherchée.

### Ce qui a été mesuré et laissé de côté dans la 0.1.27

Chacun de ces points a été mesuré avant que quoi que ce soit en soit intégré au programme, et aucun
n'est dans la 0.1.27 ; la sortie brute est dans `research/2026-12-21-0.1.27/`.

- **La 0.1.25 et la 0.1.26 à tour de rôle** (`first/`) : la requête après un enregistrement diffère
  d'environ 0.1 ms, dans la dispersion des tours. La section de la 0.1.26 disait de trois
  préparations lentes après une modification de `Cargo.toml` que « la 0.1.25 n'a aucun démarrage de
  ce genre parmi ses dix ». À tour de rôle les deux versions ont de tels démarrages ; ils tiennent à
  la machine. Cette phrase avait tort de conclure quoi que ce soit de dix démarrages.
- **Un chemin canonique par analyse, et aucune marque dans le chargeur d'un crate** (`arms/`) :
  aucun gain que montre une mesure à tour de rôle.
- **jemalloc dans une copie de laboratoire** (`allocator/`) : le compilateur d'un crate à l'intérieur
  de Rusterpret aussi rapide que le vrai pour `strsim` et à mi-chemin pour `base64`, le premier
  démarrage avec un crate plus rapide de 6 à 9 ms, le processus d'analyse avec 47 pour cent de
  mémoire anonyme en moins après 24 pages (72.6 à côté de 136.3 MiB), et la requête après un
  enregistrement plus lente de 1.5 à 1.8 ms, une requête inchangée plus lente de 0.05 à 0.12 ms. Non
  retenu : la requête après un enregistrement est l'étape qu'un développeur répète, et ce serait une
  dépendance avec du code en C.
- **Le premier démarrage avec `base64` reste 12 à 15 ms au-dessus de la 0.1.25,** le prix de la
  compilation d'un crate dans un processus propre à Rusterpret, mesuré pour la 0.1.26.
- **Les phases d'une préparation** (`phases/`), d'après des marques dans une copie de laboratoire,
  196 préparations : pour une page de 8 lignes 5.7 ms à l'intérieur du compilateur, dont l'expansion
  et la résolution des noms avec le chargement des métadonnées de la bibliothèque standard prennent
  46 pour cent, l'analyse 24 pour cent, l'analyseur syntaxique 12 pour cent, le démontage 10 pour
  cent et la traduction de Rusterpret 6 pour cent ; pour 190 lignes 10.2 ms avec 28, 37 et 9 pour
  cent pour la première, la deuxième et la quatrième de ces phases et 13 pour cent pour la
  traduction. Environ 3.9 ms d'une préparation ne dépendent pas de la page.
- **Les réglages de l'allocateur de glibc** (`memory/tunables.txt`), trois tours à tour de rôle :
  `arena_max=1` économise 15 MiB dans le processus d'analyse et coûte 3.5 à 4.5 ms après un
  enregistrement avec 24 pages, un `trim_threshold` de 128 KiB économise environ 10 MiB pour 1 à 1.5
  ms, les deux ensemble 21 MiB pour 6 ms.
- **Un nouveau processus d'analyse après un certain nombre d'analyses** n'a pas été construit : il
  n'y a pas de croissance à rendre, et la requête qui le suivrait serait une requête à froid, 33 à 36
  ms au lieu de 6.5 ms.

## 0.1.26

Mesuré le 2026-12-20 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.25.
Ce qui a changé concerne un serveur avec l'interface pour les programmes : un crate est compilé par
Rusterpret lui-même dans un processus à lui, le chargeur de l'analyse refuse un chemin absolu
d'après sa forme, et le texte d'une exécution n'est plus remplacé. Sans l'interface une requête
prend le chemin d'avant. Ont été mesurées les deux phases de `measure.py` qui touchent l'analyse
derrière l'interface, `pages` avec la 0.1.25 telle qu'installée depuis crates.io à tour de rôle et
`interface` avec la 0.1.26 seule, ainsi que la préparation des dépendances derrière l'interface avec
les deux programmes à tour de rôle.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,610,600 octets, la compilation du commit `611725d`, dont le programme est celui de `5d5ea17` |
| Comparé avec | `rusterpret` 0.1.25 tel qu'installé depuis crates.io, 2,595,656 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe le 2026-12-20 de 21:32 à 21:45. La phase `pages` a tourné sous une charge de 2.9 à 3.5 ; chaque exécution de `interface` a attendu une charge inférieure à 0.9, que les trois ont atteinte, la première après 95 s, et d'autres processus ont utilisé 0.06 à 0.10 processeur pendant celles-ci ; les démarrages avec des crates ont tourné sous une charge de 2.6 à 2.8 |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque phase a été mesurée sur le commit `611725d`, depuis un arbre de travail à elle où rien n'a
été édité, et tant qu'elle tournait le développeur n'a rien compilé ni testé. Le benchmark et les
phases `written`, `older_written`, `reread`, `starts`, `pause`, `long`, `endurance`, `playground` et
`install` n'ont pas tourné. La sortie brute est dans `research/2026-12-20-0.1.26/measurement/`.

### Le même appel par quatre voies dans la 0.1.26

Trois passes de la phase `interface` avec la 0.1.26 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie. La table de la 0.1.25 ci-dessous vient de sa propre passe, trois
heures et demie avant, de sorte que les deux ne sont pas une comparaison à tour de rôle.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.316 à 0.365 | 0.398 à 0.418 | 0.891 à 0.923 |
| API HTTP : run | `/small` | 8 | 2000 | 0.409 à 0.422 | 0.445 à 0.482 | 0.681 à 0.756 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.438 à 0.444 | 0.470 à 0.512 | 0.694 à 0.818 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.102 à 0.114 | 0.116 à 0.212 | 0.144 à 1.554 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.554 à 0.556 | 0.607 à 0.624 | 1.090 à 1.243 |
| API HTTP : run | `/large` | 196 | 2000 | 0.612 à 0.616 | 0.682 à 0.716 | 1.068 à 1.409 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.638 à 0.645 | 0.731 à 0.737 | 1.131 à 1.392 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.286 à 0.296 | 0.296 à 0.582 | 0.416 à 0.662 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.295 à 7.559 | 0.105 à 0.143 | 0.231 à 90.770 | 7.180 à 7.397 |
| API HTTP | `/small` | 7.758 à 9.047 | 0.500 à 0.670 | 0.675 à 1043.947 | 7.237 à 7.622 |
| MCP sur HTTP | `/small` | 7.879 à 7.975 | 0.536 à 0.563 | 0.830 à 0.879 | 7.327 à 7.411 |
| MCP sur l'entrée standard | `/small` | 7.030 à 7.106 | 0.114 à 0.130 | 23.166 à 37.976 | 6.905 à 6.973 |
| Navigateur | `/large` | 37.405 à 37.878 | 0.221 à 0.227 | 0.291 à 0.955 | 37.172 à 37.662 |
| API HTTP | `/large` | 37.883 à 38.357 | 0.807 à 0.817 | 1.145 à 8.611 | 37.044 à 37.541 |
| MCP sur HTTP | `/large` | 38.032 à 38.377 | 0.828 à 0.861 | 1.122 à 38.420 | 37.209 à 37.500 |
| MCP sur l'entrée standard | `/large` | 37.151 à 37.576 | 0.238 à 0.240 | 0.356 à 83.018 | 36.861 à 37.308 |

À côté de la passe de la 0.1.25, la requête après un enregistrement par l'API HTTP prend 7.237 à
7.622 ms pour la page de 8 lignes là où cette passe avait 7.078 à 7.168 ms, et 37.044 à 37.541 ms
pour la page de 196 lignes là où elle avait 36.717 à 37.361 ms ; la médiane la plus basse de chaque
voie est plus haute de 0.16 à 0.65 ms. La page de la mesure n'inclut aucun fichier, donc du nouveau
code une préparation n'exécute rien d'autre que ce qu'exécutait la 0.1.25 ; si la différence vient
du programme ou des heures entre les passes n'a pas été mesuré, et un enregistrement par l'API HTTP
a pris 1,044 ms dans une exécution. Une comparaison à tour de rôle revient à la 0.1.27.

### Un projet avec un crate derrière l'interface dans la 0.1.26

La préparation des dépendances telle que le serveur la journalise, derrière l'interface, pour un
projet qui utilise `strsim` 0.11.1 (1,311 lignes) et un qui utilise `base64` 0.22.1 sans ses
fonctionnalités par défaut (6,967 lignes dans 21 fichiers, ses tests compris), chacun depuis une
source de répertoire, avec `measurement/crates26.sh` : cinq démarrages par programme et par projet à
tour de rôle, chacun avec la bibliothèque standard préparée et rien du projet compilé, et après le
démarrage trois modifications de `Cargo.toml`, chacune suivie d'une requête. Dans la 0.1.25 le vrai
compilateur compile le crate, dans la 0.1.26 Rusterpret dans un processus à lui. En millisecondes,
la plus basse et la plus haute de cinq démarrages et de quinze modifications.

| Projet | Programme | Premier démarrage | Après une modification de `Cargo.toml` |
| --- | --- | ---: | ---: |
| `strsim` | 0.1.25 | 237 à 266 | 98 à 103 |
| `strsim` | 0.1.26 | 246 à 257 | 98 à 432 |
| `base64` | 0.1.25 | 252 à 273 | 100 à 107 |
| `base64` | 0.1.26 | 264 à 288 | 100 à 163 |

Douze des quinze modifications avec la 0.1.26 prennent 98 à 105 ms dans chaque projet ; trois de
suite dans un démarrage de chaque projet prennent 135, 432 et 172 ms et 130, 163 et 133 ms. Ce qui a
perturbé ces deux démarrages n'a pas été trouvé ; la 0.1.25 n'a aucun démarrage de ce genre parmi
ses dix. Le premier démarrage est dans la dispersion des cinq pour `strsim` et plus haut de 12 à 15
ms aux deux bouts pour `base64`.

### Un crate qui demande `HOME` derrière l'interface dans la 0.1.26

La mesure de la 0.1.24, `research/2026-12-20-0.1.24/cascade.sh` : un crate de 1,311 lignes au-dessus
d'un crate qui demande `option_env!("HOME")`, huit démarrages avec l'interface et huit sans elle,
d'abord avec la 0.1.25 telle qu'installée puis avec la 0.1.26. Une seule passe.

| Programme | Mode | Premier démarrage | Les sept démarrages suivants |
| --- | --- | ---: | ---: |
| 0.1.25 | avec l'interface | 273 | 195 à 416 |
| 0.1.25 | sans l'interface, après les démarrages avec elle | 268 | 99 à 103 |
| 0.1.26 | avec l'interface | 277 | 99 à 114 |
| 0.1.26 | sans l'interface, après les démarrages avec elle | 270 | 101 à 102 |

Avec la 0.1.26 rien n'est compilé de nouveau après le premier démarrage derrière l'interface.

### Mémoire avec 24 pages dans la 0.1.26

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version, avec
l'interface. La 0.1.25 venait de préparer sa bibliothèque standard dans cette passe, la bibliothèque
de la 0.1.26 avait été préparée avant, c'est pourquoi le processus d'analyse de la 0.1.25 démarre
plus haut.

| Après | 0.1.25, serveur | 0.1.26, serveur | 0.1.25, processus d'analyse | 0.1.26, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 51.2 MiB | 27.2 MiB |
| 24 pages, première préparation de chacune | 76.4 MiB | 76.4 MiB | 115.4 MiB | 127.0 MiB |
| la première modification de chaque page | 82.5 MiB | 82.5 MiB | 133.4 MiB | 133.0 MiB |
| la seconde modification de chaque page | 82.7 MiB | 82.7 MiB | 137.4 MiB | 133.8 MiB |

## 0.1.25

Mesuré le 2026-12-20 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.24.
Ce qui a changé ne concerne qu'un serveur avec l'interface pour les programmes : le chargeur de
l'analyse répond à un fichier refusé par un texte source, le processus d'analyse travaille dans un
dossier vide du cache, qu'il vérifie avant chaque préparation, et le lieu d'un diagnostic est formé
à partir de son nom. Sans l'interface une requête prend le chemin d'avant. Seules les deux phases de
`measure.py` qui touchent l'analyse derrière l'interface ont donc tourné : `pages`, avec la 0.1.24
telle qu'installée depuis crates.io à tour de rôle, et `interface`, avec la 0.1.25 seule, comme pour
la 0.1.24.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,595,336 octets, la compilation du commit `55f4e1f`, dont le programme est celui de `60769f1` |
| Comparé avec | `rusterpret` 0.1.24 tel qu'installé depuis crates.io, 2,592,232 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe de `measure.py` le 2026-12-20 de 18:05 à 18:14. La phase `pages` n'attend rien et a tourné sous une charge de 5.8 à 6.4, pendant que d'autres agents compilaient sur la machine ; chaque exécution de `interface` a attendu une charge inférieure à 0.9, que les trois ont atteinte, la première après 260 s, et d'autres processus ont utilisé 0.11 à 0.17 processeur pendant celles-ci |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque phase a été mesurée avec `measure.py` du dépôt sur le commit `55f4e1f`, depuis un arbre de
travail à elle où rien n'a été édité, et tant qu'elle tournait le développeur n'a rien compilé ni
testé. Le benchmark et les phases `written`, `older_written`, `reread`, `starts`, `pause`, `long`,
`endurance`, `playground` et `install` n'ont pas tourné : aucune d'elles n'atteint le code qui a
changé autrement que par l'analyse derrière l'interface, que `interface` chronomètre. La sortie
brute est dans `research/2026-12-20-0.1.25/measurement/`.

### Le même appel par quatre voies dans la 0.1.25

Trois passes de la phase `interface` avec la 0.1.25 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie. La table de la 0.1.24 ci-dessous vient de sa propre passe, trois
heures avant, de sorte que les deux ne sont pas une comparaison à tour de rôle.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.319 à 0.366 | 0.369 à 0.405 | 0.694 à 0.875 |
| API HTTP : run | `/small` | 8 | 2000 | 0.383 à 0.421 | 0.414 à 0.477 | 0.690 à 0.738 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.437 à 0.446 | 0.470 à 0.530 | 0.684 à 0.872 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.115 à 0.119 | 0.193 à 0.207 | 0.253 à 0.268 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.559 à 0.570 | 0.602 à 0.637 | 1.093 à 1.217 |
| API HTTP : run | `/large` | 196 | 2000 | 0.616 à 0.620 | 0.706 à 0.725 | 1.155 à 1.366 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.641 à 0.646 | 0.730 à 0.752 | 1.161 à 1.300 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.290 à 0.301 | 0.562 à 0.651 | 0.647 à 0.740 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.090 à 7.340 | 0.097 à 0.141 | 72.076 à 241.385 | 6.983 à 7.194 |
| API HTTP | `/small` | 7.563 à 7.711 | 0.477 à 0.543 | 0.701 à 120.320 | 7.078 à 7.168 |
| MCP sur HTTP | `/small` | 7.711 à 7.767 | 0.532 à 0.574 | 83.293 à 141.677 | 7.147 à 7.196 |
| MCP sur l'entrée standard | `/small` | 6.832 à 6.929 | 0.116 à 0.129 | 0.274 à 20.120 | 6.697 à 6.778 |
| Navigateur | `/large` | 37.003 à 38.072 | 0.224 à 0.227 | 0.288 à 0.923 | 36.791 à 37.858 |
| API HTTP | `/large` | 37.564 à 38.215 | 0.810 à 0.821 | 1.090 à 1.105 | 36.717 à 37.361 |
| MCP sur HTTP | `/large` | 37.390 à 37.953 | 0.852 à 0.861 | 1.154 à 288.413 | 36.555 à 37.157 |
| MCP sur l'entrée standard | `/large` | 36.499 à 36.660 | 0.236 à 0.262 | 0.375 à 0.895 | 36.230 à 36.432 |

À côté de la passe de la 0.1.24, la requête après un enregistrement de la page de 8 lignes par l'API
HTTP prend 7.078 à 7.168 ms là où cette passe avait 7.005 à 7.103 ms, et de la page de 196 lignes
36.717 à 37.361 ms là où elle avait 36.090 à 36.628 ms ; par l'entrée standard 36.230 à 36.432 ms là
où elle avait 37.389 à 39.914 ms. Le nouveau travail d'une préparation est un changement de dossier
et un coup d'œil dans un dossier vide. Si les différences en viennent ou des heures entre les passes
n'a pas été mesuré ; une comparaison à tour de rôle revient à la 0.1.27.

### Mémoire avec 24 pages dans la 0.1.25

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version, avec
l'interface. La 0.1.24 venait de préparer sa bibliothèque standard dans cette passe, la bibliothèque
de la 0.1.25 avait été préparée avant, c'est pourquoi le processus d'analyse de la 0.1.24 démarre
plus haut.

| Après | 0.1.24, serveur | 0.1.25, serveur | 0.1.24, processus d'analyse | 0.1.25, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 51.0 MiB | 27.2 MiB |
| 24 pages, première préparation de chacune | 76.4 MiB | 76.4 MiB | 126.2 MiB | 125.1 MiB |
| la première modification de chaque page | 82.5 MiB | 82.5 MiB | 130.6 MiB | 130.2 MiB |
| la seconde modification de chaque page | 82.7 MiB | 82.7 MiB | 134.4 MiB | 136.3 MiB |

## 0.1.24

Mesuré le 2026-12-20 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.23.
Ce qui a changé concerne un serveur avec l'interface pour les programmes : là, l'analyse écrit un
substitut pour un lieu hors du dossier servi, un crate est compilé avec d'autres arguments et un
environnement vidé dans un dossier de cargo à lui, et le texte d'un diagnostic passe par le
remplacement des chemins. Sans l'interface une requête prend le chemin d'avant. La 0.1.24 est
comparée à la 0.1.23 telle qu'installée depuis crates.io, à tour de rôle dans le benchmark et dans
les phases `pause` et `pages`, où `measure.py` lance les deux programmes, et au démarrage d'un
projet dont le crate est compilé de nouveau, avec `cascade.sh`.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,592,016 octets, la compilation du commit `d25421b` |
| Comparé avec | `rusterpret` 0.1.23 tel qu'installé depuis crates.io, 2,528,664 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe de `measure.py` le 2026-12-20 de 13:56 à 14:49, avec un seuil de 2.0 au lieu de 0.9, parce qu'un processus d'un autre utilisateur a occupé un processeur tout le temps. Les 30 attentes ont atteint le seuil, la plus longue après 100 secondes |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque phase a été mesurée avec `measure.py` du dépôt sur le commit `d25421b`, depuis un arbre de
travail à elle où rien n'a été édité, et tant qu'elle tournait le développeur n'a rien compilé ni
testé ; les commits suivants ne changent que des documents et des relevés. Chaque table donne la
valeur la plus basse et la plus haute de trois exécutions, en millisecondes sauf si une colonne dit
autre chose, sauf la table de la mise en place unique, avec une valeur par exécution, la table de la
phase `pause`, avec 15 démarrages par ligne, et celle des 24 pages, avec une exécution par version.
Les bibliothèques préparées ont été retirées du cache de pages avant chaque exécution du benchmark.
Les phases `written`, `older_written`, `reread`, `starts`, `long` et `endurance` n'ont pas tourné.
Une première passe a été arrêtée avant sa première exécution : le nouveau programme portait encore
le numéro 0.1.23 et aurait partagé le dossier du cache de l'ancien. La sortie brute est dans
`research/2026-12-20-0.1.24/measurement/`.

### Requêtes dans la 0.1.24

Le benchmark de `tests/acceptance.rs`, trois exécutions contre la 0.1.23 et trois contre la 0.1.24,
à tour de rôle. Le processus d'un autre utilisateur a occupé un processeur pendant toute la passe,
pour les deux programmes de la même façon. Le benchmark sert sans l'interface. Là où les deux
programmes s'écartent au-delà de la dispersion de leurs exécutions, le journal des modifications de
la 0.1.24 nomme la ligne.

| Mesure | Échantillons par exécution | Médiane 0.1.23 | 0.1.23 p95 | Médiane 0.1.24 | 0.1.24 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 7.067 à 7.558 | 9.100 à 10.398 | 6.924 à 7.322 | 7.508 à 10.134 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 36.240 à 37.085 | 47.019 à 47.647 | 37.057 à 37.984 | 49.461 à 54.439 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.164 à 0.203 | 0.219 à 0.248 | 0.153 à 0.203 | 0.199 à 0.227 |
| Requête après une modification, programme de 7 lignes | 300 | 6.550 à 6.671 | 7.469 à 9.024 | 6.484 à 6.771 | 7.266 à 9.486 |
| Requête après une modification, programme de 59 lignes | 300 | 8.297 à 8.370 | 9.342 à 11.745 | 8.238 à 8.431 | 9.280 à 11.298 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.459 à 10.558 | 11.444 à 15.438 | 10.365 à 10.398 | 10.948 à 14.947 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.644 à 38.472 | 47.430 à 50.482 | 37.075 à 39.309 | 47.396 à 49.829 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.547 à 25.725 | 27.482 à 34.886 | 25.556 à 25.616 | 30.211 à 34.776 |
| Requête `fib(27)`, interprétée | 30 | 31.796 à 32.547 | 33.456 à 44.873 | 31.268 à 31.491 | 32.176 à 32.566 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.559 à 0.620 | 0.572 à 0.653 | 0.586 à 0.615 | 0.595 à 0.624 |
| Requête arrêtée par la limite de pas | 10 | 490.649 à 497.616 | 501.025 à 504.651 | 483.336 à 484.534 | 489.046 à 494.029 |

| Mesure | Échantillons par exécution | Médiane 0.1.23 | 0.1.23 p95 | Médiane 0.1.24 | 0.1.24 p95 | Plus haute 0.1.24 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 66.987 à 67.096 | 68.051 à 89.322 | 66.954 à 67.092 | 67.544 à 77.927 | 89.441 à 111.697 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.390 à 0.422 | 0.484 à 0.646 | 0.402 à 0.417 | 0.492 à 0.751 | 0.928 à 1.023 |
| Liste lue depuis le stockage | 300 | 0.366 à 0.391 | 0.390 à 0.668 | 0.365 à 0.389 | 0.419 à 0.459 | 0.680 à 1.781 |

La première requête après une pause, 15 démarrages par ligne.

| Pause avant la première requête | Médiane 0.1.23 | Plus basse et plus haute 0.1.23 | Médiane 0.1.24 | Plus basse et plus haute 0.1.24 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 36.3 | 35.0 à 863.1 | 36.3 | 35.0 à 53.2 |
| 0.2 seconde | 27.4 | 25.6 à 40.4 | 27.2 | 25.8 à 43.3 |
| 0.5 seconde | 27.2 | 25.5 à 39.7 | 27.2 | 25.9 à 30.1 |
| 1.0 seconde | 27.4 | 26.1 à 42.1 | 27.8 | 26.6 à 42.1 |

### Pages ordinaires dans la 0.1.24

Les pages des tests, chacune demandée 2,000 fois.

| Programme | Lignes | Pas par requête, 0.1.23 | Pas par requête, 0.1.24 | Médiane 0.1.23 | Médiane 0.1.24 | 0.1.24 p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.144 à 0.178 | 0.157 à 0.178 | 0.187 à 0.229 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.210 à 0.224 | 0.215 à 0.246 | 0.324 à 0.341 | 0.34 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9957 | 9957 | 0.322 à 0.370 | 0.311 à 0.352 | 0.378 à 0.539 | 0.59 à 0.60 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.384 à 0.417 | 0.365 à 0.378 | 0.630 à 0.637 | 1.38 à 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 à 0.380 | 0.372 à 0.405 | 0.476 à 0.639 | 1.68 à 1.73 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.446 à 0.458 | 0.437 à 0.452 | 0.763 à 0.775 | 1.91 à 1.98 |
| `system.rs` | 101 | 39664 à 39887 | 39771 à 39911 | 0.479 à 0.491 | 0.472 à 0.518 | 0.515 à 0.838 | 1.31 à 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 à 0.839 | 0.788 à 0.817 | 0.861 à 0.947 | 4.75 à 4.78 |
| `collections.rs` | 127 | 130905 | 130905 | 1.024 à 1.040 | 0.987 à 1.007 | 1.052 à 1.141 | 5.52 à 5.95 |
| `math.rs` | 189 | 392548 | 392548 | 3.221 à 3.346 | 3.117 à 3.214 | 3.253 à 4.340 | 26.78 à 27.07 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.646 à 8.713 | 8.373 à 8.431 | 9.610 à 9.755 | 83.35 à 91.26 |

### Le même appel par quatre voies dans la 0.1.24

Trois passes de la phase `interface` avec la 0.1.24 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.309 à 0.362 | 0.378 à 0.403 | 0.660 à 0.805 |
| API HTTP : run | `/small` | 8 | 2000 | 0.383 à 0.411 | 0.415 à 0.437 | 0.583 à 0.737 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.404 à 0.432 | 0.434 à 0.462 | 0.742 à 1.054 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.101 à 0.116 | 0.109 à 0.123 | 0.156 à 0.247 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.556 à 0.629 | 0.584 à 0.667 | 1.083 à 1.141 |
| API HTTP : run | `/large` | 196 | 2000 | 0.608 à 0.630 | 0.649 à 0.689 | 1.030 à 1.682 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.560 à 0.634 | 0.621 à 0.708 | 1.110 à 1.284 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.286 à 0.295 | 0.306 à 0.556 | 0.371 à 0.705 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.035 à 7.218 | 0.089 à 0.134 | 0.213 à 24.511 | 6.919 à 7.082 |
| API HTTP | `/small` | 7.455 à 7.606 | 0.443 à 0.508 | 0.662 à 53.714 | 7.005 à 7.103 |
| MCP sur HTTP | `/small` | 7.435 à 7.744 | 0.480 à 0.547 | 0.662 à 0.902 | 6.968 à 7.168 |
| MCP sur l'entrée standard | `/small` | 6.774 à 6.889 | 0.118 à 0.134 | 18.439 à 23.521 | 6.641 à 6.768 |
| Navigateur | `/large` | 36.349 à 37.457 | 0.165 à 0.184 | 0.311 à 0.549 | 36.154 à 37.225 |
| API HTTP | `/large` | 36.696 à 37.407 | 0.658 à 0.807 | 0.945 à 1.023 | 36.090 à 36.628 |
| MCP sur HTTP | `/large` | 36.735 à 37.781 | 0.692 à 0.842 | 1.014 à 1.058 | 36.057 à 36.963 |
| MCP sur l'entrée standard | `/large` | 37.645 à 40.130 | 0.229 à 0.236 | 0.351 à 0.462 | 37.389 à 39.914 |

### Le playground dans la 0.1.24

Trois passes de la phase `playground`, avec 15 sessions.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 8.217 à 8.752 | 8.934 à 9.221 | 9.016 à 9.825 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 73.202 à 73.706 | 75.519 à 81.256 | 76.858 à 91.931 |
| Un aperçu inchangé | 2000 | 0.411 à 0.510 | 0.484 à 0.527 | 0.939 à 1.077 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 23.811 à 25.771 | 26.663 à 32.535 | 35.236 à 36.987 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.590 à 11.265 | 11.335 à 11.821 | 11.577 à 16.007 |
| Le premier aperçu après une réinitialisation | 15 | 71.781 à 74.179 | 79.472 à 87.807 | 84.153 à 89.834 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.362 à 0.382 | 0.448 à 0.534 | 0.923 à 1.088 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.471 à 23.605 | 26.340 à 27.828 | 34.660 à 36.387 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.8 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 97.2 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 129.9 à 130.0 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 144.2 à 145.3 MiB |
| Le playground lui-même avec 15 sessions | 1 | 29.5 MiB |

### Un projet avec une bibliothèque de crates.io dans la 0.1.24

Le projet du premier crate, `strsim` 0.11.1 depuis une source de répertoire : la phase `crates` de
la passe, avec la 0.1.24 seule et sans l'interface. La même table de la 0.1.23 a été mesurée dans sa
propre passe et se trouve dans sa section ; les deux n'ont pas tourné à tour de rôle.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 373.10 à 407.51 | 373.10 à 407.51 | 373.10 à 407.51 |
| Dont la préparation des dépendances, selon le journal | 1 | 363.00 à 398.00 | 363.00 à 398.00 | 363.00 à 398.00 |
| Les démarrages suivants sur le même projet | 4 | 117.86 à 128.58 | 125.05 à 128.71 | 125.05 à 128.71 |
| Dont la préparation des dépendances, selon le journal | 4 | 108.00 à 112.00 | 110.00 à 113.00 | 110.00 à 113.00 |
| Une requête inchangée | 2000 | 0.40 à 0.46 | 0.57 à 0.60 | 39.10 à 40.19 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 7.46 à 7.65 | 8.34 à 10.16 | 11.77 à 38.61 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 115.34 à 117.09 | 121.67 à 131.93 | 124.60 à 157.60 |

### Une installation neuve sous Linux dans la 0.1.24

Une installation neuve du checkout à `d25421b`, trois exécutions : rustup, la toolchain, `cargo
install`, le premier démarrage puis les requêtes de deux pages.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.6 s | 0.6 s | 0.7 s |
| La toolchain, téléchargée et installée | 23.4 s | 18.4 s | 23.8 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 14.3 s | 14.2 s | 14.2 s |
| Taille de la commande installée | 2,596,632 octets | 2,596,536 octets | 2,596,584 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 18.55 s | 14.84 s | 18.34 s |
| Dont la préparation de la bibliothèque standard | 18.53 s | 14.83 s | 18.33 s |
| Taille du dossier de cache ensuite | 105,976,707 octets | 105,976,770 octets | 105,976,871 octets |
| Première requête après le premier démarrage, `/calculator` | 113.22 ms | 124.06 ms | 125.68 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 31.19 à 31.87 | 32.75 à 40.54 | 50.11 à 52.09 | 52.00 à 56.88 |
| Requête inchangée de la page préparée | 2000 | 0.289 à 0.294 | 0.357 à 0.360 | 0.449 à 0.504 | 0.506 à 0.641 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.042 à 6.154 | 7.038 à 7.698 | 22.502 à 22.710 | 23.299 à 24.002 |
| L'enregistrement lui-même | 200 | 0.076 à 0.078 | 5.201 à 15.590 | 0.077 à 0.081 | 0.157 à 0.246 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.168 à 6.256 | 11.935 à 22.185 | 22.623 à 22.827 | 23.405 à 24.278 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 93.2 à 93.3 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 160.6 à 162.4 MiB |  |

### Mémoire avec 24 pages dans la 0.1.24

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version.

| Après | 0.1.23, serveur | 0.1.24, serveur | 0.1.23, processus d'analyse | 0.1.24, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 27.1 MiB | 27.0 MiB |
| 24 pages, première préparation de chacune | 76.4 MiB | 76.4 MiB | 123.4 MiB | 126.2 MiB |
| la première modification de chaque page | 82.5 MiB | 82.5 MiB | 133.8 MiB | 132.7 MiB |
| la seconde modification de chaque page | 82.8 MiB | 82.7 MiB | 138.2 MiB | 135.4 MiB |

### Un crate compilé de nouveau derrière l'interface dans la 0.1.24

Une page qui utilise un crate de 1,311 lignes, la source de `strsim` 0.11.1 avec une fonction de
plus, qui dépend d'un crate de trois lignes qui demande `option_env!("HOME")`, les deux dans une
source de répertoire sous le cargo home, avec `research/2026-12-20-0.1.24/cascade.sh` : huit
démarrages du serveur avec l'interface puis huit sans elle, chacun avec la bibliothèque standard
préparée, d'abord avec la 0.1.23 telle qu'installée puis avec la 0.1.24. Le temps est celui que le
serveur affiche pour la préparation des dépendances, en millisecondes. Le premier démarrage d'un
programme compile les deux crates. Ensuite, la 0.1.24 avec l'interface les compile de nouveau tous
les deux à chaque démarrage : le compilateur d'un crate ne reçoit plus `HOME`, cargo l'a et tient le
crate pour périmé, et le crate au-dessus de lui avec lui. Sans l'interface, et avec la 0.1.23 dans
les deux modes, rien n'est compilé de nouveau. La 0.1.23 a un seul dossier de cargo pour les deux
modes, de sorte que son premier démarrage sans l'interface ne compile rien ; la 0.1.24 en a un par
mode et y compile les crates une fois de plus. Une seule passe, après la fin de la passe de
`measure.py` ; `cascade.txt` et `cascade-0.1.23.txt` contiennent chaque démarrage.

| Programme | Mode | Premier démarrage | Les sept démarrages suivants |
| --- | --- | ---: | ---: |
| 0.1.23 | avec l'interface | 268 | 99 à 103 |
| 0.1.23 | sans l'interface, après les démarrages avec elle | 101 | 100 à 103 |
| 0.1.24 | avec l'interface | 267 | 197 à 213 |
| 0.1.24 | sans l'interface, après les démarrages avec elle | 279 | 100 à 108 |

## 0.1.23

Mesuré le 2026-12-19 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.22.
Ce qui a changé concerne une requête qui échoue : chaque fonction d'une page et d'une bibliothèque
locale porte le lieu de chacune de ses instructions, chaque appel note où il a été fait, et une
requête qui échoue construit le membre `error` avec sa chaîne d'appels. Une requête qui répond prend
le chemin d'avant, avec un stockage de plus par appel. La 0.1.23 est comparée à la 0.1.22 telle
qu'installée depuis crates.io, à tour de rôle dans le benchmark et dans les phases `pause` et
`pages`, où `measure.py` lance les deux programmes, et à tour de rôle sur des pages qui échouent à
chaque requête, avec `errors.py`.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,528,600 octets, la compilation du commit `873a999` |
| Comparé avec | `rusterpret` 0.1.22 tel qu'installé depuis crates.io, 2,471,544 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe de `measure.py` le 2026-12-19 de 14:25 à 15:19, avec un seuil de 2.0 au lieu de 0.9, parce qu'un processus d'un autre utilisateur a occupé un processeur tout le temps. Les 30 attentes ont atteint le seuil, la plus longue après 125 secondes |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque phase a été mesurée avec `measure.py` du dépôt sur le commit `873a999`, depuis un arbre de
travail à elle où rien n'a été édité, et tant qu'elle tournait le développeur n'a rien compilé ni
testé ; les commits suivants ne changent que des documents. Chaque table donne la valeur la plus
basse et la plus haute de trois exécutions, en millisecondes sauf si une colonne dit autre chose,
sauf la table de la mise en place unique, avec une valeur par exécution, la table de la phase
`pause`, avec 15 démarrages par ligne, et celle des 24 pages, avec une exécution par version. Les
bibliothèques préparées ont été retirées du cache de pages avant chaque exécution du benchmark. Les
phases `written`, `older_written`, `reread`, `starts`, `long` et `endurance` n'ont pas tourné. Une
première passe, commencée sur `a07c2e6`, a été arrêtée et jetée, parce que le développeur compilait
et lançait des tests pendant qu'elle mesurait. Deux passes sur `c2b8dc0` ont montré que la première
requête après un changement d'une page prenait 2.6 ms de plus qu'avec la 0.1.22 ; la cause a été
corrigée dans `873a999` (`research/2026-12-19-0.1.23/regression/`), et cette passe a tourné après.
La sortie brute est dans `research/2026-12-19-0.1.23/measurement/`.

### Requêtes dans la 0.1.23

Le benchmark de `tests/acceptance.rs`, trois exécutions contre la 0.1.22 et trois contre la 0.1.23,
à tour de rôle. Le processus d'un autre utilisateur a occupé un processeur pendant toute la passe,
pour les deux programmes de la même façon. Là où les deux programmes s'écartent au-delà de la
dispersion de leurs exécutions, le journal des modifications de la 0.1.23 nomme la ligne. Une ligne
montre deux niveaux qui ne suivent pas le programme : une requête inchangée de la page de 7 lignes a
pris 0.145 à 0.147 ms avec la 0.1.22 et 0.158 à 0.193 ms avec la 0.1.23 dans cette passe, et 0.190 à
0.196 ms avec la 0.1.22 et 0.153 à 0.184 ms avec la compilation de `c2b8dc0` dans la passe
précédente, dont le chemin d'une requête est le même code. Sur les douze exécutions, cinq se
trouvent à 0.145 à 0.158 ms et sept à 0.168 à 0.196 ms, trois et quatre de chaque programme. La
cause n'a pas été déterminée.

| Mesure | Échantillons par exécution | Médiane 0.1.22 | 0.1.22 p95 | Médiane 0.1.23 | 0.1.23 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 7.175 à 7.690 | 10.560 à 11.276 | 6.810 à 7.408 | 7.296 à 8.456 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 37.014 à 37.836 | 50.316 à 53.452 | 35.768 à 37.626 | 50.954 à 51.810 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.145 à 0.147 | 0.169 à 0.191 | 0.158 à 0.193 | 0.224 à 0.240 |
| Requête après une modification, programme de 7 lignes | 300 | 6.443 à 6.688 | 7.274 à 8.781 | 6.520 à 6.650 | 7.609 à 9.921 |
| Requête après une modification, programme de 59 lignes | 300 | 8.123 à 8.329 | 9.396 à 11.698 | 8.164 à 8.415 | 9.431 à 10.041 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.235 à 10.362 | 11.800 à 14.935 | 10.303 à 10.418 | 11.618 à 15.177 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 37.486 à 39.033 | 47.536 à 49.130 | 36.375 à 36.724 | 42.316 à 46.191 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.403 à 25.825 | 28.685 à 34.692 | 25.561 à 25.768 | 29.618 à 37.383 |
| Requête `fib(27)`, interprétée | 30 | 33.129 à 34.294 | 34.379 à 35.507 | 31.855 à 32.231 | 32.933 à 45.046 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.535 à 0.559 | 0.544 à 0.566 | 0.542 à 0.552 | 0.549 à 0.560 |
| Requête arrêtée par la limite de pas | 10 | 517.060 à 524.407 | 524.324 à 530.158 | 488.835 à 491.382 | 500.124 à 516.479 |

| Mesure | Échantillons par exécution | Médiane 0.1.22 | 0.1.22 p95 | Médiane 0.1.23 | 0.1.23 p95 | Plus haute 0.1.23 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 66.998 à 67.074 | 67.500 à 68.194 | 67.044 à 67.140 | 68.288 à 101.954 | 78.652 à 200.877 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.401 à 0.417 | 0.486 à 0.704 | 0.389 à 0.418 | 0.496 à 0.695 | 0.954 à 1.320 |
| Liste lue depuis le stockage | 300 | 0.375 à 0.382 | 0.411 à 0.672 | 0.361 à 0.386 | 0.425 à 0.673 | 0.684 à 0.764 |

La première requête après une pause, 15 démarrages par ligne.

| Pause avant la première requête | Médiane 0.1.22 | Plus basse et plus haute 0.1.22 | Médiane 0.1.23 | Plus basse et plus haute 0.1.23 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 36.7 | 35.6 à 898.1 | 37.1 | 35.2 à 60.6 |
| 0.2 seconde | 31.4 | 25.8 à 43.7 | 27.5 | 25.8 à 42.0 |
| 0.5 seconde | 27.9 | 26.0 à 41.3 | 27.5 | 26.0 à 42.4 |
| 1.0 seconde | 28.3 | 26.2 à 42.3 | 27.5 | 26.4 à 43.4 |

### Pages ordinaires dans la 0.1.23

Les pages des tests, chacune demandée 2,000 fois.

| Programme | Lignes | Pas par requête, 0.1.22 | Pas par requête, 0.1.23 | Médiane 0.1.22 | Médiane 0.1.23 | 0.1.23 p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.176 à 0.196 | 0.146 à 0.197 | 0.176 à 0.257 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.214 à 0.253 | 0.240 à 0.258 | 0.289 à 0.336 | 0.33 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9957 | 9957 | 0.329 à 0.340 | 0.335 à 0.355 | 0.359 à 0.564 | 0.51 à 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 à 0.382 | 0.369 à 0.403 | 0.478 à 0.633 | 1.29 à 1.34 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.365 à 0.415 | 0.354 à 0.417 | 0.534 à 0.627 | 1.63 à 1.68 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.458 à 0.493 | 0.437 à 0.441 | 0.529 à 0.763 | 1.86 à 1.93 |
| `system.rs` | 101 | 39664 à 39887 | 39664 à 39834 | 0.487 à 0.526 | 0.474 à 0.562 | 0.595 à 0.840 | 1.30 à 1.37 |
| `details.rs` | 212 | 83337 | 83337 | 0.819 à 0.859 | 0.795 à 0.840 | 0.820 à 0.939 | 4.56 à 4.67 |
| `collections.rs` | 127 | 130905 | 130905 | 1.054 à 1.101 | 1.012 à 1.026 | 1.063 à 1.201 | 5.34 à 5.53 |
| `math.rs` | 189 | 392548 | 392548 | 3.374 à 3.404 | 3.115 à 3.198 | 3.231 à 3.842 | 25.87 à 26.17 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.911 à 9.426 | 8.305 à 8.394 | 9.399 à 9.557 | 82.91 à 88.84 |

### Le même appel par quatre voies dans la 0.1.23

Trois passes de la phase `interface` avec la 0.1.23 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.363 à 0.400 | 0.389 à 0.504 | 0.668 à 0.869 |
| API HTTP : run | `/small` | 8 | 2000 | 0.375 à 0.414 | 0.438 à 0.448 | 0.617 à 0.951 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.390 à 0.435 | 0.449 à 0.492 | 0.598 à 0.656 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.116 à 0.119 | 0.124 à 0.214 | 0.193 à 0.279 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.554 à 0.619 | 0.589 à 0.899 | 1.014 à 1.219 |
| API HTTP : run | `/large` | 196 | 2000 | 0.569 à 0.609 | 0.660 à 0.684 | 1.039 à 1.122 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.631 à 0.638 | 0.701 à 0.781 | 1.212 à 1.378 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.285 à 0.302 | 0.541 à 0.548 | 0.635 à 0.654 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.124 à 7.288 | 0.121 à 0.136 | 0.218 à 37.779 | 6.992 à 7.149 |
| API HTTP | `/small` | 7.449 à 7.639 | 0.393 à 0.530 | 0.825 à 63.214 | 7.043 à 7.117 |
| MCP sur HTTP | `/small` | 7.535 à 7.765 | 0.407 à 0.556 | 0.710 à 64.288 | 7.089 à 7.216 |
| MCP sur l'entrée standard | `/small` | 6.825 à 6.987 | 0.117 à 0.137 | 18.174 à 35.742 | 6.686 à 6.841 |
| Navigateur | `/large` | 36.882 à 37.354 | 0.187 à 0.212 | 0.430 à 0.443 | 36.685 à 37.137 |
| API HTTP | `/large` | 37.236 à 37.497 | 0.759 à 0.792 | 1.021 à 1.063 | 36.424 à 36.673 |
| MCP sur HTTP | `/large` | 37.096 à 37.680 | 0.816 à 0.828 | 1.013 à 189.366 | 36.294 à 36.918 |
| MCP sur l'entrée standard | `/large` | 40.460 à 40.955 | 0.237 à 0.313 | 0.384 à 4.601 | 40.213 à 40.735 |

### Le playground dans la 0.1.23

Trois passes de la phase `playground`, avec 15 sessions.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 8.142 à 8.603 | 8.879 à 9.275 | 9.168 à 10.337 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 72.127 à 72.607 | 75.405 à 76.410 | 76.373 à 89.161 |
| Un aperçu inchangé | 2000 | 0.511 à 0.590 | 0.530 à 0.773 | 1.083 à 1.243 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 24.302 à 24.485 | 27.815 à 33.815 | 35.303 à 43.314 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.815 à 11.189 | 11.826 à 11.966 | 11.979 à 12.518 |
| Le premier aperçu après une réinitialisation | 15 | 70.851 à 72.585 | 72.543 à 85.809 | 72.552 à 86.312 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.374 à 0.389 | 0.448 à 0.462 | 0.863 à 1.019 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.314 à 23.693 | 26.668 à 30.857 | 32.359 à 35.304 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.8 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 97.1 à 97.2 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 129.9 à 130.0 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 144.9 à 145.1 MiB |
| Le playground lui-même avec 15 sessions | 1 | 29.5 à 29.6 MiB |

### Un projet avec une bibliothèque de crates.io dans la 0.1.23

Le projet du premier crate, `strsim` 0.11.1 depuis une source de répertoire : la phase `crates` de
la passe, avec la 0.1.23 seule. La même table de la 0.1.22 a été mesurée dans sa propre passe et se
trouve plus haut ; cette fois les deux n'ont pas tourné à tour de rôle.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 391.69 à 448.32 | 391.69 à 448.32 | 391.69 à 448.32 |
| Dont la préparation des dépendances, selon le journal | 1 | 383.00 à 439.00 | 383.00 à 439.00 | 383.00 à 439.00 |
| Les démarrages suivants sur le même projet | 4 | 114.85 à 125.31 | 116.30 à 127.26 | 116.30 à 127.26 |
| Dont la préparation des dépendances, selon le journal | 4 | 106.00 à 108.00 | 107.00 à 108.00 | 107.00 à 108.00 |
| Une requête inchangée | 2000 | 0.39 à 0.41 | 0.49 à 0.53 | 39.04 à 39.46 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 7.46 à 7.59 | 7.94 à 8.52 | 10.57 à 35.36 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 114.94 à 115.69 | 117.57 à 122.29 | 122.44 à 139.87 |

### Une installation neuve sous Linux dans la 0.1.23

Une installation neuve du checkout à `873a999`, trois exécutions : rustup, la toolchain, `cargo
install`, le premier démarrage puis les requêtes de deux pages.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.7 s | 0.8 s | 0.7 s |
| La toolchain, téléchargée et installée | 22.1 s | 20.4 s | 23.6 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 14.4 s | 14.1 s | 14.5 s |
| Taille de la commande installée | 2,532,928 octets | 2,532,880 octets | 2,533,016 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 18.16 s | 14.84 s | 19.23 s |
| Dont la préparation de la bibliothèque standard | 18.15 s | 14.82 s | 19.21 s |
| Taille du dossier de cache ensuite | 105,969,160 octets | 105,969,209 octets | 105,969,259 octets |
| Première requête après le premier démarrage, `/calculator` | 127.20 ms | 122.24 ms | 116.16 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 31.12 à 31.28 | 33.71 à 40.67 | 51.00 à 51.79 | 58.67 à 61.65 |
| Requête inchangée de la page préparée | 2000 | 0.290 à 0.297 | 0.359 à 0.393 | 0.373 à 0.495 | 0.499 à 0.549 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 5.990 à 6.253 | 6.658 à 7.301 | 22.735 à 23.389 | 24.411 à 31.303 |
| L'enregistrement lui-même | 200 | 0.075 à 0.086 | 0.135 à 3.618 | 0.144 à 0.153 | 0.198 à 0.245 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.101 à 6.343 | 6.964 à 11.959 | 22.895 à 23.504 | 24.500 à 31.429 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 6 ms | 9 à 10 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 93.2 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 161.0 à 161.7 MiB |  |

### Mémoire avec 24 pages dans la 0.1.23

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version.

| Après | 0.1.22, serveur | 0.1.23, serveur | 0.1.22, processus d'analyse | 0.1.23, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.4 MiB | 119.6 MiB | 126.1 MiB |
| la première modification de chaque page | 82.1 MiB | 82.5 MiB | 133.5 MiB | 134.9 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.8 MiB | 134.1 MiB | 135.0 MiB |

### Une requête qui échoue dans la 0.1.23

Des pages qui échouent à chaque requête à côté d'une qui répond, chacune demandée par la voie du
navigateur et par l'API HTTP, la 0.1.22 telle qu'installée et la 0.1.23 à tour de rôle, trois passes
avec `research/2026-12-19-0.1.23/errors.py` : 2,000 appels d'une page par passe, 200 de la dernière.
`fine` répond. `short` déborde dans une fonction que `run` appelle. `chained` déborde sous 100
appels imbriqués. `deep` s'appelle elle-même jusqu'à la limite de 1,000 appels. La table donne la
valeur la plus basse et la plus haute des trois passes ; les octets sont ceux de la réponse entière,
qui par l'API HTTP contient le membre `error` dans la 0.1.23.

Ces trois passes ont tourné pendant qu'un autre agent compilait sur la machine, à une charge moyenne
de 10.5 à 12.9 ; elles ont tourné une fois et ne sont pas une mesure d'une machine calme.

| Page | Voie | Statut | Octets, 0.1.22 | Octets, 0.1.23 | Médiane 0.1.22 | Médiane 0.1.23 | 0.1.23 p95 | Requêtes par seconde, 0.1.22 | Requêtes par seconde, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Navigateur : GET | 200 | 1 | 1 | 0.293 à 0.343 | 0.340 à 0.342 | 0.358 à 0.360 | 2282 à 3251 | 2666 à 2862 |
| `fine` | API HTTP : run | 200 | 314 | 314 | 0.302 à 0.364 | 0.304 à 0.363 | 0.371 à 0.378 | 2686 à 3172 | 2682 à 3066 |
| `short` | Navigateur : GET | 500 | 93 | 93 | 0.354 à 0.409 | 0.349 à 0.420 | 0.437 à 0.525 | 2397 à 2717 | 2340 à 2630 |
| `short` | API HTTP : run | 500 | 496 | 873 | 0.372 à 0.431 | 0.444 à 0.501 | 0.459 à 0.563 | 2262 à 2452 | 1617 à 2249 |
| `chained` | Navigateur : GET | 500 | 94 | 94 | 0.409 à 0.486 | 0.390 à 0.503 | 0.468 à 0.565 | 1912 à 2393 | 1555 à 2401 |
| `chained` | API HTTP : run | 500 | 501 | 2697 | 0.434 à 0.503 | 0.435 à 0.552 | 0.502 à 0.612 | 1583 à 2321 | 1432 à 2182 |
| `deep` | Navigateur : GET | 500 | 70 | 70 | 0.319 à 0.379 | 0.325 à 0.371 | 0.344 à 0.528 | 2588 à 3041 | 2471 à 2982 |
| `deep` | API HTTP : run | 500 | 388 | 2468 | 0.334 à 0.397 | 0.358 à 0.461 | 0.370 à 0.501 | 2003 à 2471 | 2154 à 2730 |

Les trois passes ont été répétées le même jour après la publication, avec la 0.1.22 telle
qu'installée et la compilation de release de la 0.1.23 du checkout, alors que rien d'autre de ce
projet ne tournait et qu'un processus d'un autre utilisateur occupait un cœur, à une charge moyenne
de 1.9 à 2.3 (`research/2026-12-19-0.1.23/measurement/errors-quiet.tsv`). C'est la mesure de cette
section ; le tableau ci-dessus reste tel qu'il a tourné.

| Page | Voie | Statut | Octets, 0.1.22 | Octets, 0.1.23 | Médiane 0.1.22 | Médiane 0.1.23 | 0.1.23 p95 | Requêtes par seconde, 0.1.22 | Requêtes par seconde, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Navigateur : GET | 200 | 1 | 1 | 0.290 à 0.344 | 0.344 à 0.345 | 0.361 à 0.363 | 2836 à 3317 | 2823 à 2831 |
| `fine` | API HTTP : run | 200 | 314 | 314 | 0.304 à 0.366 | 0.366 à 0.367 | 0.377 à 0.393 | 2671 à 3095 | 2638 à 2667 |
| `short` | Navigateur : GET | 500 | 93 | 93 | 0.410 à 0.442 | 0.417 à 0.422 | 0.437 à 0.444 | 2196 à 2392 | 2326 à 2335 |
| `short` | API HTTP : run | 500 | 496 | 873 | 0.432 à 0.439 | 0.446 à 0.447 | 0.458 à 0.468 | 2228 à 2273 | 2185 à 2195 |
| `chained` | Navigateur : GET | 500 | 94 | 94 | 0.409 à 0.425 | 0.444 à 0.452 | 0.468 à 0.485 | 2315 à 2491 | 2173 à 2268 |
| `chained` | API HTTP : run | 500 | 501 | 2697 | 0.382 à 0.448 | 0.422 à 0.491 | 0.500 à 0.509 | 2184 à 2445 | 2046 à 2223 |
| `deep` | Navigateur : GET | 500 | 70 | 70 | 0.318 à 0.389 | 0.330 à 0.413 | 0.362 à 0.430 | 2546 à 3079 | 2375 à 2928 |
| `deep` | API HTTP : run | 500 | 388 | 2468 | 0.334 à 0.408 | 0.364 à 0.454 | 0.397 à 0.580 | 2390 à 2920 | 2164 à 2653 |

## 0.1.22

Mesuré le 2026-12-19 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.21.
Ce qui a changé concerne la préparation des dépendances d'un projet et ce qui en est surveillé : un
workspace peut avoir des membres, le manifeste de chaque membre est surveillé par ses octets et les
dossiers que liste un motif par les noms qu'ils contiennent, et le manifeste d'une bibliothèque
locale est surveillé sans suivre de lien. Le chemin d'une requête vers une page n'a pas changé. La
0.1.22 est comparée à la 0.1.21 telle qu'installée depuis crates.io, à tour de rôle dans le
benchmark et dans les phases `pause` et `pages`, où `measure.py` lance les deux programmes, à tour
de rôle encore dans la phase `crates`, avec `side.py`, et à tour de rôle sur un projet de cinq
bibliothèques locales, comme dépendances de chemin et comme membres d'un workspace, avec
`members.py`.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,471,544 octets, la compilation du commit `8886800` |
| Comparé avec | `rusterpret` 0.1.21 tel qu'installé depuis crates.io, 2,407,208 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe de `measure.py` le 2026-12-19 de 08:06 à 09:00, avec un seuil de 2.0 au lieu de 0.9, parce qu'un processus d'un autre utilisateur a occupé un processeur tout le temps. Les 30 attentes ont atteint le seuil, la plus longue après 115 secondes |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque phase a été mesurée avec `measure.py` du dépôt sur le commit `8886800`, depuis un arbre de
travail à part dans lequel rien n'a été modifié ; les commits suivants ne changent que des tests et
des documents. Chaque tableau donne la valeur la plus basse et la plus haute de trois passes, en
millisecondes sauf indication contraire d'une colonne, sauf le tableau de la mise en place unique,
avec une valeur par passe, le tableau de la phase `pause`, avec 15 démarrages par ligne, celui des
24 pages, avec une passe par version, et les tableaux du workspace, avec la médiane et le 95e
centile de 20 tours. Les bibliothèques préparées ont été retirées du cache de pages avant chaque
passe du benchmark. Les phases `written`, `older_written`, `reread`, `starts`, `long` et `endurance`
n'ont pas été lancées. Deux passes antérieures ne sont pas utilisées : l'une commencée sur un état
antérieur à la dernière correction du premier candidat, et l'autre commencée sur `2dc276b` et
arrêtée au bout de dix minutes, quand les constats de la revue sont arrivés. La sortie brute est
dans `research/2026-12-17-0.1.22/measurement/`.

### Requêtes dans la 0.1.22

Le benchmark de `tests/acceptance.rs`, trois passes contre la 0.1.21 et trois contre la 0.1.22, à
tour de rôle. Le processus d'un autre utilisateur a occupé un processeur pendant toute la passe, de
la même façon pour les deux programmes. Chaque ligne des deux tableaux recouvre ce que l'autre
programme a montré. Parmi les pages des tests ci-dessous, deux sortent de ce cadre : `system.rs` a
pris 0.520 à 0.535 ms avec la 0.1.22 contre 0.498 à 0.506 ms, et `doubled.rs` 0.146 à 0.159 ms
contre 0.161 à 0.194 ms. D'où cela vient n'a pas été examiné.

| Mesure | Échantillons par exécution | Médiane 0.1.21 | 0.1.21 p95 | Médiane 0.1.22 | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.853 à 7.197 | 9.887 à 9.999 | 6.871 à 7.383 | 8.037 à 11.062 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 35.894 à 38.257 | 51.556 à 54.234 | 36.406 à 37.157 | 37.418 à 52.146 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.158 à 0.199 | 0.213 à 0.246 | 0.161 à 0.192 | 0.225 à 0.254 |
| Requête après une modification, programme de 7 lignes | 300 | 6.571 à 6.807 | 7.519 à 10.350 | 6.437 à 6.799 | 9.474 à 10.310 |
| Requête après une modification, programme de 59 lignes | 300 | 8.152 à 8.496 | 9.181 à 10.976 | 8.359 à 8.445 | 9.642 à 12.253 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.354 à 10.465 | 11.361 à 16.127 | 10.419 à 10.498 | 15.622 à 17.307 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.751 à 40.403 | 47.171 à 49.568 | 36.289 à 37.036 | 43.308 à 49.161 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.446 à 25.784 | 32.803 à 33.330 | 25.424 à 25.640 | 27.121 à 36.657 |
| Requête `fib(27)`, interprétée | 30 | 33.666 à 33.742 | 34.721 à 42.092 | 33.457 à 34.684 | 35.042 à 51.382 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.591 à 0.621 | 0.600 à 0.628 | 0.598 à 0.612 | 0.603 à 0.622 |
| Requête arrêtée par la limite de pas | 10 | 518.002 à 525.340 | 529.269 à 546.284 | 524.937 à 528.720 | 528.977 à 549.008 |

| Mesure | Échantillons par exécution | Médiane 0.1.21 | 0.1.21 p95 | Médiane 0.1.22 | 0.1.22 p95 | Plus haute 0.1.22 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 57.044 à 66.915 | 67.049 à 78.260 | 56.255 à 66.617 | 67.256 à 67.349 | 78.352 à 89.813 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.422 à 0.425 | 0.502 à 0.717 | 0.394 à 0.431 | 0.502 à 0.738 | 0.939 à 1.390 |
| Liste lue depuis le stockage | 300 | 0.383 à 0.424 | 0.435 à 0.679 | 0.381 à 0.433 | 0.408 à 0.774 | 0.428 à 0.825 |

La première requête après une pause, 15 démarrages par ligne.

| Pause avant la première requête | Médiane 0.1.21 | Plus basse et plus haute 0.1.21 | Médiane 0.1.22 | Plus basse et plus haute 0.1.22 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 37.1 | 35.3 à 977.4 | 36.8 | 35.3 à 52.6 |
| 0.2 seconde | 27.0 | 25.8 à 40.2 | 27.0 | 24.8 à 44.2 |
| 0.5 seconde | 27.5 | 26.0 à 39.7 | 27.3 | 25.9 à 37.3 |
| 1.0 seconde | 26.8 | 25.4 à 43.3 | 27.7 | 26.1 à 43.2 |

### Pages ordinaires dans la 0.1.22

Les pages des tests, chacune demandée 2,000 fois.

| Programme | Lignes | Pas par requête, 0.1.21 | Pas par requête, 0.1.22 | Médiane 0.1.21 | Médiane 0.1.22 | 0.1.22 p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.161 à 0.194 | 0.146 à 0.159 | 0.161 à 0.225 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.213 à 0.232 | 0.222 à 0.259 | 0.319 à 0.336 | 0.33 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9957 | 9957 | 0.318 à 0.353 | 0.325 à 0.361 | 0.561 à 0.583 | 0.49 à 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.386 à 0.423 | 0.380 à 0.463 | 0.646 à 0.683 | 1.31 à 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.370 à 0.458 | 0.373 à 0.380 | 0.621 à 0.643 | 1.67 à 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.459 à 0.535 | 0.459 à 0.504 | 0.558 à 0.816 | 1.87 à 1.90 |
| `system.rs` | 101 | 39664 à 39976 | 39692 à 39949 | 0.498 à 0.506 | 0.520 à 0.535 | 0.569 à 0.606 | 1.31 à 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.840 à 0.853 | 0.828 à 0.880 | 0.922 à 1.014 | 4.56 à 4.58 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 à 1.116 | 1.060 à 1.107 | 1.157 à 1.222 | 5.38 à 5.52 |
| `math.rs` | 189 | 392548 | 392548 | 3.390 à 3.423 | 3.407 à 3.439 | 3.540 à 3.678 | 24.59 à 25.73 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 à 9.133 | 9.041 à 9.131 | 10.201 à 10.674 | 82.62 à 84.52 |

### Le même appel par quatre voies dans la 0.1.22

Trois passes de la phase `interface` avec la 0.1.22 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.309 à 0.402 | 0.374 à 0.472 | 0.624 à 0.865 |
| API HTTP : run | `/small` | 8 | 2000 | 0.383 à 0.438 | 0.433 à 0.492 | 0.684 à 0.868 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.391 à 0.434 | 0.439 à 0.470 | 0.665 à 0.698 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.115 à 0.124 | 0.123 à 0.208 | 0.145 à 0.259 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.567 à 0.645 | 0.606 à 0.717 | 1.032 à 1.230 |
| API HTTP : run | `/large` | 196 | 2000 | 0.621 à 0.623 | 0.684 à 0.704 | 1.363 à 1.437 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.643 à 0.645 | 0.685 à 0.731 | 1.105 à 1.442 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.303 à 0.315 | 0.562 à 0.612 | 0.674 à 0.726 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.058 à 7.358 | 0.093 à 0.137 | 0.219 à 19.331 | 6.946 à 7.222 |
| API HTTP | `/small` | 7.208 à 7.703 | 0.390 à 0.527 | 0.713 à 27.342 | 6.761 à 7.180 |
| MCP sur HTTP | `/small` | 7.294 à 7.827 | 0.420 à 0.555 | 0.765 à 24.108 | 6.836 à 7.276 |
| MCP sur l'entrée standard | `/small` | 6.877 à 6.943 | 0.113 à 0.141 | 0.216 à 21.485 | 6.731 à 6.808 |
| Navigateur | `/large` | 37.109 à 40.163 | 0.169 à 0.218 | 0.274 à 13.112 | 36.902 à 40.003 |
| API HTTP | `/large` | 37.730 à 37.792 | 0.794 à 0.807 | 1.017 à 1.067 | 36.926 à 36.991 |
| MCP sur HTTP | `/large` | 37.642 à 37.695 | 0.825 à 0.844 | 1.107 à 1.123 | 36.803 à 36.854 |
| MCP sur l'entrée standard | `/large` | 39.999 à 40.883 | 0.233 à 0.248 | 0.367 à 0.393 | 39.752 à 40.604 |

### Le playground dans la 0.1.22

Trois passes de la phase `playground`, avec 15 sessions.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 7.824 à 8.561 | 8.735 à 9.169 | 9.367 à 12.329 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 72.120 à 73.890 | 74.956 à 80.525 | 76.139 à 87.619 |
| Un aperçu inchangé | 2000 | 0.501 à 0.562 | 0.536 à 0.783 | 0.974 à 1.185 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 23.928 à 24.410 | 27.844 à 32.735 | 35.027 à 35.133 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.745 à 11.183 | 11.599 à 11.682 | 11.796 à 12.248 |
| Le premier aperçu après une réinitialisation | 15 | 71.916 à 72.219 | 73.809 à 80.713 | 73.928 à 83.649 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.381 à 0.439 | 0.478 à 0.536 | 0.908 à 1.012 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.426 à 23.804 | 30.145 à 33.936 | 34.796 à 91.545 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.7 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.9 à 97.0 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 129.6 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 144.4 à 144.7 MiB |
| Le playground lui-même avec 15 sessions | 1 | 29.5 MiB |

### Un projet avec une bibliothèque de crates.io dans la 0.1.22

Le projet du premier crate, `strsim` 0.11.1 depuis une source de répertoire. Les deux programmes à
tour de rôle sur le même projet avec `side.py`, trois passes chacun sur `8886800`. Un démarrage
ultérieur prend 118.69 à 130.03 ms avec la 0.1.22 contre 115.96 à 125.19 ms avec la 0.1.21, la
première requête après un changement de `Cargo.toml` 115.19 à 116.92 ms contre 115.45 à 116.24 ms,
une requête inchangée 0.42 à 0.52 ms contre 0.42 à 0.50 ms, et la première requête après un
changement de la page 7.39 à 7.54 ms contre 7.49 à 7.63 ms. Le premier démarrage n'a pas été comparé
: dans les passes de `side.py`, les dossiers de la 0.1.21 avaient déjà servi. Le tableau ci-dessous
est la phase `crates` de la passe, avec la 0.1.22 seule.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 353.85 à 412.83 | 353.85 à 412.83 | 353.85 à 412.83 |
| Dont la préparation des dépendances, selon le journal | 1 | 344.00 à 403.00 | 344.00 à 403.00 | 344.00 à 403.00 |
| Les démarrages suivants sur le même projet | 4 | 117.32 à 124.30 | 124.83 à 126.77 | 124.83 à 126.77 |
| Dont la préparation des dépendances, selon le journal | 4 | 107.00 à 109.00 | 108.00 à 118.00 | 108.00 à 118.00 |
| Une requête inchangée | 2000 | 0.41 à 0.42 | 0.49 à 0.59 | 39.83 à 57.33 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 7.37 à 7.63 | 8.17 à 8.65 | 11.73 à 30.60 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 115.23 à 115.81 | 117.92 à 131.86 | 118.14 à 133.34 |

### Une installation neuve sous Linux dans la 0.1.22

Une installation neuve du checkout sur `8886800`, trois passes : rustup, la toolchain,
`cargo install`, le premier démarrage puis les requêtes de deux pages.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.6 s | 0.6 s | 0.7 s |
| La toolchain, téléchargée et installée | 39.5 s | 19.2 s | 21.6 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 13.8 s | 13.8 s | 13.9 s |
| Taille de la commande installée | 2,476,080 octets | 2,476,256 octets | 2,476,160 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 15.55 s | 15.65 s | 15.15 s |
| Dont la préparation de la bibliothèque standard | 15.54 s | 15.63 s | 15.14 s |
| Taille du dossier de cache ensuite | 105,983,891 octets | 105,983,721 octets | 105,983,641 octets |
| Première requête après le premier démarrage, `/calculator` | 117.09 ms | 115.24 ms | 113.51 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 31.09 à 31.79 | 32.67 à 40.33 | 49.10 à 51.26 | 51.79 à 54.98 |
| Requête inchangée de la page préparée | 2000 | 0.278 à 0.292 | 0.355 à 0.391 | 0.448 à 0.506 | 0.562 à 0.634 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.029 à 6.226 | 6.769 à 7.853 | 22.700 à 23.007 | 23.750 à 26.983 |
| L'enregistrement lui-même | 200 | 0.081 à 0.082 | 0.147 à 27.415 | 0.138 à 0.159 | 0.210 à 0.258 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.133 à 6.350 | 6.902 à 33.974 | 22.842 à 23.190 | 24.210 à 27.245 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 93.0 à 93.1 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 160.8 à 161.1 MiB |  |

### Mémoire avec 24 pages dans la 0.1.22

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version.

| Après | 0.1.21, serveur | 0.1.22, serveur | 0.1.21, processus d'analyse | 0.1.22, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 27.2 MiB | 27.2 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 117.9 MiB | 126.5 MiB |
| la première modification de chaque page | 82.1 MiB | 82.1 MiB | 132.6 MiB | 130.6 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 133.8 MiB | 133.8 MiB |

### Un workspace avec des membres dans la 0.1.22

Une page et cinq bibliothèques locales en chaîne, chacune utilisant la suivante, avec
`research/2026-12-17-0.1.22/members.py` : quatre serveurs à tour de rôle pendant 20 tours, l'ordre
inversé à chaque tour. Chaque tour démarre le serveur avec la bibliothèque standard préparée,
demande une fois, demande 50 fois de plus, change la feuille de la chaîne et demande de nouveau ;
chaque réponse est vérifiée. Le premier tableau a les bibliothèques comme dépendances de chemin sans
`[workspace]`, avec la 0.1.21 et avec la 0.1.22. Une requête inchangée prend 0.02 ms de plus avec la
0.1.22 : pour le manifeste de chaque bibliothèque locale, le serveur demande désormais s'il s'agit
d'un lien avant de le lire. Le second tableau est la 0.1.22 seule : les mêmes cinq bibliothèques
nommées comme membres, puis avec 200 dossiers de plus contenant chacun un paquet sous `m/`, pris par
le motif `m/*`. Dans sa dernière ligne, un membre arrive, dans `members` sous la première forme et
comme nouveau dossier sous le motif sous la seconde. Avec 205 membres, une requête inchangée prend
5.02 ms là où elle prend 0.72 ms avec cinq : avant chaque requête, le serveur lit le manifeste de
chaque membre et les noms dans le dossier du motif, environ 0.02 ms par membre, si bien qu'un
changement est vu quoi que disent son heure et sa longueur. C'est le prix de la décision de ne pas
se fier à l'heure d'un fichier, et chaque requête d'un tel projet le paie.

| Mesure | 0.1.21 médiane | 0.1.21 p95 | 0.1.22 médiane | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un démarrage avec la bibliothèque standard préparée, jusqu'à l'affichage de l'adresse | 313.30 | 678.10 | 312.62 | 320.45 |
| La première requête ensuite | 73.88 | 86.70 | 76.87 | 96.45 |
| Une requête inchangée (médiane de 50 par tour) | 0.61 | 0.65 | 0.63 | 0.67 |
| La première requête après un changement dans la feuille | 41.87 | 46.12 | 43.21 | 46.17 |

| Mesure | cinq membres, médiane | cinq membres, p95 | 205 membres par un motif, médiane | 205 membres par un motif, p95 |
| --- | ---: | ---: | ---: | ---: |
| Un démarrage avec la bibliothèque standard préparée, jusqu'à l'affichage de l'adresse | 262.75 | 270.60 | 627.76 | 644.21 |
| La première requête ensuite | 75.02 | 89.94 | 80.41 | 92.30 |
| Une requête inchangée (médiane de 50 par tour) | 0.72 | 0.78 | 5.02 | 5.10 |
| La première requête après un changement dans la feuille | 45.39 | 51.06 | 51.99 | 66.47 |
| La première requête après l'arrivée d'un membre | 387.24 | 422.26 | 932.80 | 979.90 |


## 0.1.21

Mesuré le 2026-12-17 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.20.
Ce qui a changé concerne la préparation des dépendances d'un projet : la copie du projet sur
laquelle cargo travaille contient les manifestes des bibliothèques qui ne sont pas compilées, et un
lockfile qui nomme un paquet local que le plan de cargo ne contient pas est donné à cargo une fois
de plus. Le chemin d'une requête n'a pas changé. La 0.1.21 est comparée à la 0.1.20 telle
qu'installée depuis crates.io, à tour de rôle dans le benchmark et dans les phases `pause` et
`pages`, où `measure.py` lance les deux programmes, à tour de rôle encore dans la phase `crates`,
avec `side.py`, et à tour de rôle sur un projet de cinq bibliothèques locales, avec `five.py`.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,406,480 octets, la compilation du commit `1b94b9c` |
| Comparé avec | `rusterpret` 0.1.20 tel qu'installé depuis crates.io, 2,395,712 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe de `measure.py` le 2026-12-17 de 14:38 à 15:34, avec un seuil de 2.0 au lieu de 0.9, parce qu'un processus d'un autre utilisateur a occupé un processeur tout le temps. Les 30 attentes ont atteint le seuil, la plus longue après 235 secondes |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque phase a été mesurée avec `measure.py` du dépôt sur le commit `1b94b9c`, depuis un arbre de
travail à part dans lequel rien n'a été modifié ; les commits suivants changent des tests, des
documents et une vérification pour une bibliothèque non compilée, qui ne tourne que lorsque
l'interface est active et que les projets mesurés n'atteignent pas. Chaque tableau donne la valeur
la plus basse et la plus haute de trois passes, en millisecondes sauf indication contraire d'une
colonne, sauf le tableau de la mise en place unique, avec une valeur par passe, le tableau de la
phase `pause`, avec 15 démarrages par ligne, celui des 24 pages, avec une passe par version, et les
tableaux des cinq bibliothèques, avec la médiane et le 95e centile de 20 tours. Les bibliothèques
préparées ont été retirées du cache de pages avant chaque passe du benchmark. Les phases `written`,
`older_written`, `reread`, `starts`, `long` et `endurance` n'ont pas été lancées. Une passe
antérieure sur `057cfb3` et une autre commencée sur `52dc7f1` ne sont pas utilisées : la première
mesurait une forme de la vérification du lockfile qui a été changée ensuite, et le programme se
nommait 0.1.20 dans les deux. La sortie brute est dans `research/2026-12-17-0.1.21/measurement/`.

### Requêtes dans la 0.1.21

Le benchmark de `tests/acceptance.rs`, trois passes contre la 0.1.20 et trois contre la 0.1.21, à
tour de rôle. Le processus d'un autre utilisateur a occupé un processeur pendant toute la passe, de
la même façon pour les deux programmes. Deux lignes sortent de ce que l'autre programme a montré :
la requête arrêtée par la limite de pas, 525.09 à 529.08 ms avec la 0.1.21 contre 519.88 à 522.57
ms, environ un pour cent, et l'une des trois passes de la première requête d'un processus neuf,
47.60 ms contre 36.53 à 37.70 ms, alors que les deux autres ont donné 36.21 et 36.72 ms. Mesuré de
nouveau avec quatre programmes à tour de rôle, une compilation de la 0.1.20 dans le checkout est
aussi lente que la 0.1.21, et seul le programme que construit `cargo install` est plus rapide : le
même code source, un autre programme. Quelle propriété de cette compilation est en cause n'a pas été
déterminé. Toutes les autres lignes se recouvrent.

| Mesure | Échantillons par exécution | Médiane 0.1.20 | 0.1.20 p95 | Médiane 0.1.21 | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.895 à 7.087 | 8.344 à 10.989 | 7.012 à 7.298 | 7.596 à 8.448 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 36.534 à 37.697 | 51.165 à 56.859 | 36.210 à 47.597 | 52.267 à 61.938 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.162 à 0.189 | 0.221 à 0.236 | 0.172 à 0.193 | 0.195 à 0.245 |
| Requête après une modification, programme de 7 lignes | 300 | 6.635 à 6.717 | 7.405 à 9.011 | 6.477 à 6.667 | 7.076 à 8.016 |
| Requête après une modification, programme de 59 lignes | 300 | 8.287 à 8.437 | 9.081 à 11.460 | 8.204 à 8.379 | 8.698 à 9.336 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.434 à 10.555 | 15.129 à 15.850 | 10.437 à 10.521 | 11.236 à 15.896 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.139 à 40.515 | 42.525 à 49.423 | 36.715 à 37.000 | 46.216 à 49.979 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.604 à 25.667 | 28.984 à 33.986 | 25.496 à 25.677 | 31.748 à 34.962 |
| Requête `fib(27)`, interprétée | 30 | 33.572 à 33.750 | 34.759 à 35.193 | 33.711 à 34.032 | 34.769 à 35.234 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.644 à 0.686 | 0.652 à 0.694 | 0.659 à 0.673 | 0.667 à 0.679 |
| Requête arrêtée par la limite de pas | 10 | 519.882 à 522.571 | 525.387 à 531.588 | 525.086 à 529.079 | 532.792 à 538.764 |

| Mesure | Échantillons par exécution | Médiane 0.1.20 | 0.1.20 p95 | Médiane 0.1.21 | 0.1.21 p95 | Plus haute 0.1.21 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 66.654 à 67.048 | 67.400 à 67.469 | 66.963 à 67.052 | 67.260 à 67.575 | 68.775 à 85.237 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.392 à 0.409 | 0.515 à 0.709 | 0.390 à 0.435 | 0.694 à 0.717 | 0.932 à 1.132 |
| Liste lue depuis le stockage | 300 | 0.383 à 0.391 | 0.669 à 0.683 | 0.390 à 0.437 | 0.678 à 0.705 | 0.725 à 0.794 |

La première requête après une pause, 15 démarrages par ligne.

| Pause avant la première requête | Médiane 0.1.20 | Plus basse et plus haute 0.1.20 | Médiane 0.1.21 | Plus basse et plus haute 0.1.21 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 35.7 | 35.1 à 1089.6 | 37.7 | 35.4 à 56.8 |
| 0.2 seconde | 26.6 | 25.7 à 40.4 | 27.0 | 25.9 à 43.5 |
| 0.5 seconde | 27.1 | 25.4 à 40.4 | 27.3 | 26.1 à 40.4 |
| 1.0 seconde | 27.7 | 26.1 à 41.0 | 27.0 | 26.0 à 37.3 |

### Pages ordinaires dans la 0.1.21

Les pages des tests, chacune demandée 2,000 fois.

| Programme | Lignes | Pas par requête, 0.1.20 | Pas par requête, 0.1.21 | Médiane 0.1.20 | Médiane 0.1.21 | 0.1.21 p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.147 à 0.176 | 0.147 à 0.172 | 0.208 à 0.221 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 à 0.226 | 0.236 à 0.254 | 0.300 à 0.343 | 0.33 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9957 | 9957 | 0.316 à 0.374 | 0.332 à 0.353 | 0.411 à 0.581 | 0.52 à 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.377 à 0.389 | 0.391 à 0.432 | 0.475 à 0.653 | 1.37 à 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 à 0.383 | 0.378 à 0.425 | 0.490 à 0.644 | 1.65 à 1.69 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 à 0.463 | 0.449 à 0.480 | 0.519 à 0.809 | 1.94 à 1.97 |
| `system.rs` | 101 | 39824 à 39901 | 39755 à 39915 | 0.497 à 0.531 | 0.499 à 0.503 | 0.562 à 0.875 | 1.33 à 1.36 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 à 0.842 | 0.845 à 0.858 | 0.911 à 0.980 | 4.71 à 4.77 |
| `collections.rs` | 127 | 130905 | 130905 | 1.045 à 1.100 | 1.075 à 1.133 | 1.115 à 1.212 | 5.49 à 5.64 |
| `math.rs` | 189 | 392548 | 392548 | 3.281 à 3.412 | 3.439 à 3.497 | 3.554 à 4.435 | 26.40 à 27.10 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.937 à 9.375 | 9.100 à 9.211 | 10.414 à 10.669 | 86.05 à 87.35 |

### Le même appel par quatre voies dans la 0.1.21

Trois passes de la phase `interface` avec la 0.1.21 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.312 à 0.392 | 0.375 à 0.452 | 0.603 à 0.804 |
| API HTTP : run | `/small` | 8 | 2000 | 0.370 à 0.412 | 0.408 à 0.460 | 0.572 à 0.939 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.394 à 0.437 | 0.446 à 0.487 | 0.625 à 1.013 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.101 à 0.115 | 0.109 à 0.123 | 0.142 à 0.605 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.573 à 0.634 | 0.613 à 0.674 | 1.023 à 1.132 |
| API HTTP : run | `/large` | 196 | 2000 | 0.619 à 0.684 | 0.706 à 0.912 | 1.143 à 1.449 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.645 à 0.649 | 0.697 à 0.723 | 1.202 à 1.368 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.302 à 0.316 | 0.570 à 0.687 | 0.693 à 0.800 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.237 à 7.273 | 0.123 à 0.133 | 0.235 à 2.292 | 7.106 à 7.143 |
| API HTTP | `/small` | 7.401 à 7.632 | 0.382 à 0.512 | 0.705 à 75.808 | 6.893 à 7.130 |
| MCP sur HTTP | `/small` | 7.356 à 7.758 | 0.405 à 0.543 | 0.598 à 0.795 | 6.949 à 7.198 |
| MCP sur l'entrée standard | `/small` | 6.720 à 6.945 | 0.123 à 0.158 | 5.354 à 20.347 | 6.574 à 6.786 |
| Navigateur | `/large` | 36.709 à 37.914 | 0.185 à 0.218 | 0.300 à 0.517 | 36.575 à 37.674 |
| API HTTP | `/large` | 37.050 à 37.529 | 0.744 à 0.817 | 1.024 à 1.060 | 36.310 à 36.714 |
| MCP sur HTTP | `/large` | 37.022 à 37.529 | 0.799 à 0.850 | 1.106 à 1.134 | 36.185 à 36.643 |
| MCP sur l'entrée standard | `/large` | 38.033 à 41.075 | 0.232 à 0.238 | 0.408 à 0.491 | 37.813 à 40.840 |

### Le playground dans la 0.1.21

Trois passes de la phase `playground`, avec 15 sessions.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 8.385 à 8.601 | 8.898 à 8.989 | 8.996 à 11.163 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 71.702 à 72.650 | 73.097 à 82.297 | 73.230 à 85.603 |
| Un aperçu inchangé | 2000 | 0.509 à 0.540 | 0.538 à 0.703 | 0.983 à 1.167 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 24.021 à 24.283 | 27.346 à 33.071 | 36.305 à 37.401 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.760 à 11.129 | 11.313 à 12.233 | 11.637 à 12.383 |
| Le premier aperçu après une réinitialisation | 15 | 72.202 à 73.132 | 83.564 à 89.548 | 86.590 à 90.358 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.364 à 0.438 | 0.461 à 0.513 | 0.894 à 0.946 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.257 à 23.578 | 26.620 à 29.721 | 34.987 à 36.276 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.6 à 32.7 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.9 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 129.5 à 129.6 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 144.5 à 144.7 MiB |
| Le playground lui-même avec 15 sessions | 1 | 29.5 MiB |

### Un projet avec une bibliothèque de crates.io dans la 0.1.21

Le projet du premier crate, `strsim` 0.11.1 depuis une source de répertoire. Les deux programmes à
tour de rôle sur le même projet avec `side.py`, trois passes chacun sur `1b94b9c`. Un démarrage
ultérieur prend 117.75 à 127.34 ms avec la 0.1.21 contre 115.45 à 124.78 ms avec la 0.1.20, le
premier démarrage 372.03 ms contre 384.66 ms, les médianes de 10 démarrages à tour de rôle avec
`first.py`, chacun avec un dossier de cache et un cargo home qui ne contiennent rien du projet (dans
les passes de `side.py`, les dossiers de la 0.1.20 avaient déjà servi, et son premier démarrage n'y
est pas comparable), la première requête après un changement de `Cargo.toml` 115.17 à 115.94 ms
contre 114.77 à 115.42 ms, une requête inchangée 0.42 à 0.44 ms contre 0.43 à 0.58 ms, et la
première requête après un changement de la page 7.33 à 7.53 ms contre 7.41 à 7.67 ms. Le tableau
ci-dessous est la phase `crates` de la passe, avec la 0.1.21 seule.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 391.26 à 411.86 | 391.26 à 411.86 | 391.26 à 411.86 |
| Dont la préparation des dépendances, selon le journal | 1 | 382.00 à 403.00 | 382.00 à 403.00 | 382.00 à 403.00 |
| Les démarrages suivants sur le même projet | 4 | 115.42 à 125.31 | 123.43 à 130.52 | 123.43 à 130.52 |
| Dont la préparation des dépendances, selon le journal | 4 | 106.00 à 109.00 | 107.00 à 111.00 | 107.00 à 111.00 |
| Une requête inchangée | 2000 | 0.40 à 0.42 | 0.49 à 0.54 | 38.36 à 40.10 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 7.32 à 7.54 | 8.19 à 8.76 | 11.58 à 27.19 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 115.02 à 115.33 | 117.08 à 119.64 | 117.58 à 135.89 |

### Une installation neuve sous Linux dans la 0.1.21

Une installation neuve du checkout sur `1b94b9c`, trois passes : rustup, la toolchain,
`cargo install`, le premier démarrage puis les requêtes de deux pages.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.9 s | 0.6 s | 0.6 s |
| La toolchain, téléchargée et installée | 43.0 s | 19.6 s | 19.3 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 13.3 s | 13.3 s | 13.5 s |
| Taille de la commande installée | 2,410,840 octets | 2,410,824 octets | 2,410,904 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.79 s | 14.55 s | 15.97 s |
| Dont la préparation de la bibliothèque standard | 14.77 s | 14.53 s | 15.95 s |
| Taille du dossier de cache ensuite | 105,980,121 octets | 105,979,839 octets | 105,979,937 octets |
| Première requête après le premier démarrage, `/calculator` | 115.24 ms | 114.18 ms | 121.45 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.69 à 31.08 | 31.79 à 33.77 | 48.70 à 49.99 | 54.58 à 57.53 |
| Requête inchangée de la page préparée | 2000 | 0.286 à 0.290 | 0.354 à 0.393 | 0.389 à 0.506 | 0.509 à 0.576 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.124 à 6.350 | 6.920 à 8.835 | 22.472 à 22.824 | 24.160 à 31.382 |
| L'enregistrement lui-même | 200 | 0.086 à 0.164 | 0.145 à 488.640 | 0.081 à 0.149 | 0.229 à 0.251 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.269 à 6.557 | 7.126 à 498.553 | 22.658 à 22.947 | 24.418 à 31.544 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 93.1 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 152.1 à 162.2 MiB |  |

### Mémoire avec 24 pages dans la 0.1.21

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version.

| Après | 0.1.20, serveur | 0.1.21, serveur | 0.1.20, processus d'analyse | 0.1.21, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 27.2 MiB | 26.9 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 121.2 MiB | 125.8 MiB |
| la première modification de chaque page | 82.1 MiB | 82.1 MiB | 124.3 MiB | 131.4 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 124.8 MiB | 133.8 MiB |

### Un projet de cinq bibliothèques locales dans la 0.1.21

Une page et cinq bibliothèques locales en chaîne, chacune utilisant la suivante, avec
`research/2026-12-17-0.1.21/measurement/five.py` : les deux programmes à tour de rôle pendant 20
tours, l'ordre inversé à chaque tour. Chaque tour démarre le serveur avec la bibliothèque standard
préparée, demande une fois, demande 50 fois de plus, change la feuille de la chaîne et demande de
nouveau ; chaque réponse est vérifiée. Dans le second tableau, la page nomme en plus un crate d'une
source de répertoire sous `cfg(windows)`, si bien que le lockfile nomme un paquet dont cette cible
n'a pas besoin. Une forme antérieure de la 0.1.21 interrogeait cargo une fois de plus pour un tel
lockfile et y démarrait en 344.11 ms contre 317.11 ms avec la 0.1.20, les médianes de 20 tours avec
une compilation de cette forme à côté des deux ; la forme publiée n'interroge que pour un paquet
local. Trois passes du premier tableau ont donné, pour la première requête après un changement dans
la feuille, une médiane de 41.88 à 45.29 ms avec la 0.1.21 et de 42.03 à 45.05 ms avec la 0.1.20 ;
le tableau est la première passe.

| Mesure | 0.1.20 médiane | 0.1.20 p95 | 0.1.21 médiane | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un démarrage avec la bibliothèque standard préparée, jusqu'à l'affichage de l'adresse | 310.08 | 318.08 | 310.19 | 316.73 |
| La première requête ensuite | 73.09 | 83.85 | 73.75 | 90.87 |
| Une requête inchangée (médiane de 50 par tour) | 0.61 | 0.62 | 0.61 | 0.62 |
| La première requête après un changement dans la feuille | 42.14 | 45.60 | 45.29 | 49.35 |

| Mesure | 0.1.20 médiane | 0.1.20 p95 | 0.1.21 médiane | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un démarrage avec la bibliothèque standard préparée, jusqu'à l'affichage de l'adresse | 317.98 | 322.16 | 316.98 | 347.46 |
| La première requête ensuite | 72.96 | 88.95 | 73.10 | 88.05 |
| Une requête inchangée (médiane de 50 par tour) | 0.62 | 0.63 | 0.62 | 0.69 |
| La première requête après un changement dans la feuille | 42.55 | 46.49 | 42.32 | 45.89 |


### Cinq bibliothèques locales sur un Mac dans la 0.1.21

Mesuré par l'agent « Rusterpret Debugger » sur un MacBook avec Apple M5 Max et macOS 27.3, sur
batterie, avec une copie de `five.py` adaptée à macOS : la compilation du commit `0b3970f` à côté
d'une compilation de la 0.1.20, 20 paires à tour de rôle, la médiane et le 95e centile en
millisecondes. Le démarrage est le temps depuis avant le lancement du programme jusqu'à la première
réponse complète. Une seconde série avec un projet qui n'avait pas été préparé auparavant a donné
pour le démarrage 1076.69 et 1086.47 ms contre 1078.42 et 1103.29 ms. L'extrait de l'archive est
dans `research/2026-12-17-0.1.21/mac-0b3970f/`.

| Mesure | 0.1.20 médiane | 0.1.20 p95 | 0.1.21 médiane | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un démarrage, jusqu'à la première réponse complète | 1068.33 | 1123.30 | 1068.28 | 1072.62 |
| Une requête inchangée | 0.38 | 0.40 | 0.38 | 0.38 |
| La première requête après un changement dans la feuille | 20.71 | 21.80 | 20.21 | 21.40 |

## 0.1.20

Mesuré le 2026-12-17 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.19.
Ce qui a changé : les appels du compilateur par cargo passent par Rusterpret comme `RUSTC_WRAPPER`,
chacun de ces appels lance donc d'abord Rusterpret, et les réglages d'une page et d'une bibliothèque
locale viennent des appels enregistrés. Cela concerne la préparation des dépendances d'un projet, à
un démarrage et après une modification de `Cargo.toml` ou d'une configuration ; le chemin d'une
requête n'a pas changé. Le premier démarrage avec un cache vide, qui prépare la bibliothèque
standard, a pris 15.11 s avec la 0.1.20 et 14.83 s avec la 0.1.19 (avec le premier candidat
`30814c8`), un démarrage chacune. La 0.1.20 est comparée à la 0.1.19 telle qu'installée depuis
crates.io, à tour de rôle dans le benchmark et dans les phases `pause` et `pages`, où `measure.py`
exécute les deux programmes, et de nouveau à tour de rôle dans la phase `crates`, avec `side.py`.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,395,616 octets, la compilation du commit `c094e85` |
| Comparé avec | `rusterpret` 0.1.19 tel qu'installé depuis crates.io, 2,291,880 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | trois passages de `measure.py` le 2026-12-17, avec un seuil de 2.0 au lieu de 0.9, parce qu'un processus d'un autre utilisateur a tenu un processeur tout le temps : le benchmark et les phases `pause` et `pages` de 07:25 à 08:08, les phases `interface`, `playground` et `install` de 08:31 à 08:40, et la phase `crates` à 07:13, à une charge de 1.7 à 3.7 dans les lignes de leurs journaux. Les 30 attentes ont atteint le seuil, la plus longue après 90 secondes ; chaque passe du benchmark a été répétée deux fois à cause de ce processus |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque phase a été mesurée avec `measure.py` du dépôt sur le commit `c094e85`, depuis un worktree à
lui dans lequel rien n'a été modifié ; les commits suivants ne changent que des tests et des
documents. Un premier passage sur des commits antérieurs et une première passe des phases
`interface`, `playground` et `install` sur celui-ci ont rencontré la charge d'autres et ne sont pas
utilisés. Chaque tableau donne la valeur la plus basse et la plus haute de trois passes, en
millisecondes sauf si une colonne dit autre chose, sauf le tableau de la mise en place unique, avec
une valeur par passe, le tableau de la phase `pause`, avec 15 démarrages par ligne, et celui de 24
pages, avec une passe par version. Les bibliothèques préparées ont été retirées du cache de pages
avant chaque passe du benchmark. Les phases `written`, `older_written`, `reread`, `starts`, `long`
et `endurance` n'ont pas tourné. La sortie brute est dans `research/2026-12-17-0.1.20/measurement/`.

### Requêtes dans la 0.1.20

Le benchmark de `tests/acceptance.rs`, trois passes contre la 0.1.19 et trois contre la 0.1.20, à
tour de rôle. Le processus d'un autre utilisateur a occupé un processeur pendant tout le passage, si
bien que chaque passe gardée a rencontré 1.04 à 1.05 processeurs d'autres processus, les deux
programmes de même. Aucune ligne de Rusterpret ne diffère plus que les passes d'un même programme ne
diffèrent entre elles.

| Mesure | Échantillons par exécution | Médiane 0.1.19 | 0.1.19 p95 | Médiane 0.1.20 | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.930 à 7.422 | 7.985 à 11.009 | 6.980 à 7.720 | 8.245 à 10.755 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 36.390 à 47.601 | 50.385 à 52.014 | 35.791 à 36.774 | 47.182 à 50.703 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.168 à 0.204 | 0.224 à 0.245 | 0.155 à 0.207 | 0.191 à 0.251 |
| Requête après une modification, programme de 7 lignes | 300 | 6.545 à 6.655 | 7.309 à 8.349 | 6.501 à 6.733 | 7.884 à 8.613 |
| Requête après une modification, programme de 59 lignes | 300 | 8.193 à 8.686 | 9.242 à 11.676 | 8.095 à 8.359 | 8.988 à 11.241 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.354 à 10.584 | 11.058 à 14.306 | 10.244 à 10.501 | 11.103 à 14.767 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.400 à 37.454 | 46.918 à 48.926 | 36.580 à 39.982 | 43.848 à 49.651 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.410 à 25.759 | 28.537 à 33.909 | 25.044 à 25.692 | 26.933 à 34.186 |
| Requête `fib(27)`, interprétée | 30 | 33.634 à 33.802 | 34.749 à 34.949 | 33.984 à 35.082 | 35.895 à 52.312 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.527 à 0.543 | 0.533 à 0.552 | 0.523 à 0.551 | 0.530 à 0.559 |
| Requête arrêtée par la limite de pas | 10 | 522.339 à 526.102 | 529.974 à 547.475 | 520.735 à 529.485 | 534.211 à 543.047 |

| Mesure | Échantillons par exécution | Médiane 0.1.19 | 0.1.19 p95 | Médiane 0.1.20 | 0.1.20 p95 | Plus haute 0.1.20 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 55.991 à 56.029 | 67.176 à 67.713 | 55.968 à 56.034 | 67.119 à 78.172 | 100.340 à 155.921 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.393 à 0.410 | 0.528 à 0.715 | 0.395 à 0.426 | 0.553 à 0.702 | 0.845 à 1.140 |
| Liste lue depuis le stockage | 300 | 0.375 à 0.392 | 0.422 à 0.693 | 0.369 à 0.418 | 0.410 à 0.681 | 0.698 à 0.824 |

La première requête après une pause, 15 démarrages par ligne.

| Pause avant la première requête | Médiane 0.1.19 | Plus basse et plus haute 0.1.19 | Médiane 0.1.20 | Plus basse et plus haute 0.1.20 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 35.4 | 34.9 à 882.6 | 37.1 | 34.7 à 49.3 |
| 0.2 seconde | 26.6 | 25.7 à 41.7 | 26.9 | 25.6 à 39.1 |
| 0.5 seconde | 26.8 | 26.1 à 41.6 | 26.5 | 25.8 à 41.1 |
| 1.0 seconde | 27.7 | 26.8 à 42.5 | 27.4 | 25.3 à 39.9 |

### Pages ordinaires dans la 0.1.20

Les pages des tests, chacune demandée 2,000 fois.

| Programme | Lignes | Pas par requête, 0.1.19 | Pas par requête, 0.1.20 | Médiane 0.1.19 | Médiane 0.1.20 | 0.1.20 p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.164 à 0.189 | 0.144 à 0.148 | 0.162 à 0.169 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.216 à 0.231 | 0.218 à 0.260 | 0.263 à 0.359 | 0.34 à 0.36 |
| `examples/vorgaenge`, page et module | 101 | 9957 | 9957 | 0.339 à 0.347 | 0.331 à 0.369 | 0.555 à 0.587 | 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.391 à 0.423 | 0.378 à 0.394 | 0.637 à 0.668 | 1.32 à 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.379 à 0.387 | 0.378 à 0.417 | 0.638 à 0.652 | 1.64 à 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 à 0.490 | 0.459 à 0.495 | 0.574 à 0.753 | 1.93 à 2.00 |
| `system.rs` | 101 | 39664 à 39818 | 39692 à 39923 | 0.491 à 0.525 | 0.498 à 0.527 | 0.617 à 0.861 | 1.32 à 1.33 |
| `details.rs` | 212 | 83337 | 83337 | 0.839 à 0.861 | 0.826 à 0.859 | 0.957 à 0.975 | 4.74 à 4.81 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 à 1.093 | 1.070 à 1.074 | 1.145 à 1.229 | 5.58 à 5.66 |
| `math.rs` | 189 | 392548 | 392548 | 3.371 à 3.466 | 3.360 à 3.489 | 3.534 à 4.677 | 24.96 à 26.57 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.130 à 9.568 | 9.058 à 9.163 | 10.139 à 10.328 | 82.38 à 89.10 |

### Le même appel par quatre voies dans la 0.1.20

Trois passes de la phase `interface` avec la 0.1.20 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.298 à 0.451 | 0.366 à 0.502 | 0.727 à 0.774 |
| API HTTP : run | `/small` | 8 | 2000 | 0.385 à 0.414 | 0.414 à 0.491 | 0.719 à 0.942 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.425 à 0.437 | 0.458 à 0.495 | 0.610 à 0.799 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.103 à 0.122 | 0.110 à 0.135 | 0.186 à 0.255 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.569 à 0.582 | 0.601 à 0.687 | 1.127 à 1.347 |
| API HTTP : run | `/large` | 196 | 2000 | 0.613 à 0.623 | 0.655 à 0.696 | 1.095 à 1.212 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.647 à 0.686 | 0.722 à 0.955 | 1.158 à 1.686 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.312 à 0.314 | 0.485 à 0.612 | 0.626 à 0.751 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.102 à 7.340 | 0.084 à 0.132 | 0.221 à 451.392 | 7.004 à 7.207 |
| API HTTP | `/small` | 7.629 à 7.788 | 0.484 à 0.524 | 35.377 à 61.011 | 7.130 à 7.258 |
| MCP sur HTTP | `/small` | 7.741 à 7.784 | 0.528 à 0.539 | 0.719 à 76.673 | 7.206 à 7.262 |
| MCP sur l'entrée standard | `/small` | 6.908 à 6.969 | 0.125 à 0.130 | 30.747 à 141.930 | 6.782 à 6.825 |
| Navigateur | `/large` | 37.307 à 39.044 | 0.208 à 0.219 | 0.311 à 23.811 | 37.149 à 38.481 |
| API HTTP | `/large` | 37.412 à 37.650 | 0.771 à 0.813 | 1.045 à 28.071 | 36.618 à 36.899 |
| MCP sur HTTP | `/large` | 37.200 à 37.856 | 0.840 à 0.855 | 1.095 à 2.084 | 36.327 à 36.963 |
| MCP sur l'entrée standard | `/large` | 40.295 à 40.709 | 0.234 à 0.245 | 0.371 à 291.039 | 40.051 à 40.443 |

### Le playground dans la 0.1.20

Trois passes de la phase `playground`, avec 15 sessions.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 8.260 à 8.646 | 9.009 à 12.295 | 9.028 à 12.365 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 71.882 à 74.174 | 75.795 à 85.431 | 80.739 à 88.089 |
| Un aperçu inchangé | 2000 | 0.518 à 0.602 | 0.552 à 0.669 | 1.137 à 1.253 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 24.240 à 24.338 | 27.221 à 34.111 | 35.615 à 69.782 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 11.144 à 11.819 | 11.890 à 12.260 | 12.079 à 14.380 |
| Le premier aperçu après une réinitialisation | 15 | 71.913 à 75.623 | 78.341 à 86.653 | 82.187 à 88.411 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.369 à 0.451 | 0.456 à 0.550 | 0.952 à 1.081 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.312 à 23.500 | 26.137 à 30.507 | 36.527 à 37.965 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.6 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.6 à 96.8 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 129.2 à 129.4 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 143.8 à 144.7 MiB |
| Le playground lui-même avec 15 sessions | 1 | 29.5 MiB |

### Un projet avec une bibliothèque de crates.io dans la 0.1.20

Le projet de la première crate, `strsim` 0.11.1 depuis une source de répertoire. Les deux programmes
à tour de rôle sur le même projet avec `side.py`, trois passes chacun sur `c094e85`, à partir de
07:11, à côté de 1.03 à 1.09 processeurs d'autres processus. Avec la 0.1.20 la préparation des
dépendances prend environ un tiers du temps : un démarrage ultérieur 114.61 à 118.42 ms à côté de
310.23 à 314.66 ms avec la 0.1.19, le premier démarrage 357.90 à 375.04 ms à côté de 473.41 à 513.20
ms, la première requête après une modification de `Cargo.toml` 112.55 à 114.14 ms à côté de 298.09 à
299.41 ms. Une requête inchangée, 0.41 à 0.50 ms à côté de 0.42 à 0.44 ms, et la première requête
après une modification de la page, 6.83 à 7.22 ms à côté de 7.26 à 7.34 ms, n'ont pas changé. La
cause : depuis la 0.1.15, Rusterpret mettait `RUSTC_WORKSPACE_WRAPPER` à une valeur vide pour chaque
appel de cargo, ce qui éteint le cache de cargo pour ce que le compilateur lui dit, si bien que
cargo lançait le compilateur environ 27 fois pour une préparation. La 0.1.20 ne vide la variable que
là où une configuration ou l'environnement nomme un tel wrapper. Avant cette correction, le wrapper
de la 0.1.20 rendait la même préparation plus lente d'environ 190 ms que la 0.1.19, 490.43 à 523.66
ms à un démarrage ultérieur sur `4ba1b91`, parce que chacun de ces appels lançait d'abord
Rusterpret, qui charge la bibliothèque du compilateur : `rustc -vV` a pris 9.3 ms directement et
16.3 ms à travers le wrapper, médianes de 30 passes, et un programme vide lié à cette bibliothèque
7.3 ms à côté de 0.7 ms. Le tableau contient les trois passes de la phase `crates` de `measure.py`
avec la 0.1.20 seule, mesurées juste après.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 369.94 à 438.22 | 369.94 à 438.22 | 369.94 à 438.22 |
| Dont la préparation des dépendances, selon le journal | 1 | 361.00 à 429.00 | 361.00 à 429.00 | 361.00 à 429.00 |
| Les démarrages suivants sur le même projet | 4 | 115.48 à 128.99 | 118.71 à 144.19 | 118.71 à 144.19 |
| Dont la préparation des dépendances, selon le journal | 4 | 104.00 à 120.00 | 107.00 à 125.00 | 107.00 à 125.00 |
| Une requête inchangée | 2000 | 0.40 à 0.49 | 0.50 à 0.59 | 37.35 à 46.53 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 6.89 à 7.15 | 7.61 à 8.11 | 10.18 à 26.56 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 114.29 à 115.06 | 117.45 à 138.30 | 121.91 à 138.87 |

### Une installation neuve sous Linux dans la 0.1.20

Une installation neuve du checkout sur `4ba1b91`, trois passes : rustup, la toolchain,
`cargo install`, le premier démarrage puis les requêtes de deux pages.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.8 s | 0.8 s | 0.7 s |
| La toolchain, téléchargée et installée | 19.5 s | 18.7 s | 18.7 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 13.2 s | 13.1 s | 13.2 s |
| Taille de la commande installée | 2,400,296 octets | 2,400,088 octets | 2,400,416 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.63 s | 15.01 s | 14.94 s |
| Dont la préparation de la bibliothèque standard | 14.61 s | 14.99 s | 14.92 s |
| Taille du dossier de cache ensuite | 105,983,520 octets | 105,983,679 octets | 105,983,514 octets |
| Première requête après le premier démarrage, `/calculator` | 116.77 ms | 116.51 ms | 126.35 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 31.14 à 32.25 | 40.19 à 43.90 | 50.57 à 51.58 | 57.80 à 67.18 |
| Requête inchangée de la page préparée | 2000 | 0.287 à 0.290 | 0.354 à 0.379 | 0.381 à 0.490 | 0.444 à 0.573 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.151 à 6.597 | 7.365 à 9.213 | 22.550 à 23.074 | 24.277 à 31.350 |
| L'enregistrement lui-même | 200 | 0.087 à 0.189 | 104.222 à 265.237 | 0.087 à 0.161 | 0.198 à 0.260 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.287 à 6.894 | 112.140 à 274.115 | 22.670 à 23.264 | 24.466 à 35.036 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 93.0 à 93.1 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 161.0 à 162.1 MiB |  |

### Mémoire avec 24 pages dans la 0.1.20

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version.

| Après | 0.1.19, serveur | 0.1.20, serveur | 0.1.19, processus d'analyse | 0.1.20, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.8 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 120.4 MiB | 125.9 MiB |
| la première modification de chaque page | 82.1 MiB | 82.1 MiB | 131.9 MiB | 134.9 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 131.9 MiB | 134.9 MiB |

### Le projet sur un Mac dans la 0.1.20

L'agent « Rusterpret Debugger » a mesuré le même projet sur un Mac : un MacBook Pro avec Apple M5
Max, macOS 27.3 sur arm64, builds release, sur batterie à 16 à 20 pour cent, 20 passes par ligne
avec les deux programmes à tour de rôle, le temps jusqu'à la réponse en millisecondes. Avant que le
cache de cargo soit rallumé, le candidat `ac2c7d2` y était plus lent de 360 à 370 ms que la 0.1.19 à
un démarrage ultérieur, 869 ms à côté de 495 ms sans le projet dans le cache et 814 ms à côté de 455
ms avec lui. Le tableau est l'état `a379021` ; un extrait de la sortie brute est dans
`research/2026-12-17-0.1.20/mac-a379021/`.

| Mesure | 0.1.19 médiane | 0.1.19 p95 | 0.1.20 médiane | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un démarrage ultérieur, le projet pas encore dans le cache | 493.85 | 507.17 | 330.24 | 354.58 |
| Un démarrage ultérieur, le projet dans le cache | 452.88 | 470.04 | 152.63 | 154.05 |
| La première requête après une modification de `Cargo.toml` | 294.58 | 297.82 | 113.68 | 119.10 |
| Le premier démarrage avec un cache vide, bibliothèque standard comprise | 8193.15 | 8257.50 | 8033.04 | 8112.96 |

## 0.1.19

Mesuré le 2026-12-16 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.18.
Ce qui a changé sur le chemin d'une requête : pour chaque fichier surveillé de cargo le serveur
demande une fois ce qui se trouve à sa place, un dossier, un lien ou un fichier, et ne lit un
fichier que jusqu'à 16 MiB. Ce qui a changé à côté : la bibliothèque standard est préparée par un
cargo derrière le gardien, avec un environnement vidé, après lecture de sa configuration et de son
plan, et `Cargo.lock` est écrit là où `cargo run` l'écrit. Le premier démarrage avec un cache vide,
qui prépare la bibliothèque standard, a pris 15.34 s et 15.18 s avec la 0.1.19 et 15.09 s et 14.94 s
avec la 0.1.18, un démarrage de chacune au début des deux passages. La 0.1.19 est comparée à la
0.1.18 telle qu'installée depuis crates.io, à tour de rôle dans le benchmark et dans les phases
`pause` et `pages`, où `measure.py` exécute les deux programmes.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,271,728 octets pour le commit `266200d`, de 2,287,280 octets pour `64273bf` et de 2,291,920 octets pour `e40c674` |
| Comparé avec | `rusterpret` 0.1.18 tel qu'installé depuis crates.io, 2,211,616 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | deux passages de `measure.py` le 2026-12-16, avec un seuil de 2.0 au lieu de 0.9, parce qu'un processus d'un autre utilisateur a tenu un processeur tout le temps : de 21:31 à 22:18 sur `266200d`, à une charge de 1.7 à 5.2 dans les lignes de son journal, et de 22:43 à 22:51 sur `64273bf` pour les phases `crates` et `install`, à 1.3 à 6.6 ; et un troisième le 2026-12-17 de 00:24 à 00:26 sur `e40c674` pour la phase `crates`, à 2.0 à 3.1. Les 36 attentes ont atteint le seuil, la plus longue après 105 secondes |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Le benchmark et les phases `pause`, `pages`, `interface` et `playground` ont été mesurés avec
`measure.py` du dépôt sur le commit `266200d`, depuis un worktree à lui dans lequel rien n'a été
modifié. Les commits suivants ne changent que le chemin de cargo, si bien que la phase `install` a
été mesurée sur `64273bf` et la phase `crates` une fois de plus sur `e40c674`, dont le code est le
code final ; la bibliothèque standard préparée est la même sur les deux, vérifié par son hash.
Chaque tableau donne la valeur la plus basse et la plus haute de trois passes, en millisecondes sauf
si une colonne dit autre chose, sauf le tableau de la mise en place unique, avec une valeur par
passe, le tableau de la phase `pause`, avec 15 démarrages par ligne, et celui des 24 pages, avec une
passe par version. Les bibliothèques préparées ont été retirées du cache de pages avant chaque passe
du benchmark. Les phases `written`, `older_written`, `reread`, `starts`, `long` et `endurance` n'ont
pas été exécutées. La sortie brute est dans `research/2026-12-16-0.1.19/measurement/`. Une
configuration de cargo de 400 MiB a été mesurée à part, voir le journal des modifications.

### Requêtes dans la 0.1.19

Le benchmark de `tests/acceptance.rs`, trois passes contre la 0.1.18 et trois contre la 0.1.19, à
tour de rôle. Le processus d'un autre utilisateur a occupé un processeur pendant tout le passage, si
bien que chaque passe gardée a rencontré 1.03 à 1.05 processeurs d'autres processus, les deux
programmes de la même façon. Aucune ligne de Rusterpret ne diffère de plus que les passes d'un même
programme ne diffèrent entre elles, sauf le formulaire d'un cas déjà enregistré, plus bas de 0.02 ms
dans la 0.1.19. La ligne du Rust natif est plus haute de 0.02 ms ; elle n'exécute aucun code de
Rusterpret.

| Mesure | Échantillons par exécution | Médiane 0.1.18 | 0.1.18 p95 | Médiane 0.1.19 | 0.1.19 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.868 à 7.553 | 7.698 à 10.727 | 6.836 à 7.154 | 9.835 à 11.049 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 35.929 à 37.304 | 50.232 à 51.398 | 36.201 à 44.118 | 47.360 à 51.601 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.162 à 0.174 | 0.187 à 0.241 | 0.145 à 0.172 | 0.173 à 0.236 |
| Requête après une modification, programme de 7 lignes | 300 | 6.623 à 6.699 | 7.449 à 8.515 | 6.571 à 6.719 | 7.415 à 8.530 |
| Requête après une modification, programme de 59 lignes | 300 | 8.053 à 8.445 | 8.973 à 10.890 | 8.200 à 8.316 | 8.881 à 9.620 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.262 à 10.313 | 11.068 à 14.730 | 10.246 à 10.512 | 11.418 à 14.889 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.729 à 39.308 | 46.619 à 50.404 | 36.356 à 38.986 | 45.457 à 48.193 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.626 à 25.791 | 35.181 à 35.337 | 25.379 à 25.781 | 27.090 à 35.673 |
| Requête `fib(27)`, interprétée | 30 | 33.873 à 35.039 | 36.236 à 58.966 | 33.807 à 34.144 | 35.342 à 38.500 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.607 à 0.627 | 0.615 à 0.636 | 0.630 à 0.641 | 0.638 à 0.650 |
| Requête arrêtée par la limite de pas | 10 | 526.208 à 547.323 | 529.410 à 551.441 | 521.360 à 529.651 | 538.103 à 542.007 |

| Mesure | Échantillons par exécution | Médiane 0.1.18 | 0.1.18 p95 | Médiane 0.1.19 | 0.1.19 p95 | Plus haute 0.1.19 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 55.917 à 56.012 | 57.214 à 89.390 | 55.902 à 55.982 | 66.971 à 78.118 | 89.446 à 111.512 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.407 à 0.430 | 0.497 à 0.550 | 0.392 à 0.402 | 0.518 à 0.715 | 0.917 à 0.989 |
| Liste lue depuis le stockage | 300 | 0.372 à 0.388 | 0.402 à 0.437 | 0.371 à 0.384 | 0.413 à 0.472 | 0.684 à 0.702 |

La première requête après une pause, 15 démarrages par ligne.

| Pause avant la première requête | Médiane 0.1.18 | Plus basse et plus haute 0.1.18 | Médiane 0.1.19 | Plus basse et plus haute 0.1.19 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 36.4 | 35.0 à 828.7 | 36.3 | 35.2 à 47.0 |
| 0.2 seconde | 27.8 | 26.6 à 41.6 | 27.5 | 25.5 à 41.4 |
| 0.5 seconde | 27.1 | 25.5 à 40.9 | 27.3 | 26.5 à 43.1 |
| 1.0 seconde | 27.2 | 26.3 à 41.4 | 27.8 | 26.6 à 41.3 |

### Pages ordinaires dans la 0.1.19

Les pages des tests, chacune demandée 2,000 fois.

| Programme | Lignes | Pas par requête, 0.1.18 | Pas par requête, 0.1.19 | Médiane 0.1.18 | Médiane 0.1.19 | 0.1.19 p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.146 à 0.183 | 0.161 à 0.197 | 0.187 à 0.242 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 à 0.262 | 0.215 à 0.227 | 0.263 à 0.329 | 0.34 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9957 | 9957 | 0.320 à 0.353 | 0.314 à 0.336 | 0.410 à 0.566 | 0.52 à 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.378 à 0.385 | 0.384 à 0.387 | 0.456 à 0.668 | 1.37 à 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 à 0.423 | 0.373 à 0.377 | 0.629 à 0.642 | 1.66 à 1.74 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 à 0.513 | 0.468 à 0.482 | 0.545 à 0.811 | 1.95 à 1.99 |
| `system.rs` | 101 | 39775 à 39887 | 39692 à 39925 | 0.491 à 0.496 | 0.495 à 0.525 | 0.543 à 0.884 | 1.30 à 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.849 à 0.906 | 0.856 à 0.906 | 0.950 à 1.006 | 4.73 à 4.83 |
| `collections.rs` | 127 | 130905 | 130905 | 1.069 à 1.114 | 1.072 à 1.116 | 1.194 à 1.258 | 5.48 à 5.56 |
| `math.rs` | 189 | 392548 | 392548 | 3.456 à 3.540 | 3.434 à 3.482 | 3.563 à 4.521 | 26.71 à 28.26 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.061 à 9.215 | 9.181 à 9.220 | 10.215 à 10.682 | 83.03 à 88.62 |

### Le même appel par quatre voies dans la 0.1.19

Trois passes de la phase `interface` avec la 0.1.19 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.306 à 0.364 | 0.391 à 0.422 | 0.757 à 0.814 |
| API HTTP : run | `/small` | 8 | 2000 | 0.382 à 0.411 | 0.437 à 0.483 | 0.597 à 0.709 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.390 à 0.433 | 0.423 à 0.468 | 0.590 à 0.925 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.102 à 0.117 | 0.109 à 0.196 | 0.169 à 0.275 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.566 à 0.568 | 0.596 à 0.606 | 1.208 à 1.316 |
| API HTTP : run | `/large` | 196 | 2000 | 0.620 à 0.625 | 0.695 à 0.700 | 1.200 à 1.265 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.644 à 0.649 | 0.703 à 0.740 | 1.119 à 1.355 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.311 à 0.313 | 0.537 à 0.609 | 0.644 à 0.721 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.045 à 7.291 | 0.096 à 0.135 | 0.248 à 38.358 | 6.938 à 7.144 |
| API HTTP | `/small` | 7.048 à 7.649 | 0.382 à 0.518 | 0.635 à 27.899 | 6.629 à 7.155 |
| MCP sur HTTP | `/small` | 7.277 à 7.704 | 0.426 à 0.541 | 0.828 à 21.422 | 6.822 à 7.157 |
| MCP sur l'entrée standard | `/small` | 6.740 à 6.954 | 0.119 à 0.126 | 0.241 à 1.838 | 6.608 à 6.822 |
| Navigateur | `/large` | 37.144 à 37.455 | 0.163 à 0.212 | 0.292 à 16.293 | 36.941 à 37.177 |
| API HTTP | `/large` | 37.133 à 37.244 | 0.777 à 0.794 | 1.033 à 1.067 | 36.338 à 36.471 |
| MCP sur HTTP | `/large` | 37.178 à 37.321 | 0.822 à 0.838 | 1.012 à 1.074 | 36.320 à 36.483 |
| MCP sur l'entrée standard | `/large` | 37.459 à 40.386 | 0.225 à 0.237 | 0.357 à 3.641 | 37.085 à 40.156 |

### Le playground dans la 0.1.19

Trois passes de la phase `playground`, avec 15 sessions.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 8.020 à 8.367 | 8.796 à 10.389 | 8.916 à 10.750 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 71.052 à 71.851 | 73.829 à 85.278 | 75.114 à 86.258 |
| Un aperçu inchangé | 2000 | 0.457 à 0.557 | 0.623 à 0.782 | 1.026 à 1.236 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 23.868 à 24.162 | 26.551 à 32.457 | 34.931 à 37.042 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.681 à 11.402 | 11.477 à 13.871 | 12.237 à 16.918 |
| Le premier aperçu après une réinitialisation | 15 | 71.285 à 73.785 | 85.226 à 87.815 | 87.681 à 89.737 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.370 à 0.435 | 0.463 à 0.553 | 0.889 à 1.015 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.261 à 24.236 | 26.120 à 34.193 | 33.854 à 36.207 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.6 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.9 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 129.5 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 144.2 à 144.7 MiB |
| Le playground lui-même avec 15 sessions | 1 | 29.5 MiB |

### Un projet avec une bibliothèque de crates.io dans la 0.1.19

Le projet de la première crate, `strsim` 0.11.1 depuis une source de répertoire : trois passes de la
phase `crates` sur `e40c674`, avec la 0.1.19 seule, chacune à côté de 1.02 à 1.04 processeurs
d'autres processus. Les médianes se trouvent là où la section de la 0.1.18 les a : un démarrage
ultérieur 295.76 à 308.68 ms à côté de 301.00 à 308.59 ms, la première requête après une
modification de `Cargo.toml` 296.80 à 298.35 ms à côté de 293.55 à 298.41 ms, une requête inchangée
0.39 à 0.49 ms à côté de 0.39 à 0.51 ms. Les deux programmes n'ont pas tourné à tour de rôle sur ce
projet.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 479.56 à 509.10 | 479.56 à 509.10 | 479.56 à 509.10 |
| Dont la préparation des dépendances, selon le journal | 1 | 470.00 à 501.00 | 470.00 à 501.00 | 470.00 à 501.00 |
| Les démarrages suivants sur le même projet | 4 | 295.76 à 308.68 | 297.48 à 309.51 | 297.48 à 309.51 |
| Dont la préparation des dépendances, selon le journal | 4 | 288.00 à 294.00 | 290.00 à 299.00 | 290.00 à 299.00 |
| Une requête inchangée | 2000 | 0.39 à 0.49 | 0.51 à 0.58 | 36.54 à 37.66 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 7.30 à 7.55 | 7.81 à 8.63 | 11.49 à 86.53 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 296.80 à 298.35 | 304.48 à 305.36 | 305.76 à 311.33 |

### Une installation neuve sous Linux dans la 0.1.19

Une installation neuve du checkout sur `64273bf`, trois passes : rustup, la toolchain,
`cargo install`, le premier démarrage puis les requêtes de deux pages.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.8 s | 0.7 s | 0.6 s |
| La toolchain, téléchargée et installée | 18.3 s | 19.1 s | 18.1 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 12.7 s | 12.5 s | 12.8 s |
| Taille de la commande installée | 2,291,792 octets | 2,291,712 octets | 2,291,616 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.74 s | 15.07 s | 15.05 s |
| Dont la préparation de la bibliothèque standard | 14.72 s | 15.05 s | 15.04 s |
| Taille du dossier de cache ensuite | 105,983,658 octets | 105,983,699 octets | 105,983,698 octets |
| Première requête après le premier démarrage, `/calculator` | 114.99 ms | 112.50 ms | 118.53 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.60 à 31.72 | 31.88 à 40.21 | 48.78 à 49.67 | 51.28 à 56.60 |
| Requête inchangée de la page préparée | 2000 | 0.290 | 0.353 à 0.366 | 0.376 à 0.508 | 0.533 à 0.572 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.248 à 6.309 | 8.571 à 9.345 | 22.722 à 22.868 | 24.054 à 29.580 |
| L'enregistrement lui-même | 200 | 0.139 à 0.157 | 42.975 à 150.714 | 0.152 à 0.192 | 0.172 à 0.263 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.435 à 6.490 | 49.783 à 160.434 | 22.881 à 23.083 | 24.216 à 32.448 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.9 à 93.1 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 152.8 à 163.3 MiB |  |

### Mémoire avec 24 pages dans la 0.1.19

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version.

| Après | 0.1.18, serveur | 0.1.19, serveur | 0.1.18, processus d'analyse | 0.1.19, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 27.0 MiB | 27.1 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 119.3 MiB | 121.5 MiB |
| la première modification de chaque page | 82.1 MiB | 82.1 MiB | 133.7 MiB | 132.9 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 135.7 MiB | 134.8 MiB |

## 0.1.18

Mesuré le 2026-12-16 sur la machine Linux décrite sous 0.0.3, avec la même toolchain que la 0.1.17.
Ce qui a changé sur le chemin d'une requête : avant chaque appel de cargo le serveur regarde les
fichiers que cargo lit, du dossier servi jusqu'à la racine, et un `Cargo.toml` au-dessus du dossier
servi ainsi que `Cargo.lock` figurent dans la marque d'un projet, ce qui coûte quelques appels de
`stat` à chaque requête d'un projet ; chaque appel de cargo est lancé par un gardien, un shell ; et
les réglages d'une configuration viennent d'un seul appel `cargo config get`, là où la 0.1.17 en
faisait un ou deux. La 0.1.18 est comparée à la 0.1.17 telle qu'installée depuis crates.io, à tour
de rôle dans le benchmark et dans les phases `pause` et `pages`, où `measure.py` exécute les deux
programmes, et de nouveau à tour de rôle dans la phase `crates`, avec `side.py`.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-10 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 2,211,920 octets, la compilation du commit `4f539ea` qui a été mesuré |
| Comparé avec | `rusterpret` 0.1.17 tel qu'installé depuis crates.io, 2,146,520 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | un passage de `measure.py` le 2026-12-16 de 17:58 à 18:47, à une charge de 1.9 à 3.0 dans les lignes de son journal, avec un seuil de 2.0 au lieu de 0.9 : un processus d'un autre utilisateur a occupé un processeur pendant tout le passage. Les 30 attentes ont atteint le seuil, la plus longue après 30 s ; chaque passe du benchmark a été répétée deux fois à cause de ce processus, et les passes gardées ont rencontré 1.03 à 1.04 processeurs d'autres processus. Les passes des deux programmes à tour de rôle dans la phase `crates` ont suivi à partir de 19:05 |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout dans cette section a été mesuré avec `measure.py` du dépôt sur le commit `4f539ea`, depuis un
worktree à lui dans lequel rien n'a été modifié ; parmi les commits suivants un seul change du code,
`058c277`, que décrit la partie sur un projet. Chaque tableau donne la valeur la plus basse et la
plus haute de trois passes, en millisecondes sauf si une colonne dit autre chose, sauf le tableau de
la mise en place unique, avec une valeur par passe, le tableau de la phase `pause`, avec 15
démarrages par ligne, et celui des 24 pages, avec une passe par version. Les bibliothèques préparées
ont été retirées du cache de pages avant chaque passe du benchmark. Les phases `written`,
`older_written`, `reread`, `starts`, `long` et `endurance` n'ont pas été exécutées, et la
bibliothèque locale de la 0.1.17 n'a pas été mesurée de nouveau. La sortie brute se trouve dans
`research/2026-12-16-0.1.18/measurement/`. Un premier passage, la nuit précédente, a tourné en
partie sur du code en cours de réécriture dans le même checkout et n'est pas utilisé ; le journal
des modifications dit ce qu'il a enseigné.

### Requêtes dans la 0.1.18

Le benchmark de `tests/acceptance.rs`, trois passes contre la 0.1.17 et trois contre la 0.1.18, à
tour de rôle. Le processus d'un autre utilisateur a occupé un processeur pendant tout le passage, si
bien que chaque passe a rencontré 1.03 à 1.04 processeurs d'autres processus, les deux programmes de
la même façon. Aucune ligne ne diffère de plus que ne diffèrent entre elles les passes d'un
programme, sauf le formulaire pour un cas déjà enregistré, plus haut de 0.03 ms dans les trois
passes ; sa cause n'a pas été cherchée.

| Mesure | Échantillons par exécution | Médiane 0.1.17 | 0.1.17 p95 | Médiane 0.1.18 | 0.1.18 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.859 à 7.319 | 7.756 à 10.048 | 6.977 à 7.391 | 9.929 à 10.335 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 36.309 à 36.555 | 50.040 à 55.198 | 35.360 à 36.956 | 50.124 à 51.753 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.158 à 0.189 | 0.223 à 0.243 | 0.159 à 0.187 | 0.186 à 0.232 |
| Requête après une modification, programme de 7 lignes | 300 | 6.492 à 6.697 | 8.897 à 9.081 | 6.393 à 6.574 | 7.461 à 7.741 |
| Requête après une modification, programme de 59 lignes | 300 | 8.121 à 8.346 | 8.925 à 9.358 | 8.179 à 8.222 | 9.210 à 9.642 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.279 à 10.340 | 11.061 à 15.410 | 10.233 à 10.402 | 13.178 à 15.788 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.049 à 37.330 | 44.071 à 50.190 | 36.579 à 37.181 | 45.463 à 48.805 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.077 à 25.823 | 27.177 à 34.847 | 25.171 à 25.700 | 27.168 à 34.926 |
| Requête `fib(27)`, interprétée | 30 | 33.427 à 33.624 | 34.812 à 40.551 | 34.271 à 34.769 | 35.487 à 47.169 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.584 à 0.632 | 0.593 à 0.638 | 0.580 à 0.596 | 0.584 à 0.602 |
| Requête arrêtée par la limite de pas | 10 | 519.788 à 526.373 | 522.226 à 552.320 | 524.723 à 529.324 | 535.003 à 550.894 |

| Mesure | Échantillons par exécution | Médiane 0.1.17 | 0.1.17 p95 | Médiane 0.1.18 | 0.1.18 p95 | Plus haute 0.1.18 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 55.925 à 55.942 | 66.986 à 67.151 | 55.928 à 55.942 | 66.985 à 67.036 | 89.211 à 100.402 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.390 à 0.411 | 0.477 à 0.700 | 0.425 à 0.432 | 0.556 à 0.755 | 0.942 à 1.050 |
| Liste lue depuis le stockage | 300 | 0.375 à 0.409 | 0.432 à 0.674 | 0.368 à 0.376 | 0.393 à 0.420 | 0.458 à 0.700 |

La première requête après une pause, 15 démarrages par ligne.

| Pause avant la première requête | Médiane 0.1.17 | Plus basse et plus haute 0.1.17 | Médiane 0.1.18 | Plus basse et plus haute 0.1.18 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 36.5 | 34.8 à 945.7 | 37.3 | 35.1 à 50.9 |
| 0.2 seconde | 28.6 | 26.1 à 43.1 | 26.8 | 25.4 à 41.0 |
| 0.5 seconde | 27.2 | 25.2 à 42.6 | 26.7 | 25.8 à 39.7 |
| 1.0 seconde | 27.9 | 25.9 à 44.5 | 27.1 | 25.1 à 41.5 |

### Pages ordinaires dans la 0.1.18

Les pages des tests, chacune demandée 2,000 fois.

| Programme | Lignes | Pas par requête, 0.1.17 | Pas par requête, 0.1.18 | Médiane 0.1.17 | Médiane 0.1.18 | 0.1.18 p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.168 à 0.194 | 0.165 à 0.170 | 0.187 à 0.227 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.225 à 0.264 | 0.224 à 0.226 | 0.245 à 0.331 | 0.33 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9957 | 9957 | 0.313 à 0.375 | 0.332 à 0.338 | 0.569 à 0.588 | 0.50 à 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 à 0.427 | 0.414 à 0.423 | 0.434 à 0.643 | 1.34 à 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 à 0.412 | 0.383 à 0.418 | 0.636 à 0.656 | 1.70 à 1.80 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.465 à 0.489 | 0.468 à 0.469 | 0.600 à 0.817 | 1.85 à 1.88 |
| `system.rs` | 101 | 39664 à 39901 | 39745 à 39930 | 0.502 à 0.539 | 0.493 à 0.525 | 0.546 à 0.869 | 1.31 à 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 à 0.870 | 0.849 à 0.859 | 0.925 à 0.978 | 4.63 à 4.74 |
| `collections.rs` | 127 | 130905 | 130905 | 1.055 à 1.095 | 1.062 à 1.067 | 1.169 à 1.216 | 5.44 à 5.50 |
| `math.rs` | 189 | 392548 | 392548 | 3.364 à 3.449 | 3.415 à 3.443 | 4.304 à 4.553 | 24.09 à 25.23 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 à 9.071 | 9.026 à 9.070 | 10.148 à 10.301 | 81.60 à 85.81 |

### Le même appel par quatre voies dans la 0.1.18

Trois passes de la phase `interface` avec la 0.1.18 seule : la même page demandée 2,000 fois et
modifiée 200 fois par chaque voie.

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.303 à 0.316 | 0.379 à 0.400 | 0.657 à 0.794 |
| API HTTP : run | `/small` | 8 | 2000 | 0.375 à 0.419 | 0.409 à 0.457 | 0.580 à 0.845 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.399 à 0.439 | 0.456 à 0.499 | 0.596 à 0.681 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.100 à 0.115 | 0.110 à 0.212 | 0.171 à 0.294 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.571 à 0.621 | 0.603 à 0.972 | 1.100 à 1.307 |
| API HTTP : run | `/large` | 196 | 2000 | 0.623 à 0.717 | 0.687 à 0.848 | 1.276 à 2.103 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.649 à 0.740 | 0.721 à 0.811 | 1.147 à 1.371 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.306 à 0.315 | 0.566 à 0.689 | 0.697 à 0.783 |

La première requête après une modification, l'enregistrement et la requête séparés.

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.023 à 7.158 | 0.125 à 0.135 | 0.226 à 5.683 | 6.889 à 7.027 |
| API HTTP | `/small` | 7.393 à 7.621 | 0.385 à 0.515 | 0.721 à 22.671 | 7.002 à 7.090 |
| MCP sur HTTP | `/small` | 7.462 à 7.726 | 0.406 à 0.543 | 0.685 à 0.776 | 7.050 à 7.178 |
| MCP sur l'entrée standard | `/small` | 6.749 à 6.842 | 0.113 à 0.128 | 0.281 à 25.414 | 6.613 à 6.699 |
| Navigateur | `/large` | 36.852 à 37.663 | 0.166 à 0.203 | 0.272 à 0.326 | 36.629 à 37.409 |
| API HTTP | `/large` | 36.205 à 37.287 | 0.656 à 0.813 | 0.934 à 1.076 | 35.556 à 36.494 |
| MCP sur HTTP | `/large` | 36.357 à 36.925 | 0.732 à 0.830 | 0.996 à 1.201 | 35.612 à 36.088 |
| MCP sur l'entrée standard | `/large` | 38.173 à 39.302 | 0.242 à 0.250 | 0.379 à 0.397 | 37.951 à 39.052 |

### Le playground dans la 0.1.18

Trois passes de la phase `playground`, avec 15 sessions.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 8.195 à 8.590 | 8.771 à 9.144 | 9.364 à 11.359 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 71.324 à 72.946 | 76.786 à 86.262 | 81.731 à 86.664 |
| Un aperçu inchangé | 2000 | 0.435 à 0.573 | 0.530 à 0.770 | 0.928 à 1.263 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 23.837 à 23.898 | 26.762 à 27.780 | 35.158 à 37.870 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.431 à 11.495 | 11.672 à 12.274 | 11.881 à 12.275 |
| Le premier aperçu après une réinitialisation | 15 | 70.395 à 70.966 | 72.977 à 86.074 | 76.161 à 87.042 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.369 à 0.370 | 0.455 à 0.465 | 0.871 à 0.980 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 22.833 à 23.171 | 25.507 à 26.494 | 33.282 à 34.220 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.5 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.7 à 96.8 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 129.3 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 144.1 à 144.6 MiB |
| Le playground lui-même avec 15 sessions | 1 | 29.4 MiB |

### Un projet avec une bibliothèque de crates.io dans la 0.1.18

Le projet de la première crate, `strsim` 0.11.1 depuis une source de répertoire. D'abord les trois
passes de la phase `crates` sur `4f539ea`. Puis les deux programmes à tour de rôle sur le même
projet, trois passes chacun, à 19:00, pendant qu'aucun autre fil du développeur ne compilait et que
les passes rencontraient 1.05 à 1.23 processeurs d'autres processus. Un démarrage ultérieur et une
modification de `Cargo.toml` prennent 10 à 20 ms de plus que dans la 0.1.17 : un appel de cargo en
plus, qui nomme les dépendances de chemin avant que rien ne soit résolu, et un shell autour de
chaque appel. Une requête inchangée du projet a pris 0.45 à 0.51 ms à côté de 0.38 ms : pour chaque
fichier surveillé qui manque, le serveur interrogeait le système deux fois.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 468.00 à 497.83 | 468.00 à 497.83 | 468.00 à 497.83 |
| Dont la préparation des dépendances, selon le journal | 1 | 459.00 à 488.00 | 459.00 à 488.00 | 459.00 à 488.00 |
| Les démarrages suivants sur le même projet | 4 | 301.00 à 308.59 | 307.02 à 316.80 | 307.02 à 316.80 |
| Dont la préparation des dépendances, selon le journal | 4 | 288.00 à 296.00 | 292.00 à 308.00 | 292.00 à 308.00 |
| Une requête inchangée | 2000 | 0.39 à 0.51 | 0.50 à 0.59 | 37.76 à 38.96 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 7.38 à 7.79 | 8.06 à 8.54 | 11.28 à 29.69 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 293.55 à 298.41 | 301.37 à 309.17 | 301.89 à 311.02 |

| Mesure, médiane | 0.1.17 | `4f539ea` |
| --- | ---: | ---: |
| Le premier démarrage sur le projet | 396.05 à 799.81 | 459.86 à 531.92 |
| Les démarrages suivants sur le même projet | 282.92 à 297.65 | 299.97 à 310.38 |
| Dont la préparation des dépendances, selon le journal | 276.00 à 279.00 | 288.00 à 291.00 |
| Une requête inchangée | 0.38 | 0.45 à 0.51 |
| Enregistrement et `GET` après une modification de la page | 7.58 à 7.86 | 7.39 à 7.69 |
| Enregistrement et `GET` après une modification de `Cargo.toml` | 282.17 à 286.47 | 298.83 à 301.51 |

Le commit `058c277` interroge donc une fois par fichier surveillé et ne change rien d'autre. Il n'a
été mesuré que sous la charge d'autres : les trois programmes à tour de rôle de 19:05 à 19:26 ont
rencontré la compilation d'un autre agent, avec 1.05 à 4.64 processeurs d'autres processus dans une
passe, et les lignes d'un programme se dispersent plus que les programmes ne diffèrent. Le tableau
est une observation, pas une comparaison, et il n'a pas été répété sur une machine calme.

| Mesure, médiane | 0.1.17 | `4f539ea` | `058c277` |
| --- | ---: | ---: | ---: |
| Le premier démarrage sur le projet | 452.45 à 558.24 | 465.36 à 511.70 | 463.11 à 549.16 |
| Les démarrages suivants sur le même projet | 273.27 à 298.05 | 289.42 à 312.34 | 306.61 à 326.68 |
| Dont la préparation des dépendances, selon le journal | 259.00 à 281.00 | 281.00 à 295.00 | 289.00 à 304.00 |
| Une requête inchangée | 0.39 à 0.49 | 0.43 à 0.55 | 0.39 à 0.42 |
| Enregistrement et `GET` après une modification de la page | 7.00 à 28.91 | 7.02 à 7.81 | 6.80 à 7.11 |
| Enregistrement et `GET` après une modification de `Cargo.toml` | 281.37 à 285.09 | 300.36 à 314.35 | 294.35 à 301.28 |

### Une installation neuve sous Linux dans la 0.1.18

Une installation neuve du checkout sur `4f539ea`, trois passes : rustup, la toolchain,
`cargo install`, le premier démarrage puis les requêtes de deux pages.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.8 s | 0.8 s | 0.7 s |
| La toolchain, téléchargée et installée | 47.1 s | 20.9 s | 19.5 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 12.3 s | 12.4 s | 12.3 s |
| Taille de la commande installée | 2,216,576 octets | 2,216,432 octets | 2,216,568 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.97 s | 14.51 s | 14.77 s |
| Dont la préparation de la bibliothèque standard | 14.96 s | 14.50 s | 14.77 s |
| Taille du dossier de cache ensuite | 105,760,261 octets | 105,760,423 octets | 105,759,893 octets |
| Première requête après le premier démarrage, `/calculator` | 124.52 ms | 122.24 ms | 115.63 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.76 à 31.18 | 33.79 à 37.78 | 49.52 à 50.13 | 51.57 à 58.81 |
| Requête inchangée de la page préparée | 2000 | 0.290 à 0.295 | 0.354 à 0.375 | 0.445 à 0.505 | 0.471 à 0.532 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.221 à 6.398 | 6.979 à 8.564 | 22.573 à 22.820 | 23.380 à 31.524 |
| L'enregistrement lui-même | 200 | 0.085 à 0.153 | 0.146 à 183.817 | 0.079 à 0.162 | 0.169 à 45.421 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.313 à 6.564 | 7.165 à 191.452 | 22.761 à 23.003 | 23.499 à 68.160 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.9 à 93.0 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 160.1 à 162.2 MiB |  |

### Mémoire avec 24 pages dans la 0.1.18

Un dossier de 24 pages, chacune demandée une fois et modifiée deux fois, une passe par version.

| Après | 0.1.17, serveur | 0.1.18, serveur | 0.1.17, processus d'analyse | 0.1.18, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 127.7 MiB | 117.9 MiB |
| la première modification de chaque page | 82.0 MiB | 82.1 MiB | 133.9 MiB | 123.7 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 136.4 MiB | 135.0 MiB |

## 0.1.17

Mesuré le 2026-12-05 et le 2026-12-06 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que la 0.1.16, le redémarrage du 2026-12-05 à
05:31. Ce qui a changé sur le chemin d'une requête : un projet peut nommer ses propres bibliothèques
avec un `path`, et le processus d'analyse les compile lui-même ; chaque préparation vérifie la page,
et chaque crate hors de la toolchain dont le processus d'analyse ne garde pas encore la
vérification, à la recherche de ce que l'interpréteur n'exécuterait pas comme le fait le programme
natif : une fonction que le chargeur exécute, de l'assembleur, un nom de symbole fixe, une
bibliothèque native et un allocateur global dans n'importe quelle crate ; et un serveur sans
l'interface demande à cargo la table `env` de sa configuration à chaque préparation des dépendances.
La 0.1.17 est comparée à la 0.1.16 telle qu'installée depuis crates.io : en alternance dans le
benchmark et les phases `starts`, `pause` et `pages`, là où `measure.py` exécute les deux
programmes, de nouveau en alternance dans les phases `interface` et `crates`, avec `side.py` à côté
de la sortie brute, et à la section de la 0.1.16 pour `playground` et `install`. La 0.1.16 ne sert
aucun projet avec une bibliothèque locale, si bien que cette partie est comparée à `e8ab26d`, le
même code avant les vérifications nommées ci-dessus.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-05 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 2,141,872 octets, la construction du commit `14eee82` qui a été mesurée ; le code final donne 2,146,264 octets |
| Comparé avec | `rusterpret` 0.1.16 tel qu'installé depuis crates.io, 1,945,224 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe de `measure.py` le 2026-12-05 de 21:27 à 22:11, avec une charge de 0.12 à 1.96 dans les lignes de son journal ; les 25 attentes d'une charge sous 0.9 l'ont toutes atteinte, la plus longue après 55 s, et les exécutions gardées ont rencontré de 0.02 à 0.04 processeur d'autres processus. Les phases `interface` et `crates` avec les deux programmes en alternance de 22:46 à 23:11, avec une charge de 0.00 à 1.31. Le 2026-12-06, la phase `crates` à côté d'une construction sans un appel de 03:42 à 03:43 et avec trois programmes en alternance de 04:21 à 04:22, avec une charge de 0.26 à 0.90, et la phase `install` de nouveau de 03:43 à 03:54 et de 04:12 à 04:16 ; pendant la passe de 03:43, un autre projet de la machine compilait, avec une charge allant jusqu'à 7.46 |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout dans cette section a été mesuré avec `measure.py` du dépôt sur le commit `14eee82`, sauf si une
partie nomme un autre programme. Ensuite, le commit `1ab95cf` a changé la façon dont la ligne de
commande est lue, une fois au démarrage du programme ; aucune phase n'a été répétée pour cela, et la
dernière passe de la phase `install` construit le code final. Chaque tableau donne la valeur la plus
basse et la plus haute de trois exécutions, en millisecondes sauf indication contraire d'une
colonne, sauf le tableau de l'installation unique, avec une valeur par exécution, le tableau de la
phase `pause`, avec 15 démarrages par ligne, celui avec 24 pages, avec une exécution par version, et
les tableaux de la bibliothèque locale, qui disent ce qu'ils contiennent. Les bibliothèques
préparées ont été retirées du cache de pages avant chaque exécution du benchmark. Les phases
`written`, `older_written`, `reread`, `long` et `endurance` n'ont pas tourné, comme pour la 0.1.16.
La sortie brute se trouve dans `research/2026-12-05-0.1.17/measurement/` et, pour la bibliothèque
locale, dans `research/2026-12-05-local-library/results/`.

Dans la passe et dans les exécutions du 2026-12-05 qui l'ont suivie, le dossier des résultats se
trouvait dans le checkout, contre la règle de `CONTRIBUTING.md`. Pour la phase `install`, cela a
changé ce qui a été installé, comme le dit sa partie, et la phase a tourné de nouveau hors du
checkout ; de même la phase `crates`, dont le projet se trouve dans ce dossier, avec des temps qui
concordent avec les exécutions qui s'y trouvaient. `measure.py` s'arrête désormais quand son dossier
des résultats se trouve dans le checkout.

### Requêtes dans la 0.1.17

Le benchmark de `tests/acceptance.rs`, trois exécutions contre la 0.1.16 et trois contre la 0.1.17,
en alternance, chacune avec 0.03 à 0.04 processeur d'autres processus.

| Mesure | Échantillons par exécution | Médiane 0.1.16 | 0.1.16 p95 | Médiane 0.1.17 | 0.1.17 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.596 à 6.736 | 7.836 à 10.871 | 6.647 à 7.210 | 8.263 à 10.576 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.930 à 37.199 | 48.677 à 53.470 | 35.930 à 36.800 | 49.664 à 57.332 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.168 à 0.184 | 0.230 à 0.243 | 0.144 à 0.185 | 0.171 à 0.260 |
| Requête après une modification, programme de 7 lignes | 300 | 6.382 à 6.529 | 7.248 à 9.520 | 6.503 à 6.554 | 7.808 à 9.151 |
| Requête après une modification, programme de 59 lignes | 300 | 7.995 à 8.093 | 9.306 à 11.208 | 8.069 à 8.233 | 8.752 à 11.625 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.359 à 10.563 | 11.218 à 16.102 | 10.289 à 10.349 | 11.035 à 13.611 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.172 à 36.893 | 44.627 à 45.658 | 36.411 à 36.576 | 41.340 à 43.993 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.137 à 25.620 | 27.136 à 33.628 | 25.338 à 25.633 | 26.739 à 27.289 |
| Requête `fib(27)`, interprétée | 30 | 33.472 à 33.694 | 35.061 à 39.476 | 33.521 à 34.711 | 34.757 à 35.933 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.570 à 0.593 | 0.580 à 0.600 | 0.594 à 0.602 | 0.600 à 0.610 |
| Requête arrêtée par la limite de pas | 10 | 514.370 à 520.456 | 522.161 à 529.299 | 514.971 à 517.280 | 525.097 à 530.594 |

- **Chaque ligne sauf deux a recoupé en médiane la plage de la 0.1.16.** La réponse avec un
  diagnostic se situait juste en dessous, de 10.289 à 10.349 ms contre 10.359 à 10.563 ms, et le
  `fib(27)` natif, le même code du processus de test dans les deux, juste au-dessus, de 0.594 à
  0.602 ms contre 0.570 à 0.593 ms.
- **Une requête après une modification se situait en haut de la plage :** de 6.503 à 6.554 ms contre
  6.382 à 6.529 ms pour le programme de 7 lignes et de 8.069 à 8.233 ms contre 7.995 à 8.093 ms pour
  le programme de 59 lignes. Chaque préparation vérifie désormais la page à la recherche de ce qui
  s'exécuterait hors de l'interpréteur ; la phase `interface` ci-dessous place pour cela les deux
  programmes côte à côte.

| Mesure | Échantillons par exécution | Médiane 0.1.16 | 0.1.16 p95 | Médiane 0.1.17 | 0.1.17 p95 | Plus haute 0.1.17 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 67.062 à 67.137 | 77.629 à 78.374 | 67.027 à 67.123 | 69.020 à 78.322 | 79.093 à 112.814 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.400 à 0.429 | 0.540 à 0.747 | 0.418 à 0.432 | 0.728 à 0.769 | 1.033 à 1.343 |
| Liste lue depuis le stockage | 300 | 0.374 à 0.408 | 0.411 à 0.461 | 0.381 à 0.417 | 0.412 à 0.470 | 0.473 à 0.733 |

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase `pause`
: 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.16 | Plus basse et plus haute 0.1.16 | Médiane 0.1.17 | Plus basse et plus haute 0.1.17 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 35.3 | 33.7 à 955.6 | 35.3 | 34.1 à 42.7 |
| 0.2 seconde | 26.7 | 25.5 à 39.5 | 26.6 | 24.1 à 39.1 |
| 0.5 seconde | 26.8 | 25.6 à 29.2 | 27.0 | 25.6 à 40.3 |
| 1.0 seconde | 27.6 | 25.8 à 40.3 | 26.8 | 26.0 à 41.5 |

- **La première requête prend autant de temps que dans la 0.1.16,** à 0.8 ms près en médiane. Une
  première requête de la 0.1.16 sans pause a pris 955.6 ms.

### Pages ordinaires dans la 0.1.17

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.16 | Pas par requête, 0.1.17 | Médiane 0.1.16 | Médiane 0.1.17 | 0.1.17 p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.177 à 0.191 | 0.165 à 0.168 | 0.204 à 0.226 | 0.03 à 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.218 à 0.232 | 0.215 à 0.261 | 0.289 à 0.336 | 0.32 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.326 à 0.366 | 0.314 à 0.332 | 0.370 à 0.556 | 0.49 à 0.50 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 à 0.431 | 0.367 à 0.414 | 0.407 à 0.452 | 1.31 à 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.381 à 0.385 | 0.370 à 0.408 | 0.468 à 0.623 | 1.61 à 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.472 à 0.477 | 0.451 à 0.456 | 0.500 à 0.555 | 1.79 à 1.92 |
| `system.rs` | 101 | 39,785 à 39,915 | 39,743 à 39,915 | 0.497 à 0.538 | 0.485 à 0.532 | 0.554 à 0.574 | 1.26 à 1.28 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 à 0.871 | 0.823 à 0.852 | 0.920 à 1.006 | 4.37 à 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.080 à 1.089 | 1.044 à 1.061 | 1.193 à 1.253 | 5.13 à 5.44 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.457 à 3.498 | 3.359 à 3.399 | 3.772 à 4.472 | 24.76 à 26.60 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.125 à 9.247 | 8.687 à 9.048 | 10.021 à 10.326 | 77.77 à 82.37 |

- **Six programmes recoupent la plage de la 0.1.16 et cinq répondent en dessous :** `doubled.rs`
  avec 0.165 à 0.168 ms contre 0.177 à 0.191 ms, et `numbers.rs`, `collections.rs`, `math.rs` et
  `integers.rs`, dont les plages se terminent en dessous de là où commencent celles de la 0.1.16.
  Chaque programme fait le même nombre de pas ; `system.rs` démarre son `HashMap` avec des octets
  aléatoires dans les deux versions. Pourquoi ces cinq se situent plus bas n'a pas été examiné.

### Le même appel par quatre voies dans la 0.1.17

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` de 8 lignes et
`abstractions.rs` de 196 lignes, interrogées par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Dans la passe, elle a tourné de 21:47 à 21:50, avec 0.02 processeur
d'autres processus.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.341 à 0.343 | 0.424 à 0.448 | 0.755 à 0.998 |
| API HTTP : run | `/small` | 8 | 2000 | 0.399 à 0.473 | 0.432 à 0.550 | 0.597 à 0.801 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.431 à 0.475 | 0.465 à 0.561 | 0.647 à 0.873 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.118 à 0.138 | 0.126 à 0.262 | 0.165 à 0.317 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.592 à 0.672 | 0.689 à 0.727 | 1.201 à 1.396 |
| API HTTP : run | `/large` | 196 | 2000 | 0.649 à 0.650 | 0.749 à 0.762 | 1.141 à 1.223 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.678 à 0.682 | 0.763 à 0.782 | 1.327 à 1.480 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.330 à 0.337 | 0.360 à 0.571 | 0.642 à 0.738 |

La première requête après une modification, 200 modifications par exécution, l'enregistrement et la
requête chronométrés séparément :

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 7.095 à 7.268 | 0.084 à 0.099 | 2.447 à 25.195 | 6.996 à 7.156 |
| API HTTP | `/small` | 7.373 à 7.425 | 0.392 à 0.414 | 0.851 à 21.805 | 6.984 à 7.019 |
| MCP sur HTTP | `/small` | 7.437 à 7.798 | 0.413 à 0.558 | 0.737 à 0.799 | 7.001 à 7.242 |
| MCP sur l'entrée standard | `/small` | 6.859 à 6.979 | 0.117 à 0.119 | 4.758 à 21.742 | 6.726 à 6.853 |
| Navigateur | `/large` | 36.804 à 37.362 | 0.211 à 0.219 | 0.292 à 0.425 | 36.596 à 37.126 |
| API HTTP | `/large` | 37.460 à 37.661 | 0.789 à 0.799 | 1.063 à 1.083 | 36.699 à 36.866 |
| MCP sur HTTP | `/large` | 37.327 à 37.763 | 0.822 à 0.834 | 1.082 à 1.136 | 36.553 à 36.930 |
| MCP sur l'entrée standard | `/large` | 36.666 à 37.119 | 0.232 à 0.237 | 0.345 à 0.429 | 36.425 à 36.824 |

Les deux programmes en alternance, trois exécutions chacun, de 22:46 à 22:51, avec 0.02 processeur
d'autres processus : une page inchangée, et la requête après un enregistrement.

| Mesure | Voie | Page | Médiane 0.1.16 | 0.1.16 p95 | Médiane 0.1.17 | 0.1.17 p95 |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Une page inchangée | Navigateur | `/small` | 0.339 à 0.424 | 0.436 à 0.506 | 0.358 à 0.453 | 0.410 à 0.513 |
| Une page inchangée | API HTTP | `/small` | 0.458 à 0.500 | 0.491 à 0.580 | 0.436 à 0.463 | 0.503 à 0.538 |
| Une page inchangée | MCP sur HTTP | `/small` | 0.444 à 0.485 | 0.504 à 0.557 | 0.483 à 0.486 | 0.556 à 0.560 |
| Une page inchangée | MCP sur l'entrée standard | `/small` | 0.139 à 0.151 | 0.148 à 0.267 | 0.148 à 0.150 | 0.162 à 0.301 |
| Une page inchangée | Navigateur | `/large` | 0.615 à 0.674 | 0.683 à 0.734 | 0.610 à 0.612 | 0.688 à 0.702 |
| Une page inchangée | API HTTP | `/large` | 0.681 à 0.737 | 0.913 à 0.938 | 0.671 à 0.672 | 0.839 à 0.916 |
| Une page inchangée | MCP sur HTTP | `/large` | 0.706 à 0.707 | 0.808 à 0.822 | 0.699 à 0.705 | 0.800 à 0.957 |
| Une page inchangée | MCP sur l'entrée standard | `/large` | 0.343 à 0.351 | 0.580 à 0.617 | 0.334 à 0.342 | 0.571 à 0.824 |
| La requête après un enregistrement | Navigateur | `/small` | 6.881 à 7.167 | 7.553 à 8.354 | 7.092 à 7.239 | 8.088 à 8.822 |
| La requête après un enregistrement | API HTTP | `/small` | 7.059 à 7.166 | 7.467 à 8.002 | 7.223 à 7.275 | 7.986 à 8.076 |
| La requête après un enregistrement | MCP sur HTTP | `/small` | 6.979 à 7.231 | 7.481 à 8.155 | 7.269 à 7.335 | 8.148 à 8.257 |
| La requête après un enregistrement | MCP sur l'entrée standard | `/small` | 6.650 à 6.727 | 7.542 à 8.412 | 6.805 à 6.873 | 7.760 à 9.258 |
| La requête après un enregistrement | Navigateur | `/large` | 36.241 à 37.075 | 42.765 à 43.872 | 36.799 à 37.036 | 43.666 à 45.181 |
| La requête après un enregistrement | API HTTP | `/large` | 36.505 à 36.871 | 48.155 à 49.829 | 36.638 à 36.842 | 43.825 à 50.150 |
| La requête après un enregistrement | MCP sur HTTP | `/large` | 36.646 à 37.034 | 45.499 à 46.630 | 36.492 à 37.210 | 44.016 à 49.794 |
| La requête après un enregistrement | MCP sur l'entrée standard | `/large` | 36.186 à 36.489 | 40.093 à 42.307 | 36.237 à 36.682 | 42.401 à 45.053 |

- **Après une modification de la petite page, la requête prend de 0.1 à 0.2 ms de plus que dans la
  0.1.16 par chaque voie,** de 6.805 à 7.335 ms contre 6.650 à 7.231 ms, et sur trois des quatre
  voies les plages des deux programmes ne se recoupent pas. C'est la vérification de la page à
  chaque préparation.
- **La grande page après une modification recoupe la plage de la 0.1.16 par chaque voie,** de même
  qu'une petite page inchangée. Une grande page inchangée se situait juste en dessous de la 0.1.16
  par chaque voie, de 0.07 ms au plus.
- **Un enregistrement a pris de 0.08 à 0.83 ms en médiane dans la passe, et des enregistrements
  isolés de la petite page jusqu'à 25.2 ms.** L'enregistrement d'environ 20 ms en médiane que la
  passe de la 0.1.16 avait rencontré n'est pas revenu.

### Le playground dans la 0.1.17

La phase `playground`, comme dans la section de la 0.1.13, trois exécutions, chacune un playground
pour 15 sessions sans frontière, avec ses aperçus sur un second port. La page est
`examples/playground/index.rs`, de 124 lignes. Les exécutions ont rencontré de 0.02 à 0.03
processeur d'autres processus.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 8.044 à 8.795 | 8.787 à 9.511 | 8.963 à 10.968 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 72.181 à 74.275 | 75.027 à 87.610 | 82.145 à 89.599 |
| Un aperçu inchangé | 2000 | 0.434 à 0.539 | 0.534 à 0.741 | 1.088 à 1.362 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 23.632 à 24.174 | 26.953 à 29.178 | 35.045 à 106.459 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 11.059 à 11.641 | 12.158 à 12.257 | 12.328 à 12.989 |
| Le premier aperçu après une réinitialisation | 15 | 71.954 à 73.544 | 77.569 à 85.327 | 85.904 à 88.903 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.404 à 0.431 | 0.489 à 0.509 | 0.897 à 0.967 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.391 à 23.504 | 24.863 à 26.132 | 33.061 à 37.038 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.4 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.6 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 129.0 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 143.6 à 158.5 MiB |
| Le playground lui-même avec 15 sessions | 1 | 29.1 à 29.3 MiB |

- **Une session démarre en 8.0 à 8.8 ms,** contre 7.9 à 8.8 ms dans la section de la 0.1.16, et son
  premier aperçu prend de 72.2 à 74.3 ms, contre 71.5 à 73.7 ms. Un enregistrement jusqu'à ce que
  l'aperçu le montre a pris de 23.6 à 24.2 ms, contre 24.2 à 25.2 ms, et la même page depuis `serve`
  de 23.4 à 23.5 ms dans les mêmes exécutions.
- **Une session occupe 129.0 MiB dans ses deux processus après son premier aperçu,** de 0.8 à 0.9
  MiB de plus que dans la 0.1.16 : le serveur 32.4 MiB contre 32.1 MiB et le processus d'analyse
  96.6 MiB contre 96.1 à 96.2 MiB. Après 200 enregistrements, une session occupait 143.6 et 144.1
  MiB dans deux exécutions et 158.5 MiB dans une, contre 142.7 à 142.9 MiB dans la 0.1.16.

### Un projet avec une bibliothèque de crates.io dans la 0.1.17

La phase `crates`, comme dans la section de la 0.1.15, trois exécutions dans la passe de 21:51 à
21:52, avec 0.02 à 0.03 processeur d'autres processus.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 476.04 à 484.95 |  |  |
| Dont la préparation des dépendances, selon le journal | 1 | 467 à 476 |  |  |
| Les démarrages suivants sur le même projet | 4 | 276.97 à 289.56 | 284.39 à 291.94 |  |
| Dont la préparation des dépendances, selon le journal | 4 | 265 à 274 | 269 à 281 |  |
| Une requête inchangée | 2000 | 0.39 à 0.51 | 0.48 à 0.59 | 36.82 à 37.71 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 7.52 à 7.72 | 8.29 à 9.29 | 11.07 à 36.07 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 272.87 à 275.27 | 279.98 à 285.52 | 286.13 à 290.49 |

Les médianes de la même phase avec trois programmes en alternance, trois exécutions chacun, le
2026-12-06 de 04:21 à 04:22, avec le dossier des résultats hors du checkout et 0.01 à 0.02
processeur d'autres processus : la 0.1.16, la 0.1.17 et une construction du code de la 0.1.17 sans
l'appel `cargo config get env`.

| Mesure, médiane | 0.1.16 | 0.1.17 | 0.1.17 sans l'appel |
| --- | ---: | ---: | ---: |
| Le premier démarrage sur le projet | 454.77 à 499.39 | 468.43 à 478.85 | 466.18 à 487.76 |
| Les démarrages suivants sur le même projet | 267.21 à 272.82 | 273.82 à 285.10 | 263.32 à 271.56 |
| Dont la préparation des dépendances, selon le journal | 256 à 259 | 265 à 271 | 255 à 259 |
| Une requête inchangée | 0.38 à 0.39 | 0.38 à 0.50 | 0.39 à 0.51 |
| Enregistrement et `GET` après une modification de la page | 7.13 à 7.21 | 7.24 à 7.77 | 7.30 à 7.52 |
| Enregistrement et `GET` après une modification de `Cargo.toml` | 263.63 à 264.40 | 273.18 à 276.23 | 262.06 à 265.42 |

- **Un démarrage suivant et une modification de `Cargo.toml` prennent environ 10 ms de plus que dans
  la 0.1.16,** de 3 à 4 pour cent : de 273.82 à 285.10 ms contre 267.21 à 272.82 ms, et de 273.18 à
  276.23 ms contre 263.63 à 264.40 ms. Depuis la 0.1.17, un serveur sans l'interface demande à cargo
  la table `env` de sa configuration à chaque préparation des dépendances, un processus de cargo de
  plus, pour qu'une page qui demande un nom de `[env]` soit refusée et ne reçoive pas une autre
  valeur qu'avec `cargo run`. La construction sans cet appel atteint les temps de la 0.1.16, de
  263.32 à 271.56 ms et de 262.06 à 265.42 ms.
- **Une modification de la page prend de 7.24 à 7.77 ms,** contre 7.13 à 7.21 ms pour la 0.1.16. La
  construction sans l'appel a pris de 7.30 à 7.52 ms, donc l'appel n'est pas ce que paie une
  modification de la page.
- **Le premier démarrage sur le projet** a pris de 468 à 479 ms contre 455 à 499 ms.
- **Deux paires mesurées auparavant ont donné la même image,** avec le dossier des résultats dans le
  checkout : la 0.1.16 et la 0.1.17 le 2026-12-05 à 23:10 avec 265.00 à 271.10 ms et 274.68 à 279.43
  ms pour un démarrage suivant, et la 0.1.17 et la construction sans l'appel le 2026-12-06 à 03:42
  avec 275.34 à 283.36 ms et 267.07 à 273.95 ms (`side-by-side-22-50/` et `crates-without-env/` dans
  le dossier de la sortie brute).

### Vos propres bibliothèques dans la 0.1.17

`research/2026-12-05-local-library/probe.py` le 2026-12-05 de 21:14 à 21:16, avec une charge de 0.7
à 1.2, constructions release, 40 requêtes de chaque sorte, l'une après l'autre, chaque changement
écrit juste avant sa requête, une exécution par programme. Le code de la 0.1.17 est placé à côté de
`e8ab26d`, parce que la 0.1.16 ne sert aucun projet avec une bibliothèque locale. Chaque réponse a
été comparée à la valeur qu'affiche `cargo run`.

| Du changement à la réponse | Médiane 0.1.17 | 0.1.17 p95 | `e8ab26d` médiane | `e8ab26d` p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, requête inchangée | 0.5 | 0.7 | 0.4 | 0.6 |
| `project/`, changement d'une fonction de la bibliothèque | 16.3 | 18.3 | 16.4 | 20.2 |
| `project/`, changement de la page | 10.0 | 10.3 | 9.8 | 10.3 |
| `project/`, changement de `Cargo.toml`, avec cargo | 202.0 | 210.6 | 202.2 | 208.0 |
| Une bibliothèque de 400 fonctions, la page en appelle 200 : changement d'une fonction | 100.6 | 112.5 | 100.1 | 111.1 |
| La même, changement de la page | 18.5 | 19.2 | 18.5 | 19.6 |
| Une page avec `pxfm` 0.1.30 (3,715 KiB de Rust), changement de la page | 9.0 | 12.7 | 8.9 | 9.9 |
| Une page avec `linux-raw-sys` 0.12.1 (16,495 KiB), changement de la page | 8.4 | 9.3 | 9.1 | 9.9 |

La première requête après un démarrage du serveur, la médiane de 15 démarrages, en deux tours avec
les deux programmes en alternance, le 2026-12-06 à 04:10, avec une charge de 1.7 à 2.2 :

| La première requête après un démarrage | 0.1.17 | `e8ab26d` |
| --- | ---: | ---: |
| Une page avec `pxfm` 0.1.30 | 315.8 et 317.3 | 276.9 et 277.4 |
| Une page avec `linux-raw-sys` 0.12.1 | 265.7 et 265.9 | 260.6 et 260.0 |

- **Un changement prend autant de temps qu'avant les vérifications.** Chaque médiane du premier
  tableau se situe à 1 ms au plus de `e8ab26d` ; le p95 avec `pxfm` se situe 2.8 ms plus haut.
- **La première requête après un démarrage paie une fois la vérification d'une crate :** de 39 à 40
  ms avec `pxfm` et de 5 à 6 ms avec `linux-raw-sys`. La vérification demande le MIR de chaque
  fonction de la crate, et le processus d'analyse garde son résultat sous le hash de crate.
- **Sans ce cache,** un changement de la page avec `pxfm` a pris 39.6 ms et non 9.0 ms, et avec
  `linux-raw-sys` 18.0 ms et non 8.9 ms (`results/check-without-cache.txt`), parce que chaque
  préparation revérifiait chaque crate.
- **Ce que coûte un changement d'une bibliothèque dépend de ce que la page en utilise.** Rien d'une
  bibliothèque locale n'est gardé entre les préparations, si bien que chaque préparation traduit de
  nouveau ce que la page utilise : avec une bibliothèque de 400 fonctions dont la page appelle 200,
  100.6 ms pour un changement de la bibliothèque et 18.5 ms pour un changement de la page.

| Mémoire résidente, une bibliothèque de 400 fonctions | Serveur | Processus d'analyse |
| --- | ---: | ---: |
| 0.1.17 après la première requête | 33,780 KiB | 105,348 KiB |
| 0.1.17 après 100 changements d'une fonction | 34,560 KiB | 133,768 KiB |
| 0.1.17 après 1,000 changements | 34,756 KiB | 135,212 KiB |
| `e8ab26d`, après la première requête et après 100 changements | 33,688 et 34,468 KiB | 104,264 et 135,296 KiB |
| 0.1.17 dans la même exécution, après la première requête et après 100 changements | 33,872 et 34,652 KiB | 98,492 et 134,236 KiB |

- **Le processus d'analyse croît jusqu'à 133,768 à 135,296 KiB dans les 100 premiers changements et
  à peine ensuite,** dans `e8ab26d` comme dans la 0.1.17, si bien que les vérifications et leur
  cache n'y changent rien. La cause n'a pas été examinée. Les fonctions de bibliothèque que garde le
  processus d'analyse sont restées à 980, et aucune réponse n'était fausse.

### Une installation neuve sous Linux dans la 0.1.17

La phase `install`, trois exécutions, comme décrit sous 0.1.7, le 2026-12-06 de 04:12 à 04:16,
depuis le checkout à `e222cae`, dont le code est le code final, avec une charge de 0.54 à 2.05 ; les
trois attentes de `measure.py` d'une charge sous 0.9 l'ont toutes atteinte. Chaque réponse a été
vérifiée pour son statut, sa version, la façon dont elle a été préparée et son corps. C'est la
troisième passe de cette phase ; les deux précédentes sont nommées sous les tableaux.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.8 s | 0.6 s | 0.7 s |
| La toolchain, téléchargée et installée | 21.0 s | 19.6 s | 19.4 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 11.8 s | 11.8 s | 11.3 s |
| Taille de la commande installée | 2,151,264 octets | 2,151,264 octets | 2,151,304 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.59 s | 14.51 s | 14.41 s |
| Dont la préparation de la bibliothèque standard | 14.59 s | 14.50 s | 14.40 s |
| Taille du dossier de cache ensuite | 105,776,010 octets | 105,776,401 octets | 105,776,139 octets |
| Première requête après le premier démarrage, `/calculator` | 114.06 ms | 113.44 ms | 110.54 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.41 à 31.09 | 31.88 à 41.76 | 48.38 à 50.31 | 52.08 à 54.32 |
| Requête inchangée de la page préparée | 2000 | 0.287 à 0.300 | 0.364 à 0.377 | 0.429 à 0.516 | 0.475 à 0.573 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.395 à 6.450 | 8.466 à 9.910 | 22.792 à 23.135 | 24.164 à 25.724 |
| L'enregistrement lui-même | 200 | 0.152 à 0.155 | 171.392 à 351.857 | 0.079 à 0.186 | 0.228 à 0.250 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.571 à 6.608 | 179.507 à 360.234 | 22.925 à 23.315 | 24.422 à 29.883 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.8 à 92.9 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 152.4 à 161.0 MiB |  |

- **L'installation unique a pris de 45.8 à 48.2 secondes,** contre 46.0 à 48.4 secondes dans la
  0.1.16 : la toolchain de 19.4 à 21.0 s contre 20.6 à 22.6 s, la construction de 11.3 à 11.8 s
  contre 10.3 à 10.4 s, et le premier démarrage de 14.4 à 14.6 s contre 14.3 à 14.6 s. La commande
  installée fait de 2,151,264 à 2,151,304 octets, de 201,456 à 201,656 octets de plus que la 0.1.16.
- **La première requête après une modification a pris de 6.40 à 6.45 ms pour
  `examples/calculator.rs`,** contre 6.2 à 6.8 ms, comptée depuis la fin de l'enregistrement, et de
  22.8 à 23.1 ms pour `examples/vorgaenge` contre 22.5 à 23.1 ms. L'enregistrement du petit fichier,
  la première page de chaque exécution, a pris 0.15 ms en médiane et de 171 à 352 ms au p95 ; dans
  la section de la 0.1.16, son p95 a pris de 47 à 470 ms.
- **La première passe, le 2026-12-05 de 21:52 à 22:11,** avec une charge de 0.12 à 1.39, a rencontré
  un téléchargement lent : rustup a pris de 34.3 à 155.7 s et la toolchain de 81.0 à 558.1 s. Son
  dossier des résultats se trouvait dans le checkout, et sa toolchain faisait 1,551,792,329 octets,
  24,708,217 de plus, ce qui est la taille des composants rustfmt et clippy à 274 octets près ;
  `rust-toolchain.toml` du checkout nomme les deux pour le développement. Quelle étape les a
  installés n'a pas été déterminé. Avec le dossier hors du checkout, comme dans chaque section
  précédente, la toolchain fait de nouveau 1,527,084,112 octets. Ses requêtes concordent avec le
  tableau : la première requête après une modification a pris de 6.4 à 6.7 ms et de 23.0 à 23.5 ms
  depuis la fin de l'enregistrement.
- **La deuxième passe, le 2026-12-06 de 03:43 à 03:54,** a fait sa deuxième et sa troisième
  exécution pendant qu'un autre projet de la machine compilait, avec une charge allant jusqu'à 7.46,
  et ne fait pas foi : le premier démarrage de sa troisième exécution a pris 20.34 s, et
  l'enregistrement du petit fichier 18.5 ms en médiane à cet endroit. Sa première exécution, avec
  une charge de 0.86 à 2.11, a pris 0.6 s, 21.1 s, 11.5 s et 14.26 s pour les quatre étapes de
  l'installation.

### Le premier démarrage et la taille dans la 0.1.17

| Mesure | 0.1.16 | 0.1.17 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.48 à 14.78 s | 14.39 à 14.75 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,945,224 octets tel qu'installé | 2,141,872 octets |
| `cargo build --release` depuis un répertoire cible vide | 10.42 s dans la section de la 0.1.16 | 11.59 s, avec une charge de 0.9 |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 792,072 octets | 792,072 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 34.3 à 34.4 MiB | 34.6 à 36.5 MiB |
| Mémoire résidente du serveur après celles-ci | 34.3 à 34.4 MiB | 34.6 à 36.5 MiB |

Les premiers démarrages des deux versions se recoupent, et la bibliothèque préparée est la même. Le
binaire est plus grand de 10.1 pour cent, 196,648 octets de plus que la 0.1.16 telle qu'installée,
et le code final, qui sépare aussi une option de sa valeur, donne 2,146,264 octets, 10.3 pour cent
de plus ; la 0.1.17 ajoute le plan et la compilation des bibliothèques locales, l'environnement que
cargo donne à un paquet et les vérifications nommées au début de cette section. Sur les 2,000
préparations du benchmark, le serveur n'a grandi dans aucune des deux versions. Il occupait de 34.6
à 36.5 MiB, contre 34.3 à 34.4 MiB pour la 0.1.16 dans ces exécutions et 34.2 à 36.2 MiB dans la
section de la 0.1.16.

### Mémoire avec 24 pages dans la 0.1.17

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 21:47.

| Après | 0.1.16, serveur | 0.1.17, serveur | 0.1.16, processus d'analyse | 0.1.17, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.8 MiB | 27.1 MiB |
| 24 pages, première préparation de chacune | 75.9 MiB | 76.0 MiB | 127.4 MiB | 121.7 MiB |
| la première modification de chaque page | 82.1 MiB | 82.1 MiB | 129.5 MiB | 125.0 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 133.7 MiB | 134.0 MiB |

- **Le serveur prend autant de mémoire que dans la 0.1.16.** Le processus d'analyse finit à 134.0
  MiB contre 133.7 MiB après la deuxième modification ; après les 24 pages, il se situait 5.7 MiB en
  dessous de la 0.1.16 dans cette exécution. Une exécution par version ne départage pas les deux.

## 0.1.16

Mesuré le 2026-12-05 sur la machine Linux décrite sous 0.0.3, avec la même toolchain. Ce qui a changé
sur le chemin d'une requête : l'analyse note les avertissements et les diagnostics du compilateur
sous forme de données à côté de leur texte, et les réponses de l'interface les portent. La machine a
été redémarrée le 2026-12-05 à 05:31, après la mesure des tableaux de la 0.1.15. La 0.1.16 est donc
comparée à la 0.1.15 en alternance là où `measure.py` exécute les deux programmes, dans le benchmark
et les phases `starts`, `pause` et `pages`, aux exécutions de la 0.1.15 du même jour pour
`interface` et `playground`, et à la section de la 0.1.15 pour `crates` et `install`.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-12-05 à 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,945,056 octets |
| Comparé avec | `rusterpret` 0.1.15 tel qu'installé depuis crates.io, 1,881,296 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe, de 16:42 à 17:34, avec une charge de 1.17 à 4.47 dans les lignes de son journal ; aucune des 25 attentes de `measure.py` d'une charge sous 0.9 ne l'a atteinte. Une exécution de Miri d'un autre agent a pris environ un processeur pendant le benchmark : ses exécutions gardées ont rencontré de 1.02 à 1.08 processeurs d'autres processus, les phases suivantes de 0.10 à 0.14 ; la phase `crates` de nouveau seule de 19:20 à 19:21, sous une charge de 0.85 à 0.91, avec `measure.py` de `2c629d6`, qui n'a changé que la phase `interface` |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout dans cette section a été mesuré avec `measure.py` du dépôt sur le commit `a97e2db`, dont le
programme est celui qui est publié. Chaque tableau donne la valeur la plus basse et la plus haute de
trois exécutions, en millisecondes sauf indication contraire d'une colonne, sauf le tableau de
l'installation unique, avec une valeur par exécution, le tableau de la phase `pause`, avec 15
démarrages par ligne, et celui avec 24 pages, avec une exécution par version. Les bibliothèques
préparées ont été retirées du cache de pages avant chaque exécution du benchmark. Les phases
`written`, `older_written`, `reread`, `long` et `endurance` n'ont pas tourné, comme pour la 0.1.15.
La sortie brute de la passe et des exécutions qui l'ont suivie se trouve dans
`research/2026-12-05-0.1.16/measurement/`.

### Requêtes dans la 0.1.16

Le benchmark de `tests/acceptance.rs`, trois exécutions contre la 0.1.15 et trois contre la 0.1.16,
en alternance, chacune avec environ un processeur d'autres processus.

| Mesure | Échantillons par exécution | Médiane 0.1.15 | p95 0.1.15 | Médiane 0.1.16 | p95 0.1.16 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.529 à 7.338 | 7.566 à 10.901 | 6.507 à 7.015 | 10.617 à 11.100 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 35.191 à 37.377 | 50.419 à 51.073 | 35.823 à 36.272 | 50.349 à 53.149 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.156 à 0.205 | 0.194 à 0.246 | 0.146 à 0.199 | 0.187 à 0.236 |
| Requête après une modification, programme de 7 lignes | 300 | 6.349 à 6.622 | 7.412 à 8.525 | 6.462 à 6.525 | 8.189 à 9.051 |
| Requête après une modification, programme de 59 lignes | 300 | 8.059 à 8.308 | 9.738 à 11.266 | 8.262 à 8.337 | 9.706 à 12.083 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.335 à 10.466 | 11.600 à 22.417 | 10.454 à 10.640 | 12.465 à 15.906 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 37.122 à 40.669 | 47.149 à 50.271 | 37.627 à 39.133 | 47.413 à 49.686 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.496 à 25.659 | 33.707 à 36.199 | 25.471 à 25.541 | 27.134 à 33.381 |
| Requête `fib(27)`, interprétée | 30 | 33.721 à 34.148 | 34.965 à 35.206 | 33.926 à 34.404 | 35.578 à 41.065 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.601 à 0.615 | 0.611 à 0.630 | 0.607 à 0.633 | 0.615 à 0.643 |
| Requête arrêtée par la limite de pas | 10 | 520.766 à 524.282 | 526.133 à 537.256 | 520.962 à 535.270 | 529.731 à 560.337 |

- **Chaque ligne a recoupé la plage de la 0.1.15.** Une requête d'une page préparée de 7 lignes a
  pris de 0.146 à 0.199 ms en médiane contre 0.156 à 0.205 ms, et la première requête après une
  modification de 6.46 à 6.53 ms contre 6.35 à 6.62 ms.
- **La réponse avec un diagnostic se situait en haut de la plage :** de 10.454 à 10.640 ms contre
  10.335 à 10.466 ms. C'est le chemin sur lequel l'analyse note désormais les données du diagnostic.

| Mesure | Échantillons par exécution | Médiane 0.1.15 | p95 0.1.15 | Médiane 0.1.16 | p95 0.1.16 | Plus haute 0.1.16 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 67.063 à 67.082 | 78.150 à 89.571 | 67.054 à 67.057 | 68.307 à 78.387 | 91.014 à 133.961 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.394 à 0.421 | 0.481 à 0.675 | 0.416 à 0.427 | 0.506 à 0.709 | 0.905 à 1.124 |
| Liste lue depuis le stockage | 300 | 0.373 à 0.386 | 0.395 à 0.671 | 0.365 à 0.391 | 0.384 à 0.679 | 0.473 à 0.728 |

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.15 | Plus basse et plus haute 0.1.15 | Médiane 0.1.16 | Plus basse et plus haute 0.1.16 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 41.3 | 33.5 à 1340.4 | 36.0 | 33.5 à 43.9 |
| 0.2 seconde | 27.0 | 24.9 à 41.8 | 26.5 | 25.5 à 42.3 |
| 0.5 seconde | 26.4 | 24.6 à 39.4 | 26.7 | 25.4 à 41.9 |
| 1.0 seconde | 26.5 | 25.5 à 43.6 | 26.3 | 25.1 à 41.9 |

- **La première requête prend autant de temps que dans la 0.1.15,** à 0.5 ms près en médiane, sauf
  la ligne sans pause, où une première requête de la 0.1.15 a pris 1340.4 ms et sa médiane était de
  41.3 ms.

### Pages ordinaires dans la 0.1.16

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.15 | Pas par requête, 0.1.16 | Médiane 0.1.15 | Médiane 0.1.16 | p95 0.1.16 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.170 à 0.206 | 0.149 à 0.171 | 0.171 à 0.233 | 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.226 à 0.267 | 0.224 à 0.261 | 0.294 à 0.330 | 0.38 à 0.39 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.331 à 0.339 | 0.328 à 0.338 | 0.543 à 0.574 | 0.51 à 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.387 à 0.422 | 0.376 à 0.417 | 0.647 à 0.660 | 1.34 à 1.40 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.368 à 0.417 | 0.374 à 0.414 | 0.425 à 0.623 | 1.65 à 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.464 à 0.502 | 0.463 à 0.468 | 0.712 à 0.806 | 1.92 à 1.99 |
| `system.rs` | 101 | 39,775 à 39,959 | 39,775 à 39,915 | 0.505 à 0.528 | 0.496 à 0.505 | 0.669 à 0.871 | 1.33 à 1.36 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 à 0.867 | 0.857 à 0.868 | 0.951 à 0.952 | 4.64 à 4.79 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.042 à 1.096 | 1.050 à 1.098 | 1.153 à 1.248 | 5.29 à 5.60 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.422 à 3.481 | 3.317 à 3.437 | 3.945 à 4.247 | 26.51 à 27.24 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.945 à 9.015 | 8.887 à 9.213 | 10.125 à 10.424 | 88.89 à 90.29 |

- **Chaque programme répond dans les plages de la 0.1.15 ou les recoupe,** avec le même nombre de
  pas ; `system.rs` démarre son `HashMap` avec des octets aléatoires dans les deux versions.

### Le même appel par quatre voies dans la 0.1.16

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` de 8 lignes et
`abstractions.rs` de 196 lignes, interrogées par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Dans la passe, elle a tourné de 17:15 à 17:20, avec 0.10 à 0.12
processeur d'autres processus.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.295 à 0.374 | 0.351 à 0.401 | 0.794 à 0.915 |
| API HTTP : run | `/small` | 8 | 2000 | 0.384 à 0.389 | 0.397 à 0.414 | 0.715 à 0.816 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.408 à 0.410 | 0.423 à 0.450 | 0.738 à 0.853 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.114 à 0.123 | 0.198 à 0.239 | 0.276 à 0.323 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.553 à 0.554 | 0.582 à 0.595 | 1.141 à 1.374 |
| API HTTP : run | `/large` | 196 | 2000 | 0.587 à 0.588 | 0.611 à 0.629 | 1.227 à 1.389 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.617 à 0.619 | 0.645 à 0.675 | 1.130 à 1.220 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.295 à 0.313 | 0.329 à 0.570 | 0.401 à 0.849 |

La première requête après une modification, dans la passe, telle que mesurée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 23.330 à 25.822 | 37.450 à 47.108 | 59.595 à 85.128 |
| API HTTP : write et run | `/small` | 8 | 200 | 24.287 à 25.771 | 41.891 à 45.544 | 58.460 à 98.668 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 23.159 à 24.930 | 38.417 à 48.548 | 66.236 à 375.909 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 20.314 à 23.596 | 33.916 à 36.992 | 51.522 à 56.091 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 37.076 à 37.229 | 43.454 à 49.564 | 51.542 à 258.187 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.472 à 37.740 | 47.529 à 50.064 | 54.724 à 299.986 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.672 à 37.876 | 46.853 à 49.948 | 52.416 à 202.844 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.439 à 36.632 | 42.009 à 43.638 | 46.528 à 269.204 |

- **Après une modification de la petite page, la passe a pris de 20.3 à 25.8 ms,** là où la 0.1.15 a
  pris de 6.13 à 6.78 ms le même jour et de 6.76 à 7.58 ms dans sa section. La grande page a pris de
  36.4 à 37.9 ms, contre 34.0 à 34.7 ms et 36.6 à 37.7 ms. Une page inchangée a recoupé les plages
  de la 0.1.15.
- **Le même programme n'a été plus lent dans aucune exécution après la passe.** Les deux programmes
  côte à côte dans la même boucle de 100 modifications, à 17:36 : la petite page de 6.84 à 7.14 ms
  pour la 0.1.15 et de 6.84 à 7.07 ms pour la 0.1.16, la grande page de 37.4 à 40.8 ms et de 36.6 à
  37.9 ms. La phase seule à 17:40, les phases `pages` et `interface` à 17:47, et `starts`, `pause`,
  `pages` et `interface` à 17:57, chaque fois avec trois exécutions : la petite page de 6.66 à 7.69
  ms par chaque voie, la grande de 37.0 à 42.7 ms. Ces exécutions ont rencontré de 0.94 à 1.23
  processeur d'autres processus, plus que la passe.
- **La phase `interface` a mesuré l'enregistrement et la requête ensemble.** La phase `install` de
  la même passe les mesure séparément, elle aussi avec `examples/calculator.rs` : dans sa première
  exécution, à 17:28, l'enregistrement seul a pris 19.694 ms en médiane et la requête suivante 6.801
  ms ; dans ses exécutions de 17:30 et 17:32, l'enregistrement a pris 0.159 et 0.152 ms. La phase
  `crates`, de 17:25 à 17:27, a pris de 22.04 à 24.79 ms pour un enregistrement et un `GET` d'une
  page de 6 lignes, contre 7.03 à 7.08 ms dans la 0.1.15. Que l'enregistrement ait fait la
  différence dans la phase `interface` elle-même est une conclusion tirée de ces phases, pas une
  mesure de celle-ci. Pourquoi l'enregistrement d'un petit fichier a pris environ 20 ms dans cette
  fenêtre n'est pas déterminé.

Depuis, la phase mesure l'enregistrement et la requête séparément, garde les journaux des deux
serveurs et note la pression sur le disque de `/proc/pressure/io`. `measure.py` enregistre avec
`Path.write_text`, qui tronque, écrit et ferme sans synchronisation, et `write` de l'interface ouvre
avec `truncate` et écrit sans `sync_all`. Une exécution de cette phase seule ainsi, de 18:21 à
18:31, avec 1.02 à 1.03 processeur d'autres processus et de 12 à 17 ms par exécution pendant
lesquelles un processus attendait le disque :

| Voie | Page | Modification jusqu'à la réponse, médiane | Dont l'enregistrement, médiane | L'enregistrement, maximum | Dont la requête, médiane |
| --- | --- | ---: | ---: | ---: | ---: |
| Navigateur | `/small` | 6.854 à 7.186 | 0.109 à 0.137 | 0.217 à 25.263 | 6.741 à 7.051 |
| API HTTP | `/small` | 6.907 à 7.578 | 0.379 à 0.536 | 0.706 à 18.218 | 6.529 à 7.044 |
| MCP sur HTTP | `/small` | 6.929 à 7.614 | 0.393 à 0.537 | 0.749 à 29.651 | 6.520 à 7.072 |
| MCP sur l'entrée standard | `/small` | 6.665 à 6.748 | 0.125 à 0.131 | 0.229 à 26.334 | 6.504 à 6.606 |
| Navigateur | `/large` | 37.205 à 40.264 | 0.162 à 0.217 | 0.300 à 1.264 | 36.965 à 40.033 |
| API HTTP | `/large` | 36.836 à 37.534 | 0.712 à 0.831 | 1.027 à 1.116 | 36.132 à 36.741 |
| MCP sur HTTP | `/large` | 37.108 à 37.623 | 0.773 à 0.861 | 1.050 à 13.225 | 36.327 à 36.739 |
| MCP sur l'entrée standard | `/large` | 40.112 à 40.811 | 0.239 à 0.247 | 0.389 à 0.718 | 39.836 à 40.588 |

- **Dans cette exécution, un enregistrement a pris en médiane environ 0.1 à 0.9 ms, et des
  enregistrements isolés de la petite page jusqu'à 18 à 29 ms.**

### Le playground dans la 0.1.16

La phase `playground`, comme dans la section de la 0.1.13, trois exécutions, chacune un playground
pour 15 sessions sans frontière, avec ses aperçus sur un second port. La page est
`examples/playground/index.rs`, de 124 lignes. Les exécutions ont rencontré de 0.13 à 0.14
processeur d'autres processus.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 7.861 à 8.802 | 8.408 à 10.652 | 8.430 à 12.145 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 71.541 à 73.710 | 82.742 à 87.227 | 87.631 à 89.821 |
| Un aperçu inchangé | 2000 | 0.431 à 0.687 | 0.546 à 0.747 | 1.147 à 1.214 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 24.154 à 25.161 | 34.172 à 35.061 | 38.925 à 176.682 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.842 à 11.110 | 11.503 à 14.960 | 11.555 à 15.686 |
| Le premier aperçu après une réinitialisation | 15 | 70.600 à 72.150 | 75.046 à 85.504 | 84.888 à 89.920 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.388 à 0.463 | 0.472 à 0.502 | 0.968 à 1.084 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 24.076 à 24.228 | 34.132 à 35.489 | 45.083 à 295.380 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 32.1 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.1 à 96.2 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 128.1 à 128.2 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 142.7 à 142.9 MiB |
| Le playground lui-même avec 15 sessions | 1 | 28.9 à 29.0 MiB |

- **Une session démarre en 7.9 à 8.8 ms,** contre 8.37 à 8.42 ms pour la 0.1.15 le même jour, et son
  premier aperçu prend de 71.5 à 73.7 ms, contre 72.4 à 73.4 ms dans sa section. Un enregistrement
  jusqu'à ce que l'aperçu le montre a pris de 24.2 à 25.2 ms, et la même page depuis `serve` de 24.1
  à 24.2 ms dans les mêmes exécutions.
- **Une session occupe de 128.1 à 128.2 MiB dans ses deux processus après son premier aperçu,** comme
  dans la 0.1.15 avec 128.1 à 128.3 MiB.

### Un projet avec une bibliothèque de crates.io dans la 0.1.16

La phase `crates`, comme dans la section de la 0.1.15, trois exécutions seules le 2026-12-05 de
19:20 à 19:21, sous une charge de 0.85 à 0.91, avec 0.03 à 0.04 processeur d'autres processus. Dans
la passe, elle a tourné de 17:25 à 17:27, dans la fenêtre où un enregistrement était lent, voir la
phase `interface` ci-dessus ; les points ci-dessous donnent aussi ces exécutions.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 465.90 à 493.00 |  |  |
| Dont la préparation des dépendances, selon le journal | 1 | 458 à 485 |  |  |
| Les démarrages suivants sur le même projet | 4 | 259.05 à 265.04 | 260.11 à 268.00 |  |
| Dont la préparation des dépendances, selon le journal | 4 | 248 à 252 | 250 à 253 |  |
| Une requête inchangée | 2000 | 0.36 à 0.48 | 0.51 à 0.53 | 35.16 à 35.30 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 6.88 à 7.23 | 8.19 à 8.50 | 11.09 à 41.62 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 260.19 à 263.49 | 265.82 à 268.54 | 270.21 à 275.04 |

- **Les démarrages suivants et une modification de `Cargo.toml` ont pris autant de temps que dans
  la 0.1.15 :** de 259 à 265 ms contre 265 à 279 ms, et de 260 à 263 ms contre 262 à 265 ms ; dans
  la passe, de 267 à 275 ms et de 258 à 261 ms.
- **Une modification de la page a pris de 6.88 à 7.23 ms,** contre 7.03 à 7.08 ms dans la 0.1.15.
  Dans la passe, elle a pris de 22.04 à 24.79 ms en médiane et de 34.86 à 43.69 ms au p95.
- **Le premier démarrage sur le projet a pris de 466 à 493 ms,** contre 405 à 467 ms dans la
  0.1.15 et 506 à 536 ms dans la passe, avec un nouveau dossier du projet dans le dossier de cache à
  chaque exécution. Pourquoi n'a pas été examiné.

### Une installation neuve sous Linux dans la 0.1.16

La phase `install`, trois exécutions, comme décrit sous 0.1.7, depuis le checkout à `a97e2db`, de
17:28 à 17:34. Chaque réponse a été vérifiée pour son statut, sa version, la façon dont elle a été
préparée et son corps.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.9 s | 0.7 s | 1.0 s |
| La toolchain, téléchargée et installée | 22.6 s | 20.6 s | 21.3 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 10.3 s | 10.4 s | 10.4 s |
| Taille de la commande installée | 1,949,696 octets | 1,949,808 octets | 1,949,648 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.59 s | 14.31 s | 14.60 s |
| Dont la préparation de la bibliothèque standard | 14.58 s | 14.30 s | 14.60 s |
| Taille du dossier de cache ensuite | 105,764,226 octets | 105,764,337 octets | 105,764,642 octets |
| Première requête après le premier démarrage, `/calculator` | 112.15 ms | 115.70 ms | 109.60 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.46 à 31.09 | 33.10 à 39.76 | 48.85 à 49.32 | 52.15 à 54.39 |
| Requête inchangée de la page préparée | 2000 | 0.281 | 0.365 à 0.381 | 0.381 à 0.499 | 0.490 à 0.632 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.165 à 6.801 | 8.524 à 9.433 | 22.505 à 23.104 | 24.490 à 27.974 |
| L'enregistrement lui-même | 200 | 0.152 à 19.694 | 46.946 à 469.553 | 0.146 à 0.242 | 0.237 à 10.826 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.335 à 26.798 | 54.376 à 477.129 | 22.691 à 24.202 | 28.271 à 36.115 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.5 à 92.7 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 159.6 à 160.0 MiB |  |

- **L'installation unique a pris de 46.0 à 48.4 secondes,** contre 42.9 à 44.3 secondes dans la
  0.1.15 : la toolchain de 20.6 à 22.6 s contre 18.2 à 19.9 s, la construction de 10.3 à 10.4 s
  contre 9.3 à 9.7 s, et le premier démarrage de 14.3 à 14.6 s contre 14.3 à 14.6 s. La commande
  installée fait de 1,949,648 à 1,949,808 octets, de 80,792 à 81,056 octets de plus que la 0.1.15.
- **La première requête après une modification a pris de 6.2 à 6.8 ms pour
  `examples/calculator.rs`,** contre 6.1 à 6.3 ms, comptée depuis la fin de l'enregistrement, et de
  22.5 à 23.1 ms pour `examples/vorgaenge` contre 22.6 à 22.8 ms. L'enregistrement lui-même a pris
  19.7 ms en médiane dans la première exécution et 0.15 ms dans les deux autres.

### Le premier démarrage et la taille dans la 0.1.16

| Mesure | 0.1.15 | 0.1.16 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.94 à 15.37 s | 14.86 à 15.18 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,881,296 octets tel qu'installé | 1,945,056 octets |
| `cargo build --release` depuis un répertoire cible vide | 9.50 s dans la section de la 0.1.15 | 10.42 s, avec une charge de 2.5 |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 792,072 octets | 792,072 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 34.2 à 36.1 MiB | 34.2 à 36.2 MiB |
| Mémoire résidente du serveur après celles-ci | 34.2 à 36.1 MiB | 34.2 à 36.2 MiB |

Les premiers démarrages des deux versions se recoupent, et la bibliothèque préparée est la même. Le
binaire est plus grand de 3.4 pour cent, 63,760 octets de plus que la 0.1.15 telle qu'installée ; la
0.1.16 ajoute l'émetteur des diagnostics, leurs données et les vérifications d'un lien physique. Sur
les 2,000 préparations du benchmark, le serveur n'a grandi dans aucune des deux versions.

### Mémoire avec 24 pages dans la 0.1.16

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 17:14, et de
nouveau dans deux exécutions ultérieures à 17:47 et 18:11.

| Après | 0.1.15, serveur | 0.1.16, serveur | 0.1.15, processus d'analyse | 0.1.16, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.7 MiB | 27.0 MiB |
| 24 pages, première préparation de chacune | 75.9 MiB | 75.9 MiB | 118.0 MiB | 126.2 MiB |
| la première modification de chaque page | 82.0 MiB | 82.0 MiB | 120.7 MiB | 132.6 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 121.7 MiB | 133.2 MiB |

- **Le serveur prend autant de mémoire que dans la 0.1.15.** Le processus d'analyse de la 0.1.16 se
  situait de 8.2 à 11.9 MiB au-dessus de la 0.1.15 dans cette exécution. Dans les deux exécutions
  ultérieures, il se situait à 119.9 et 123.7 MiB après les 24 pages, contre 125.0 et 119.3 MiB pour
  la 0.1.15, et à 135.1 et 133.6 MiB après la deuxième modification, contre 133.4 et 134.9 MiB ;
  dans sa propre section, la 0.1.15 se situait à 121.0 et 135.0 MiB. Une exécution par version ne
  sépare pas les deux.

## 0.1.15

Mesuré le 2026-12-04 sur la machine Linux décrite dans la 0.0.3, avec la même toolchain et après le
même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.14. Ce qui a changé sur le chemin
d'une requête : une page d'un dossier avec un `Cargo.toml` et un `Cargo.lock` peut appeler les
bibliothèques de ses dépendances, que le serveur prépare avec cargo avant d'afficher son adresse et
de nouveau après une modification de l'un de ces fichiers ; la nouvelle phase `crates` le mesure.
Pour un dossier sans eux, le benchmark et les phases `pause`, `pages`, `interface` et `playground`
comparent le nouveau programme avec la 0.1.14 et la 0.1.13.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 1,864,200 octets tel que mesuré ; le programme publié, avec la vérification au démarrage de `7d48808`, a 1,881,248 octets |
| Comparé avec | `rusterpret` 0.1.14 tel qu'installé depuis crates.io, 1,733,984 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | une passe, de 21:49 à 22:30, avec une charge de 0.07 à 3.26 dans les lignes de son journal ; les 28 attentes de `measure.py` d'une charge inférieure à 0.9 l'ont atteinte, et les exécutions conservées ont rencontré de 0.02 à 0.09 processeurs d'autres processus. La vérification du port a arrêté la phase `crates` deux fois, à 22:14 et à 22:16 ; voir la dernière partie de cette section |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout dans cette section a été mesuré avec `measure.py` du dépôt sur le commit `cf1472e` ; quand la
mesure a commencé, la copie de travail était à `1565303`, qui n'en diffère que par `README.md` et
`CHANGELOG.md`. Son programme est celui qui est publié, à part la vérification au démarrage du
dossier de cache de `7d48808`, qui est venue après la mesure et tourne une fois quand un serveur
démarre ; les phases `interface` et `playground` ont tourné de nouveau avec elle, voir plus bas la
partie sur la vérification au démarrage. Chaque tableau donne la valeur la plus basse et la plus
haute de trois exécutions, en millisecondes sauf si une colonne dit autre chose, sauf le tableau de
l'installation unique, avec une valeur par exécution, le tableau de la phase `pause`, avec 15
démarrages par ligne, et celui des 24 pages, avec une exécution par version. Les bibliothèques
préparées ont été retirées du cache de pages avant chaque exécution du benchmark. Les phases
`written`, `older_written`, `reread`, `long` et `endurance` n'ont pas tourné, comme pour la 0.1.14.
Les phases `crates` et `install` ont tourné à travers une enveloppe autour de `measure.py`, comme le
décrit la dernière partie de cette section. La sortie brute, l'enveloppe et la reproduction du port
se trouvent dans `research/2026-12-04-first-crate/measurement/`.

### Requêtes dans la 0.1.15

Le benchmark de `tests/acceptance.rs`, trois exécutions contre la 0.1.14 et trois contre la 0.1.15,
en alternance. Les exécutions conservées ont rencontré 0.09, 0.07 et 0.04 processeurs d'autres
processus pour la 0.1.14 et 0.06, 0.04 et 0.04 pour la 0.1.15.

| Mesure | Échantillons par exécution | Médiane 0.1.14 | p95 0.1.14 | Médiane 0.1.15 | p95 0.1.15 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.754 à 6.932 | 7.313 à 8.205 | 6.781 à 6.971 | 7.776 à 8.780 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 35.092 à 35.898 | 50.587 à 52.257 | 35.793 à 36.656 | 38.412 à 52.291 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.145 à 0.190 | 0.175 à 0.234 | 0.155 à 0.187 | 0.198 à 0.246 |
| Requête après une modification, programme de 7 lignes | 300 | 6.500 à 6.637 | 7.726 à 9.202 | 6.439 à 6.592 | 7.994 à 9.168 |
| Requête après une modification, programme de 59 lignes | 300 | 8.262 à 8.301 | 9.285 à 11.075 | 8.063 à 8.338 | 9.601 à 11.126 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.276 à 10.522 | 11.311 à 14.395 | 10.142 à 10.420 | 11.443 à 15.607 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.246 à 36.816 | 41.964 à 43.889 | 36.030 à 36.590 | 43.061 à 45.561 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.315 à 25.553 | 27.816 à 33.991 | 25.417 à 25.465 | 26.919 à 27.835 |
| Requête `fib(27)`, interprétée | 30 | 33.239 à 33.537 | 34.643 à 41.899 | 33.423 à 38.567 | 34.617 à 42.918 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.601 à 0.620 | 0.622 à 0.631 | 0.589 à 0.599 | 0.597 à 0.618 |
| Requête arrêtée par la limite de pas | 10 | 514.167 à 518.517 | 525.314 à 527.225 | 513.429 à 538.144 | 522.466 à 561.685 |

- **Chaque ligne a chevauché la plage de la 0.1.14,** sauf `fib(27)` en Rust natif, qui tourne dans
  le processus de test et non dans Rusterpret. Une requête d'une page préparée de 7 lignes a pris de
  0.155 à 0.187 ms en médiane contre 0.145 à 0.190 ms, et la première requête après une modification
  de celle-ci de 6.44 à 6.59 ms contre 6.50 à 6.64 ms.
- **Dans la troisième exécution de la 0.1.15, deux lignes étaient plus hautes :** `fib(27)` a pris
  38.57 ms et la limite de pas 538.1 ms en médiane, là où les deux autres exécutions ont pris de
  33.42 à 34.22 ms et de 513.4 à 520.5 ms, comme la 0.1.14 avec 33.24 à 33.54 ms et 514.2 à 518.5
  ms. L'exécution a rencontré 0.04 processeurs d'autres processus, et pourquoi elle était plus haute
  n'a pas été examiné.
- **Dans chaque exécution, une première requête d'un processus neuf a pris de 918.7 à 947.6 ms,**
  contre 979.3 à 983.7 ms dans la 0.1.14 ; laquelle, cela n'a pas été examiné, comme dans la section
  de la 0.1.14.

| Mesure | Échantillons par exécution | Médiane 0.1.14 | p95 0.1.14 | Médiane 0.1.15 | p95 0.1.15 | Plus haute 0.1.15 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 66.987 à 67.079 | 67.967 à 89.588 | 66.999 à 67.051 | 68.003 à 89.627 | 102.063 à 122.453 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.402 à 0.419 | 0.568 à 0.801 | 0.419 à 0.433 | 0.746 à 0.777 | 1.055 à 1.313 |
| Liste lue depuis le stockage | 300 | 0.364 à 0.387 | 0.431 à 0.638 | 0.370 à 0.384 | 0.402 à 0.578 | 0.697 à 0.711 |

- **Enregistrer un dossier a pris de 67.00 à 67.05 ms en médiane,** contre 66.99 à 67.08 ms. Un
  dossier déjà enregistré a pris de 0.419 à 0.433 ms contre 0.402 à 0.419 ms, et la liste de 0.370 à
  0.384 ms contre 0.364 à 0.387 ms.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase `pause`
: 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.14 | Plus basse et plus haute 0.1.14 | Médiane 0.1.15 | Plus basse et plus haute 0.1.15 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 36.3 | 34.1 à 960.1 | 35.7 | 34.6 à 52.5 |
| 0.2 seconde | 27.3 | 25.8 à 39.1 | 27.3 | 26.3 à 37.1 |
| 0.5 seconde | 27.4 | 25.8 à 37.7 | 26.9 | 26.1 à 42.0 |
| 1.0 seconde | 27.3 | 26.3 à 42.8 | 27.5 | 26.0 à 29.3 |

- **La première requête prend autant de temps que dans la 0.1.14,** à moins de 0.6 ms en médiane sur
  chaque ligne. L'une des 15 premières requêtes de la 0.1.14 sans pause a pris 960.1 ms.

### Pages ordinaires dans la 0.1.15

Les programmes de test du projet et l'exemple de la recette, chacun comme page préparée avec `x=39`
et comme la même fonction compilée nativement dans le processus de test, mesurés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.14 | Pas par requête, 0.1.15 | Médiane 0.1.14 | Médiane 0.1.15 | p95 0.1.15 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.148 à 0.185 | 0.146 à 0.184 | 0.169 à 0.237 | 0.03 à 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.219 à 0.259 | 0.219 à 0.252 | 0.268 à 0.329 | 0.32 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.328 à 0.370 | 0.311 à 0.340 | 0.353 à 0.557 | 0.51 à 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.380 à 0.419 | 0.381 à 0.427 | 0.443 à 0.494 | 1.26 à 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 à 0.376 | 0.370 à 0.417 | 0.469 à 0.626 | 1.54 à 1.62 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.460 à 0.498 | 0.456 à 0.496 | 0.499 à 0.545 | 1.77 à 1.87 |
| `system.rs` | 101 | 39,664 à 39,834 | 39,755 à 39,846 | 0.500 à 0.549 | 0.487 à 0.520 | 0.549 à 0.569 | 1.23 à 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 à 0.863 | 0.821 à 0.858 | 0.944 à 1.040 | 4.49 à 4.53 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.045 à 1.055 | 1.056 à 1.065 | 1.167 à 1.229 | 5.15 à 5.38 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.316 à 3.405 | 3.314 à 3.384 | 3.650 à 4.446 | 24.79 à 26.32 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.822 à 8.925 | 8.918 à 9.055 | 10.061 à 10.383 | 79.05 à 81.11 |

- **Dix des onze programmes répondent dans les plages de la 0.1.14 ou les chevauchent,** avec le
  même nombre de pas ; `system.rs` initialise sa `HashMap` avec des octets aléatoires dans les deux
  versions.
- **`collections.rs` était plus haut dans chaque exécution,** de 1.056 à 1.065 ms contre 1.045 à
  1.055 ms, avec les mêmes pas. Pourquoi n'a pas été examiné.

### Le même appel par quatre voies dans la 0.1.15

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` de 8 lignes et
`abstractions.rs` de 196 lignes, interrogés par quatre voies par un client en Python, avec 0.02 à
0.04 processeurs d'autres processus. La phase ne mesure que le nouveau programme ; les chiffres de
la 0.1.14 sont ceux de sa section.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.291 à 0.354 | 0.367 à 0.370 | 0.836 à 0.912 |
| API HTTP : run | `/small` | 8 | 2000 | 0.321 à 0.383 | 0.397 à 0.405 | 0.558 à 0.688 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.406 à 0.453 | 0.423 à 0.511 | 0.582 à 0.700 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.099 à 0.113 | 0.105 à 0.206 | 0.261 à 0.613 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.555 à 0.621 | 0.587 à 0.667 | 1.115 à 1.181 |
| API HTTP : run | `/large` | 196 | 2000 | 0.585 à 0.587 | 0.611 à 0.617 | 1.117 à 1.144 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.615 à 0.616 | 0.643 à 0.656 | 1.114 à 1.219 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.300 à 0.305 | 0.308 à 0.562 | 0.377 à 0.682 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 6.924 à 7.217 | 7.985 à 10.424 | 10.129 à 46.791 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.250 à 7.498 | 7.817 à 10.360 | 9.165 à 44.615 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.388 à 7.584 | 8.119 à 8.490 | 10.655 à 26.348 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.761 à 6.813 | 7.873 à 9.209 | 14.169 à 30.865 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 37.161 à 37.264 | 43.632 à 44.164 | 50.409 à 56.220 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.350 à 37.529 | 47.669 à 50.923 | 52.140 à 53.581 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.455 à 37.648 | 47.613 à 48.356 | 52.676 à 53.935 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.640 à 36.959 | 42.516 à 43.665 | 46.382 à 54.109 |

- **Après une modification, chaque ligne a chevauché la plage de la 0.1.14 :** de 6.76 à 7.58 ms
  pour la petite page, contre 6.66 à 7.49 ms, et de 36.64 à 37.65 ms pour la grande, contre 36.46 à
  37.78 ms.
- **Pour une page inchangée, deux lignes de la grande page étaient plus hautes dans chaque exécution
  :** l'API HTTP a pris de 0.585 à 0.587 ms en médiane contre 0.580 à 0.582 ms, et MCP sur HTTP de
  0.615 à 0.616 ms contre 0.609 à 0.612 ms, de 0.003 à 0.007 ms de plus. Pourquoi n'a pas été
  examiné. Les autres lignes ont chevauché les plages de la 0.1.14.

### Le playground dans la 0.1.15

La phase `playground`, comme dans la section de la 0.1.13, trois exécutions, chacune un playground
pour 15 sessions sans frontière, avec ses aperçus sur un second port. La page est
`examples/playground/index.rs`, de 124 lignes. Les exécutions ont rencontré 0.03, 0.02 et 0.04
processeurs d'autres processus, avec une charge de 0.95 à 1.01 à leur fin. Le playground n'a pas été
mesuré pour la 0.1.14 ; les chiffres de la 0.1.13 sont ceux de sa section, mesurée sur une machine
occupée.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 7.718 à 8.351 | 8.440 à 10.546 | 8.588 à 10.577 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 72.355 à 73.354 | 74.635 à 86.284 | 79.814 à 86.892 |
| Un aperçu inchangé | 2000 | 0.508 à 0.613 | 0.553 à 0.769 | 1.096 à 1.236 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 23.872 à 24.341 | 26.060 à 27.845 | 34.700 à 37.144 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.751 à 10.764 | 11.549 à 11.910 | 11.578 à 12.382 |
| Le premier aperçu après une réinitialisation | 15 | 70.922 à 73.701 | 75.168 à 77.169 | 76.299 à 85.191 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.373 à 0.441 | 0.454 à 0.581 | 0.910 à 1.096 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.346 à 23.503 | 25.584 à 26.725 | 32.971 à 34.827 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 31.9 à 32.0 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.2 à 96.3 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 128.1 à 128.3 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 142.6 à 142.8 MiB |
| Le playground lui-même avec 15 sessions | 1 | 28.8 MiB |

- **Une session démarre en environ 8 ms, et son premier aperçu prend de 72 à 73 ms,** comme dans la
  0.1.13 avec 7.8 à 8.3 ms et 71 à 74 ms ; une réinitialisation prend 10.8 ms et le premier aperçu
  qui la suit de 71 à 74 ms.
- **Un aperçu inchangé a pris de 0.508 à 0.613 ms en médiane,** de 0.08 à 0.23 ms de plus que la
  même page depuis `serve` dans la même exécution ; dans la 0.1.13, il prenait de 0.507 à 0.512 ms.
  **Un enregistrement jusqu'à ce que l'aperçu le montre a pris de 23.9 à 24.3 ms,** de 0.4 à 1.0 ms
  de plus qu'un enregistrement sur le disque et un `GET` depuis `serve` dans la même exécution.
- **Une session occupe de 128.1 à 128.3 MiB dans ses deux processus après son premier aperçu,**
  contre 127.8 à 127.9 MiB dans la 0.1.13, et de 142.6 à 142.8 MiB après 200 enregistrements, contre
  142.4 à 142.5 MiB. Le serveur d'une session est passé de 31.7 à 31.9 à 32.0 MiB.

### Un projet avec une bibliothèque de crates.io dans la 0.1.15

La phase `crates`, nouvelle dans cette version, trois exécutions. Chacune copie le projet de
l'acceptation, `research/2026-12-04-first-crate/project/`, dont la page de 6 lignes appelle `strsim`
0.11.1, dans un dossier à elle, avec un dossier de cargo dont le `config.toml` prend crates.io dans
la source de répertoire `tests/crates/`, pour que rien ne soit téléchargé. Elle démarre le serveur
cinq fois sur le projet et lit dans son journal combien de temps la préparation des dépendances a
pris, puis demande la page 2,000 fois, enregistre la page 200 fois, à chaque fois avec l'autre des
valeurs `3` et `1`, et enregistre `Cargo.toml` 20 fois avec un commentaire ajouté, chaque
enregistrement suivi d'une requête. Chaque réponse est vérifiée pour sa valeur, et chaque réponse
après un enregistrement pour savoir si cette requête l'a préparée. Les exécutions ont rencontré
0.02, 0.02 et 0.04 processeurs d'autres processus. Un client en Python, une nouvelle connexion pour
chaque requête.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le premier démarrage sur le projet, jusqu'à l'affichage de l'adresse | 1 | 405.27 à 466.72 |  |  |
| Dont la préparation des dépendances, selon le journal | 1 | 398 à 459 |  |  |
| Les démarrages suivants sur le même projet | 4 | 265.31 à 279.32 | 265.71 à 279.72 |  |
| Dont la préparation des dépendances, selon le journal | 4 | 257 à 261 | 258 à 272 |  |
| Une requête inchangée | 2000 | 0.37 à 0.49 | 0.46 à 0.56 | 35.80 à 36.19 |
| Enregistrement et `GET`, la première requête après une modification de la page | 200 | 7.03 à 7.08 | 7.80 à 8.21 | 10.41 à 122.19 |
| Enregistrement et `GET`, la première requête après une modification de `Cargo.toml` | 20 | 262.29 à 265.05 | 268.01 à 270.03 | 268.49 à 281.17 |

- **Une modification de la page est aussi rapide que dans un dossier sans `Cargo.toml` :** de 7.03 à
  7.08 ms de l'enregistrement à la réponse, là où la petite page de la phase `interface`, de 8
  lignes et sans bibliothèque, a pris de 6.92 à 7.22 ms enregistrée et demandée comme le fait un
  navigateur. Une requête inchangée a pris de 0.37 à 0.49 ms.
- **Un démarrage sur le projet, et la première requête après une modification de `Cargo.toml`,
  prennent environ un quart de seconde de plus,** pour cargo : un démarrage suivant a pris de 265 à
  279 ms jusqu'à l'adresse, dont 257 à 261 ms pour la préparation des dépendances, et une
  modification de `Cargo.toml` de 262 à 265 ms jusqu'à la réponse.
- **Le premier démarrage d'une exécution a pris 405.27, 466.72 et 461.73 ms,** dont 398, 459 et 454
  ms pour la préparation. Le dossier de cache garde ce que cargo a vérifié dans un dossier par
  projet ; dans la deuxième et la troisième exécution, le dossier du projet était nouveau, tandis
  que le dossier de la première exécution avait été préparé auparavant, par les deux tentatives que
  la vérification du port a arrêtées et par la reproduction du port. Ce que le premier démarrage de
  la première exécution a fait de plus que les suivants n'a pas été examiné.

### Une installation neuve sous Linux dans la 0.1.15

La phase `install`, trois exécutions, comme décrit dans la 0.1.7, depuis la copie de travail à
`cf1472e`, de 22:25 à 22:30. Un premier démarrage de la phase à 22:23 a enregistré la copie de
travail comme modifiée, parce que l'enveloppe y avait laissé un dossier de Python compilé,
`__pycache__` ; il a été arrêté après sa première exécution, le dossier a été supprimé, et ses
chiffres ne sont pas utilisés. Chaque réponse a été vérifiée pour son statut, sa version, la façon
dont elle a été préparée et son corps. Les exécutions ont commencé avec une charge de 0.84 à 0.88.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.8 s | 0.7 s | 0.7 s |
| La toolchain, téléchargée et installée | 18.6 s | 18.2 s | 19.9 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 9.5 s | 9.7 s | 9.3 s |
| Taille de la commande installée | 1,868,856 octets | 1,868,776 octets | 1,868,752 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.57 s | 14.30 s | 14.44 s |
| Dont la préparation de la bibliothèque standard | 14.56 s | 14.30 s | 14.43 s |
| Taille du dossier de cache ensuite | 105,764,329 octets | 105,764,201 octets | 105,764,605 octets |
| Première requête après le premier démarrage, `/calculator` | 109.58 ms | 124.84 ms | 113.06 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.11 à 30.77 | 31.28 à 32.90 | 47.52 à 48.64 | 49.37 à 50.64 |
| Requête inchangée de la page préparée | 2000 | 0.279 à 0.292 | 0.355 à 0.390 | 0.370 à 0.504 | 0.480 à 0.534 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.111 à 6.317 | 8.627 à 9.428 | 22.556 à 22.759 | 24.346 à 27.285 |
| L'enregistrement lui-même | 200 | 0.146 à 0.151 | 172.888 à 348.331 | 0.078 à 0.121 | 0.219 à 0.230 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.271 à 6.490 | 182.588 à 355.903 | 22.743 à 22.866 | 24.620 à 27.369 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 6 à 8 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.5 à 92.6 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 156.3 à 160.4 MiB |  |

Ce que disent les chiffres, par rapport à la section de la 0.1.14 :

- **L'installation unique a pris de 42.9 à 44.3 secondes,** contre 43.9 à 44.7 secondes dans la
  0.1.14 : la toolchain de 18.2 à 19.9 s contre 20.3 à 21.0 s, la compilation de 9.3 à 9.7 s contre
  8.8 à 8.9 s, et le premier démarrage de 14.3 à 14.6 s contre 13.9 à 14.4 s. La commande installée
  a de 1,868,752 à 1,868,856 octets, de 130,176 à 130,480 octets de plus que la 0.1.14.
- **La première requête après un démarrage du serveur a pris de 30.1 à 30.8 ms pour
  `examples/calculator.rs`,** contre 29.7 à 30.1 ms, et de 47.5 à 48.6 ms pour `examples/vorgaenge`
  contre 48.5 à 48.6 ms. La première requête après une modification a pris de 6.1 à 6.3 ms contre
  6.1 à 6.3 ms, comptée à partir de la fin de l'enregistrement, et une requête inchangée de 0.279 à
  0.292 ms contre 0.278 à 0.377 ms.
- **L'enregistrement lui-même a pris 0.15 ms en médiane et de 173 à 348 ms au p95** pour la petite
  page ; le disque est un disque dur.

### Le premier démarrage et la taille dans la 0.1.15

| Mesure | 0.1.14 | 0.1.15 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.03 à 14.71 s | 14.64 à 14.83 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,733,984 octets tel qu'installé | 1,864,200 octets |
| `cargo build --release` depuis un répertoire cible vide | 8.80 s dans la section de la 0.1.14 | 9.50 s, avec une charge de 0.87 |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 792,072 octets | 792,072 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 35.9 MiB | 34.1 à 36.1 MiB |
| Mémoire résidente du serveur après celles-ci | 35.9 MiB | 34.1 à 36.1 MiB |

Les premiers démarrages des deux versions se chevauchent. La bibliothèque préparée est la même. Le
binaire est 7.5 pour cent plus grand, 130,216 octets de plus que la 0.1.14 telle qu'installée ; la
0.1.15 ajoute la préparation des dépendances avec cargo et ses vérifications. Sur les 2,000
préparations du benchmark, le serveur n'a grandi dans aucune des deux versions.

### Mémoire avec 24 pages dans la 0.1.15

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 22:10, avec une
charge de 0.6 à 0.7.

| Après | 0.1.14, serveur | 0.1.15, serveur | 0.1.14, processus d'analyse | 0.1.15, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.3 MiB | 26.3 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 75.9 MiB | 126.2 MiB | 121.0 MiB |
| la première modification de chaque page | 82.0 MiB | 82.0 MiB | 132.3 MiB | 133.9 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 133.7 MiB | 135.0 MiB |

- **Le serveur prend autant de mémoire que dans la 0.1.14.** Le processus d'analyse était 5.2 MiB en
  dessous de la 0.1.14 après la première préparation des 24 pages et 1.6 et 1.3 MiB au-dessus après
  les deux modifications, avec une exécution chacune ; dans la 0.1.14, les mêmes lignes étaient
  entre 2.7 MiB en dessous et 8.5 MiB au-dessus de la 0.1.13.

### La vérification au démarrage, mesurée de nouveau dans la 0.1.15

La vérification au démarrage du dossier de cache a changé après la mesure, jusqu'à `7d48808` :
chaque démarrage résout désormais une fois le chemin du dossier de cache, et un démarrage avec
l'interface active le parcourt partie par partie. Les phases `interface` et `playground` démarrent
des serveurs et des sessions avec l'interface active et ont tourné de nouveau sur `7d48808` le
2026-12-05, de 13:27 à 13:31, trois exécutions chacune, avec 0.02 à 0.04 processeurs d'autres
processus. La machine avait été redémarrée ce jour-là à 05:31 ; ces exécutions ne partagent donc pas
le démarrage de la machine avec les tableaux ci-dessus et ne les remplacent pas. La sortie brute se
trouve dans `research/2026-12-04-first-crate/measurement/start-check/`.

- **Aucune requête n'a été plus lente.** Chaque ligne de la phase `interface` a chevauché son
  tableau ou est restée en dessous : la première requête après une modification a pris de 6.13 à
  6.78 ms pour la petite page et de 34.00 à 34.74 ms pour la grande, contre 6.76 à 7.58 ms et 36.64
  à 37.65 ms. La même page depuis `serve`, sans l'interface, a été plus rapide elle aussi, de 21.15
  à 21.40 ms pour un enregistrement et un `GET` contre 23.35 à 23.50 ms ; la différence vient donc
  avec le redémarrage de la machine et non avec le code.
- **Le démarrage d'une session a pris de 8.37 à 8.42 ms en médiane,** contre 7.72 à 8.35 ms, et une
  réinitialisation de 10.87 à 10.90 ms contre 10.75 à 10.76 ms. Une session démarre un serveur avec
  l'interface active, qui fait la vérification. Si la différence tient à la vérification ou au
  redémarrage de la machine n'a pas été mesuré à part.

### La vérification du port dans la 0.1.15

Avant chaque serveur qu'il démarre, `measure.py` vérifie que son port est libre. La phase `crates`
démarre le serveur cinq fois de suite et arrête chaque démarrage juste après qu'il a affiché son
adresse. À 22:14 et à 22:16, la vérification a trouvé le port occupé environ une seconde après le
début de la phase, et la mesure s'est arrêtée. La reproduction dans
`research/2026-12-04-first-crate/measurement/port-release.py` démarre le serveur 50 fois de la même
façon : dans 5 démarrages, le socket d'écoute était encore lié après l'arrêt du processus et
l'attente de celui-ci, tenu par aucun processus, et de nouveau libre en moins d'une milliseconde
(`port-release.txt`) ; une première reproduction qui n'a pas été conservée en a trouvé 3 sur 25. De
nombreuses connexions dans l'état `TIME-WAIT` n'en sont pas la cause : après 3,000 requêtes, le port
était libre.

Les phases `crates` et `install` ont ensuite tourné à travers
`research/2026-12-04-first-crate/measurement/measure-retry.py`, qui enveloppe la vérification du
port de `measure.py` pour qu'elle attende le port jusqu'à 2 secondes ; elle a attendu deux fois, 10
ms à chaque fois, les deux fois dans la phase `crates`. `measure.py` a reçu la même modification
après la mesure, dans `e1536ad`, et la phase `crates` a ensuite tourné trois fois de suite sans
l'enveloppe. Cela ne concerne que la mesure : aucun test ne démarre un serveur deux fois sur un port
fixe, et une personne ne redémarre pas un serveur en moins d'une milliseconde.

## 0.1.14

Mesuré le 2026-12-04 sur la machine Linux décrite dans la 0.0.3, avec la même toolchain et après le
même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.13. Ce qui a changé sur le chemin
d'une requête : un serveur avec l'interface pour les programmes active compare l'en-tête `Host`
d'une requête venue du réseau à ses propres noms avant de répondre ; sans l'interface, il vérifie
seulement que l'interface est désactivée. L'interpréteur, la préparation et le playground n'ont pas
changé.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 1,733,920 octets |
| Comparé avec | `rusterpret` 0.1.13 tel qu'installé depuis crates.io, 1,727,488 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | un passage, de 18:27 à 18:55, avec une charge de 0.40 à 2.30 ; les 19 attentes de `measure.py` d'une charge inférieure à 0.9 l'ont atteinte, et les exécutions conservées ont rencontré 0.02 à 0.06 processeurs d'autres processus |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout dans cette section a été mesuré avec `measure.py` du dépôt sur le commit `9311720`, dont le
programme est celui qui est publié, à part le numéro de version, que `Cargo.toml` donnait encore
comme 0.1.13 ; la version publiée modifie en plus un test. Chaque tableau donne la valeur la plus
basse et la plus haute de trois exécutions, en millisecondes sauf si une colonne dit autre chose,
sauf le tableau de l'installation unique, avec une valeur par exécution, le tableau de la phase
`pause`, avec 15 démarrages par ligne, et celui des 24 pages, avec une exécution par version. Les
bibliothèques préparées ont été retirées du cache de pages avant chaque exécution du benchmark. Les
phases `written`, `long` et `endurance` n'ont pas tourné, parce que l'interpréteur et la préparation
n'ont pas changé, et `playground` n'a pas tourné, parce que les sessions d'un playground n'écoutent
sur aucun port et que le playground répond à ses propres requêtes. La sortie brute se trouve dans
`research/2026-12-04-clients/measure/`.

### Requêtes dans la 0.1.14

Le benchmark de `tests/acceptance.rs`, trois exécutions contre la 0.1.13 et trois contre la 0.1.14,
en alternance. Les exécutions conservées ont rencontré 0.06, 0.04 et 0.04 processeurs d'autres
processus pour la 0.1.13 et 0.04, 0.03 et 0.04 pour la 0.1.14.

| Mesure | Échantillons par exécution | Médiane 0.1.13 | p95 0.1.13 | Médiane 0.1.14 | p95 0.1.14 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.867 à 6.883 | 9.165 à 10.820 | 6.788 à 7.148 | 7.564 à 10.814 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 35.705 à 36.788 | 49.160 à 53.057 | 35.577 à 37.553 | 46.033 à 58.433 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.145 à 0.185 | 0.177 à 0.222 | 0.156 à 0.186 | 0.209 à 0.239 |
| Requête après une modification, programme de 7 lignes | 300 | 6.447 à 6.618 | 7.535 à 8.958 | 6.502 à 6.712 | 7.404 à 8.914 |
| Requête après une modification, programme de 59 lignes | 300 | 7.998 à 8.352 | 8.895 à 12.225 | 8.189 à 8.329 | 9.321 à 9.567 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.286 à 10.407 | 11.099 à 15.307 | 10.330 à 10.393 | 11.079 à 16.363 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.403 à 36.738 | 43.328 à 46.736 | 36.591 à 36.785 | 43.066 à 43.514 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.248 à 25.423 | 27.169 à 27.758 | 25.323 à 25.428 | 26.698 à 27.121 |
| Requête `fib(27)`, interprétée | 30 | 33.606 à 33.696 | 34.949 à 36.848 | 33.414 à 33.585 | 34.417 à 34.909 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.550 à 0.597 | 0.558 à 0.606 | 0.565 à 0.586 | 0.577 à 0.592 |
| Requête arrêtée par la limite de pas | 10 | 515.185 à 521.239 | 521.624 à 569.365 | 512.346 à 516.297 | 521.449 à 528.140 |

- **Chaque ligne a chevauché la plage de la 0.1.13 sauf une :** `fib(27)` a pris de 33.41 à 33.59 ms
  en médiane contre 33.61 à 33.70 ms, avec l'interpréteur inchangé ; pourquoi il était plus bas n'a
  pas été examiné. Une requête d'une page préparée de 7 lignes a pris de 0.156 à 0.186 ms contre
  0.145 à 0.185 ms, et la première requête après une modification de celle-ci de 6.50 à 6.71 ms
  contre 6.45 à 6.62 ms. Dans chaque exécution des deux versions, une première requête d'un
  processus neuf a pris de 869 à 942 ms ; laquelle, cela n'a pas été examiné.

| Mesure | Échantillons par exécution | Médiane 0.1.13 | p95 0.1.13 | Médiane 0.1.14 | p95 0.1.14 | Plus haute 0.1.14 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 66.974 à 67.050 | 67.932 à 68.242 | 66.968 à 66.983 | 67.901 à 68.242 | 89.475 à 145.155 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.426 à 0.429 | 0.568 à 0.769 | 0.404 à 0.419 | 0.729 à 0.752 | 1.043 à 1.308 |
| Liste lue depuis le stockage | 300 | 0.367 à 0.378 | 0.397 à 0.444 | 0.363 à 0.385 | 0.390 à 0.653 | 0.679 à 0.702 |

- **Enregistrer un dossier a pris de 66.97 à 66.98 ms en médiane,** contre 66.97 à 67.05 ms. Un
  dossier déjà enregistré a pris de 0.404 à 0.419 ms contre 0.426 à 0.429 ms, et la liste de 0.363 à
  0.385 ms contre 0.367 à 0.378 ms.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase `pause`
: 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.13 | Plus basse et plus haute 0.1.13 | Médiane 0.1.14 | Plus basse et plus haute 0.1.14 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 36.9 | 34.1 à 48.2 | 37.4 | 34.4 à 50.9 |
| 0.2 seconde | 27.3 | 25.6 à 43.8 | 27.0 | 25.9 à 40.5 |
| 0.5 seconde | 27.3 | 26.2 à 27.8 | 27.2 | 25.9 à 38.1 |
| 1.0 seconde | 26.9 | 26.1 à 36.4 | 27.4 | 26.1 à 28.8 |

- **La première requête prend autant de temps que dans la 0.1.13,** à moins de 0.5 ms en médiane sur
  chaque ligne.

### Pages ordinaires dans la 0.1.14

Les programmes de test du projet et l'exemple de la recette, chacun comme page préparée avec `x=39`
et comme la même fonction compilée nativement dans le processus de test, mesurés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.13 | Pas par requête, 0.1.14 | Médiane 0.1.13 | Médiane 0.1.14 | p95 0.1.14 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.144 à 0.191 | 0.153 à 0.171 | 0.189 à 0.219 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.253 à 0.262 | 0.220 à 0.230 | 0.248 à 0.315 | 0.36 à 0.39 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.330 à 0.364 | 0.321 à 0.384 | 0.414 à 0.472 | 0.51 à 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.378 à 0.431 | 0.378 à 0.422 | 0.479 à 0.626 | 1.29 à 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 à 0.422 | 0.377 à 0.402 | 0.459 à 0.622 | 1.60 à 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.458 à 0.466 | 0.460 à 0.495 | 0.492 à 0.534 | 1.79 à 1.93 |
| `system.rs` | 101 | 39,775 à 39,852 | 39,775 à 39,785 | 0.485 à 0.529 | 0.507 à 0.524 | 0.540 à 0.582 | 1.20 à 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.858 à 0.879 | 0.829 à 0.845 | 0.985 à 1.012 | 4.48 à 4.77 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.047 à 1.076 | 1.041 à 1.049 | 1.111 à 1.197 | 5.13 à 5.47 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.378 à 3.451 | 3.369 à 3.395 | 3.995 à 4.490 | 26.80 à 27.17 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.025 à 9.068 | 8.922 à 9.069 | 9.937 à 10.400 | 85.10 à 91.10 |

- **Neuf des onze programmes répondent dans les plages de la 0.1.13 ou les chevauchent,** avec le
  même nombre de pas ; `system.rs` démarre sa `HashMap` à partir d'octets aléatoires dans les deux
  versions.
- **`waiting.rs` et `details.rs` étaient plus bas dans chaque exécution,** de 0.220 à 0.230 ms
  contre 0.253 à 0.262 ms et de 0.829 à 0.845 ms contre 0.858 à 0.879 ms, avec les mêmes pas.
  L'interpréteur n'a pas changé, et pourquoi ils étaient plus bas n'a pas été examiné.

### Le même appel par quatre voies dans la 0.1.14

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python, avec 0.02 à
0.04 processeurs d'autres processus. La phase ne mesure que le nouveau programme ; les chiffres de
la 0.1.13 sont ceux de sa section. Les deux serveurs ont l'interface active, si bien que chaque
requête d'un navigateur et de l'API HTTP passe par la comparaison de son en-tête `Host`.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.293 à 0.393 | 0.324 à 0.427 | 0.617 à 0.856 |
| API HTTP : run | `/small` | 8 | 2000 | 0.318 à 0.379 | 0.394 à 0.397 | 0.631 à 0.867 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.402 à 0.459 | 0.419 à 0.494 | 0.549 à 0.714 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.091 à 0.107 | 0.097 à 0.113 | 0.148 à 0.178 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.548 à 0.617 | 0.578 à 0.648 | 1.037 à 1.253 |
| API HTTP : run | `/large` | 196 | 2000 | 0.580 à 0.582 | 0.606 à 0.618 | 1.141 à 1.210 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.609 à 0.612 | 0.640 à 0.653 | 1.037 à 1.270 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.298 à 0.307 | 0.317 à 0.566 | 0.390 à 0.671 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 6.656 à 7.106 | 7.343 à 8.398 | 10.631 à 59.537 |
| API HTTP : write et run | `/small` | 8 | 200 | 6.858 à 7.442 | 7.393 à 7.969 | 8.831 à 30.426 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 6.836 à 7.492 | 7.638 à 8.293 | 9.793 à 69.949 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.754 à 6.786 | 7.748 à 8.392 | 12.054 à 45.564 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 36.405 à 37.408 | 43.195 à 45.344 | 52.074 à 58.543 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.331 à 37.528 | 47.112 à 51.229 | 53.127 à 55.620 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.589 à 37.780 | 47.378 à 51.004 | 52.468 à 55.564 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.460 à 36.686 | 42.825 à 43.798 | 50.379 à 52.657 |

- **Après une modification, chaque ligne a chevauché la plage de la 0.1.13 ou est restée en dessous
  :** de 6.66 à 7.49 ms pour la petite page, contre 6.82 à 7.59 ms, et de 36.46 à 37.78 ms pour la
  grande, contre 36.59 à 38.24 ms.
- **Pour une page inchangée, la première exécution était plus haute sur trois lignes :** un `GET` a
  pris en médiane 0.393 ms pour la petite page et 0.617 ms pour la grande, là où les deux autres
  exécutions ont pris de 0.293 à 0.350 ms et de 0.548 à 0.550 ms, comme la 0.1.13 avec 0.282 à 0.349
  ms et 0.489 à 0.551 ms, et MCP sur HTTP a pris 0.459 ms contre 0.402 à 0.403 ms ; l'API HTTP a
  pris 0.318 ms dans la même exécution, moins que dans la 0.1.13. Les autres lignes sont restées à
  moins de 0.012 ms des plages de la 0.1.13. Si la comparaison de l'en-tête `Host` coûte quelque
  chose n'a pas été mesuré à part.

### Une installation neuve sous Linux dans la 0.1.14

La phase `install`, trois exécutions, comme décrit dans la 0.1.7, depuis la copie de travail à
`9311720`, dont le programme est celui qui est publié, à part le numéro de version, que `Cargo.toml`
donnait encore comme 0.1.13 ; c'est pourquoi la sortie brute nomme la 0.1.13. Chaque réponse a été
vérifiée pour son statut, sa version, la façon dont elle a été préparée et son corps. Les exécutions
ont commencé avec une charge de 0.83 à 0.84.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.7 s | 0.7 s | 0.8 s |
| La toolchain, téléchargée et installée | 21.0 s | 20.4 s | 20.3 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 8.9 s | 8.8 s | 8.9 s |
| Taille de la commande installée | 1,738,576 octets | 1,738,376 octets | 1,738,536 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.11 s | 14.36 s | 13.90 s |
| Dont la préparation de la bibliothèque standard | 14.10 s | 14.35 s | 13.90 s |
| Taille du dossier de cache ensuite | 105,764,320 octets | 105,764,447 octets | 105,764,724 octets |
| Première requête après le premier démarrage, `/calculator` | 115.80 ms | 110.47 ms | 112.79 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 29.69 à 30.09 | 30.86 à 39.72 | 48.54 à 48.58 | 50.60 à 53.27 |
| Requête inchangée de la page préparée | 2000 | 0.278 à 0.377 | 0.350 à 0.407 | 0.503 à 0.505 | 0.533 à 0.541 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.105 à 6.274 | 8.692 à 9.011 | 22.713 à 22.888 | 24.181 à 29.193 |
| L'enregistrement lui-même | 200 | 0.090 à 0.155 | 181.182 à 258.586 | 0.078 à 0.145 | 0.154 à 0.197 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.246 à 6.435 | 188.848 à 266.902 | 22.832 à 23.040 | 24.280 à 29.415 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 ms | 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.5 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 153.3 à 159.6 MiB |  |

Ce que disent les chiffres, par rapport à la section de la 0.1.13, mesurée sur une machine occupée :

- **L'installation unique a pris de 43.9 à 44.7 secondes,** contre 52.2 à 62.2 secondes dans la
  0.1.13 : la toolchain de 20.3 à 21.0 s contre 25.0 à 30.1 s, la compilation de 8.8 à 8.9 s contre
  9.7 à 11.5 s, et le premier démarrage de 13.9 à 14.4 s contre 16.6 à 16.9 s, avec une charge plus
  faible. La commande installée fait de 1,738,376 à 1,738,576 octets, de 6,208 à 6,448 octets de
  plus que la 0.1.13.
- **La première requête après un démarrage du serveur et la première requête après une modification
  prennent autant de temps que dans la 0.1.13 ou moins :** de 29.7 à 30.1 ms contre 30.1 à 30.4 ms,
  et de 6.1 à 6.3 ms contre 6.3 à 8.0 ms pour `examples/calculator.rs`, compté à partir de la fin de
  l'enregistrement. Une requête inchangée a pris 0.278 et 0.286 ms dans deux exécutions, comme
  avant, et 0.377 ms dans la deuxième.
- **L'enregistrement lui-même a pris de 0.09 à 0.16 ms en médiane et de 181 à 259 ms au p95** pour
  la petite page ; le disque est un disque dur.

### Le premier démarrage et la taille dans la 0.1.14

| Mesure | 0.1.13 | 0.1.14 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.61 à 14.77 s | 14.32 à 14.89 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,727,488 octets tel qu'installé | 1,733,920 octets |
| `cargo build --release` depuis un répertoire cible vide | 8.62 s dans la section de la 0.1.13 | 8.80 s, à une charge de 0.86 |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 792,072 octets | 792,072 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 34.0 à 35.9 MiB | 34.0 à 35.9 MiB |
| Mémoire résidente du serveur après celles-ci | 34.0 à 35.9 MiB | 34.0 à 35.9 MiB |

Les premiers démarrages des deux versions se chevauchent. La bibliothèque préparée est la même. Le
binaire est plus grand de 0.4 pour cent, 6,432 octets de plus que la 0.1.13 installée. Sur les 2,000
préparations du benchmark, le serveur n'a grandi dans aucune des deux versions.

### Mémoire avec 24 pages dans la 0.1.14

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 18:47, avec une
charge de 0.6.

| Après | 0.1.13, serveur | 0.1.14, serveur | 0.1.13, processus d'analyse | 0.1.14, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 75.9 MiB | 118.2 MiB | 126.7 MiB |
| la première modification de chaque page | 82.0 MiB | 82.0 MiB | 134.2 MiB | 131.5 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 134.8 MiB | 132.6 MiB |

- **Le serveur prend autant de mémoire que dans la 0.1.13.** Le processus d'analyse était 8.5 MiB
  au-dessus de la 0.1.13 après la première préparation des 24 pages et 2.7 et 2.2 MiB en dessous
  après les deux modifications, avec une exécution chacune. Le code du processus d'analyse n'a pas
  changé ; dans la 0.1.13, la même ligne se situait entre 2.3 MiB en dessous et 2.7 MiB au-dessus de
  la 0.1.12.

## 0.1.13

Mesuré le 2026-12-04 sur la machine Linux décrite sous 0.0.3, avec la même toolchain et après le
même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.12, en deux passages (voir la
charge plus bas). Ce qui a changé sur le chemin d'une requête : pour `serve` et `mcp`, seulement
l'endroit où les octets de l'en-tête d'une requête sont gardés pendant sa lecture, afin que la
réponse à une requête qui ne peut pas être lue puisse recevoir les en-têtes de la porte qu'elle a
atteinte ; le serveur transmet une telle réponse sans la changer. La nouveauté est le playground,
qui a une phase à lui.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les valeurs par défaut de cargo, binaire de 1,727,504 octets |
| Comparé avec | `rusterpret` 0.1.12 tel qu'installé depuis crates.io, 1,516,368 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | deux passages. Le premier, de 14:08 à 15:27, a exécuté toutes les phases pendant qu'un autre projet de la machine exécutait ses tests et ses compilations, avec une charge de la dernière minute allant jusqu'à 54 (`rustc` et `rust-lld` pour ses crates) ; 2 des 24 attentes de `measure.py` d'une charge inférieure à 0.9 l'ont atteinte. Ses phases `benchmarks` et `starts` ne permettaient pas de comparaison et ont été exécutées à nouveau, avec `pause` et `interface`, dans un deuxième passage de 15:40 à 16:15, à une charge de 0.4 à 3.5, où 10 attentes sur 17 ont atteint le seuil et où les exécutions conservées ont rencontré 0.02 à 1.06 processeurs d'autres processus. Les tableaux de ces quatre phases sont ceux du deuxième passage ; le premier passage est décrit à la fin de cette section et conservé dans `research/2026-12-04-playground/measure/` |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout dans cette section a été mesuré avec `measure.py` du dépôt sur le commit `aa1e014`, dont le
code est le code publié à part le numéro de version, que `Cargo.toml` donnait encore comme 0.1.12.
Chaque tableau donne la valeur la plus basse et la plus haute de trois exécutions, en millisecondes
sauf si une colonne dit autre chose, à l'exception du tableau de la mise en place unique, avec une
valeur par exécution, du tableau de la phase `pause`, avec 15 démarrages par ligne, et de celui à
24 pages, avec une exécution par version. Les bibliothèques préparées ont été retirées du cache de
pages avant chaque exécution du benchmark. Les phases `written`, `long` et `endurance` n'ont pas
été exécutées pour la 0.1.13 : le code de l'interpréteur et de la préparation n'a pas changé.

### Requêtes dans la 0.1.13

Le benchmark de `tests/acceptance.rs`, trois exécutions contre la 0.1.12 et trois contre la
0.1.13, en alternance, dans le deuxième passage. Les exécutions conservées ont rencontré 1.04, 1.06
et 0.51 processeurs d'autres processus pour la 0.1.12 et 0.75, 0.48 et 0.15 pour la 0.1.13.

| Mesure | Échantillons par exécution | Médiane 0.1.12 | p95 0.1.12 | Médiane 0.1.13 | p95 0.1.13 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.860 à 7.330 | 10.145 à 11.102 | 6.742 à 7.330 | 7.583 à 9.914 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 36.009 à 37.749 | 46.652 à 52.253 | 35.191 à 41.117 | 38.647 à 51.099 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.160 à 0.174 | 0.206 à 0.259 | 0.159 à 0.186 | 0.224 à 0.228 |
| Requête après une modification, programme de 7 lignes | 300 | 6.614 à 6.704 | 7.472 à 29.795 | 6.351 à 9.865 | 7.602 à 35.831 |
| Requête après une modification, programme de 59 lignes | 300 | 8.278 à 8.543 | 9.355 à 36.347 | 7.949 à 22.450 | 11.102 à 39.586 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.287 à 14.336 | 11.785 à 38.417 | 10.278 à 24.108 | 10.997 à 39.159 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.243 à 38.483 | 46.623 à 51.133 | 36.647 à 37.899 | 45.588 à 49.275 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.301 à 25.611 | 30.756 à 34.832 | 25.419 à 25.990 | 26.751 à 35.791 |
| Requête `fib(27)`, interprétée | 30 | 33.827 à 34.724 | 35.392 à 36.770 | 33.337 à 33.853 | 34.476 à 35.172 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.610 à 0.620 | 0.619 à 0.630 | 0.617 à 0.667 | 0.629 à 0.675 |
| Requête arrêtée par la limite de pas | 10 | 525.397 à 532.090 | 545.978 à 552.805 | 516.398 à 527.815 | 524.712 à 555.037 |

- **Une requête d'une page préparée de 7 lignes a pris 0.159 à 0.186 ms en médiane,** contre 0.160
  à 0.174 ms, et chaque ligne a chevauché la plage de la 0.1.12. Dans la première exécution de la
  0.1.13, avec 0.75 processeurs d'autres processus, trois lignes étaient plus hautes : la première
  requête après une modification a pris 9.87, 22.45 et 24.11 ms en médiane pour le programme de
  7 lignes, celui de 59 lignes et l'erreur de type, là où ses deux autres exécutions ont pris 6.35 à
  6.41, 7.95 à 8.12 et 10.28 à 10.36 ms, comme la 0.1.12 avec 6.61 à 6.70, 8.28 à 8.54 et 10.29 à
  14.34 ms.

| Mesure | Échantillons par exécution | Médiane 0.1.12 | p95 0.1.12 | Médiane 0.1.13 | p95 0.1.13 | Plus haute 0.1.13 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 67.079 à 111.681 | 86.514 à 177.960 | 67.036 à 68.028 | 68.298 à 189.929 | 100.287 à 823.904 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.404 à 0.438 | 0.491 à 0.756 | 0.405 à 0.432 | 0.482 à 0.683 | 0.922 à 1.205 |
| Liste lue depuis le stockage | 300 | 0.376 à 0.398 | 0.426 à 0.698 | 0.366 à 0.427 | 0.409 à 0.447 | 0.697 à 0.745 |

- **Enregistrer un dossier, ce qui attend deux fois le disque dur, a pris 67.04 à 68.03 ms en
  médiane,** contre 67.08 à 111.68 ms ; la plus haute, la troisième exécution de la 0.1.12, a
  rencontré 0.51 processeurs d'autres processus, et ce qui l'a ralentie n'a pas été examiné. Un
  dossier déjà enregistré a pris 0.405 à 0.432 ms contre 0.404 à 0.438 ms, et la liste 0.366 à
  0.427 ms contre 0.376 à 0.398 ms.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` dans le deuxième passage : 15 démarrages du serveur avec `examples/calculator.rs` par
ligne.

| Pause avant la première requête | Médiane 0.1.12 | Plus basse et plus haute 0.1.12 | Médiane 0.1.13 | Plus basse et plus haute 0.1.13 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 37.8 | 34.6 à 44.5 | 35.5 | 34.2 à 50.1 |
| 0.2 seconde | 27.7 | 26.0 à 40.3 | 27.6 | 25.9 à 41.9 |
| 0.5 seconde | 27.9 | 26.6 à 43.0 | 27.6 | 26.8 à 38.4 |
| 1.0 seconde | 27.1 | 25.7 à 30.0 | 27.1 | 25.7 à 39.4 |

- **La première requête prend autant de temps que dans la 0.1.12,** à 0.3 ms près après une pause,
  et 35.5 ms contre 37.8 ms sans pause, ce qui reste dans la dispersion des deux : dans le premier
  passage, la même ligne donnait 37.4 ms contre 35.2 ms.

### Pages ordinaires dans la 0.1.13

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe, dans le deuxième passage. Les temps natifs sont en
microsecondes.

| Programme | Lignes | Pas par requête, 0.1.12 | Pas par requête, 0.1.13 | Médiane 0.1.12 | Médiane 0.1.13 | p95 0.1.13 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.152 à 0.168 | 0.143 à 0.173 | 0.161 à 0.241 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.235 à 0.266 | 0.218 à 0.257 | 0.248 à 0.326 | 0.34 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.337 à 0.367 | 0.325 à 0.330 | 0.384 à 0.532 | 0.50 à 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.408 à 0.442 | 0.381 à 0.417 | 0.430 à 0.659 | 1.29 à 1.39 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.384 à 0.411 | 0.377 à 0.416 | 0.628 à 0.658 | 1.69 à 1.71 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 à 0.513 | 0.460 à 0.510 | 0.499 à 0.709 | 1.86 à 1.97 |
| `system.rs` | 101 | 39,743 à 39,908 | 39,775 à 39,915 | 0.500 à 0.516 | 0.494 à 0.535 | 0.535 à 0.875 | 1.31 à 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 à 0.899 | 0.844 à 0.869 | 0.947 à 0.997 | 4.46 à 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.095 à 1.109 | 1.058 à 1.084 | 1.135 à 1.206 | 5.36 à 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.418 à 3.493 | 3.347 à 3.497 | 3.907 à 4.679 | 26.45 à 27.43 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.136 à 9.167 | 8.714 à 8.907 | 9.844 à 10.115 | 81.68 à 85.60 |

- **Huit des onze programmes répondent dans les plages de la 0.1.12 ou les chevauchent,** avec le
  même nombre de pas ; `system.rs` démarre sa `HashMap` à partir d'octets aléatoires dans les deux
  versions.
- **`examples/vorgaenge`, `collections.rs` et `integers.rs` étaient plus bas à chaque exécution,**
  0.325 à 0.330 ms contre 0.337 à 0.367 ms, 1.058 à 1.084 ms contre 1.095 à 1.109 ms et 8.71 à
  8.91 ms contre 9.14 à 9.17 ms, avec les mêmes pas. L'interpréteur n'a pas changé, et pourquoi ils
  étaient plus bas n'a pas été examiné. Dans le premier passage, `examples/vorgaenge` était plus bas
  aussi, 0.327 à 0.335 ms contre 0.341 à 0.361 ms, tandis que `collections.rs`, 1.054 à 1.082 ms
  contre 1.071 à 1.074 ms, et `integers.rs`, 8.87 à 9.32 ms contre 9.09 à 9.19 ms, se
  chevauchaient.

### Le même appel par quatre voies dans la 0.1.13

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogées par quatre voies par un client en Python, dans le
deuxième passage, avec 0.02 à 0.04 processeurs d'autres processus. La phase ne mesure que le
nouveau programme. Les chiffres de la 0.1.12 sont ceux de sa section, mesurée sur une machine
occupée.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.282 à 0.349 | 0.334 à 0.387 | 0.780 à 0.911 |
| API HTTP : run | `/small` | 8 | 2000 | 0.377 à 0.390 | 0.391 à 0.403 | 0.594 à 0.945 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.399 à 0.402 | 0.416 à 0.425 | 0.587 à 0.798 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.091 à 0.095 | 0.097 à 0.107 | 0.140 à 0.168 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.489 à 0.551 | 0.566 à 0.597 | 1.137 à 1.225 |
| API HTTP : run | `/large` | 196 | 2000 | 0.579 | 0.603 à 0.608 | 1.193 à 1.318 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.608 à 0.609 | 0.634 à 0.638 | 1.186 à 1.368 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.289 à 0.299 | 0.298 à 0.594 | 0.458 à 0.696 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 6.995 à 7.100 | 7.579 à 8.058 | 11.921 à 56.627 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.408 à 7.520 | 7.915 à 8.043 | 9.135 à 11.068 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.505 à 7.591 | 8.101 à 8.137 | 10.904 à 39.652 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.824 à 6.871 | 7.708 à 9.456 | 33.949 à 65.633 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 37.231 à 37.476 | 43.457 à 44.519 | 51.933 à 58.017 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.460 à 37.586 | 48.844 à 49.779 | 52.096 à 54.555 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.437 à 38.238 | 44.398 à 51.118 | 51.490 à 56.676 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.587 à 37.077 | 41.088 à 43.207 | 49.751 à 50.772 |

- **Chaque ligne était dans les plages de la section de la 0.1.12 ou en dessous,** pour une page
  inchangée et après une modification : 6.82 à 7.59 ms pour la petite page après une modification,
  contre 6.70 à 11.64 ms, et 36.59 à 38.24 ms pour la grande, contre 37.36 à 136.10 ms.

### Le playground dans la 0.1.13

La phase `playground`, nouvelle dans cette version, trois exécutions, chacune un playground pour
15 sessions sans frontière, avec ses aperçus sur un deuxième port et les dossiers de ses sessions
sur le disque dur. Chaque exécution démarre les 15 sessions l'une après l'autre et demande à
chacune son premier aperçu, lit la mémoire résidente des deux processus de chaque session et du
playground lui-même, interroge une session 2,000 fois et enregistre sa page 200 fois, chaque
enregistrement avec un nouveau libellé du bouton, et réinitialise chaque session. Ensuite elle sert
la même page avec `serve` et l'interroge et l'enregistre autant de fois, comme mesure de
comparaison du playground. Chaque réponse est vérifiée pour le libellé qu'elle doit montrer et pour
savoir si cette requête l'a préparée. La page est `examples/playground/index.rs`, 124 lignes. Les
exécutions ont rencontré 0.04, 0.89 et 1.05 processeurs d'autres processus, à une charge de 3.3 à
4.0 à leur fin. Un client en Python, une nouvelle connexion pour chaque requête.

| Mesure | Échantillons par exécution | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: |
| Le démarrage d'une session : `POST /.rusterpret/playground/session` jusqu'à sa réponse | 15 | 7.798 à 8.278 | 8.241 à 8.769 | 8.433 à 11.574 |
| Le premier aperçu d'une session, qui prépare sa page | 15 | 71.027 à 74.184 | 76.057 à 81.528 | 80.605 à 89.293 |
| Un aperçu inchangé | 2000 | 0.507 à 0.512 | 0.544 à 0.683 | 1.122 à 4.606 |
| Un enregistrement par l'interface jusqu'à ce que l'aperçu le montre | 200 | 24.211 à 29.481 | 33.028 à 49.072 | 65.665 à 224.742 |
| Une réinitialisation : la session se termine et une nouvelle démarre | 15 | 10.734 à 11.067 | 11.336 à 14.659 | 12.168 à 191.696 |
| Le premier aperçu après une réinitialisation | 15 | 71.786 à 74.789 | 78.588 à 86.766 | 84.756 à 86.893 |
| La même page depuis `serve` : un `GET` inchangé | 2000 | 0.379 à 0.393 | 0.449 à 0.502 | 0.859 à 4.205 |
| La même page depuis `serve` : un enregistrement sur le disque et le `GET` | 200 | 23.633 à 27.146 | 28.110 à 91.019 | 60.187 à 383.226 |

| Mémoire résidente | Échantillons par exécution | Médiane |
| --- | ---: | ---: |
| Le serveur d'une session après son premier aperçu | 15 | 31.7 MiB |
| Le processus d'analyse d'une session après son premier aperçu | 15 | 96.1 à 96.3 MiB |
| Les deux processus d'une session après son premier aperçu | 15 | 127.8 à 127.9 MiB |
| Les deux processus d'une session après 200 enregistrements | 1 | 142.4 à 142.5 MiB |
| Le playground lui-même avec 15 sessions | 1 | 28.8 MiB |

- **Une session démarre en 8 ms environ, et son premier aperçu prend 71 à 74 ms.** Une session est
  un processus à elle avec un processus d'analyse à elle, donc son premier aperçu prépare sa page
  dans un processus d'analyse neuf ; une réinitialisation est la même chose une nouvelle fois,
  11 ms et 72 à 75 ms.
- **Un aperçu inchangé prend 0.51 ms en médiane, 0.12 à 0.13 ms de plus que la même page depuis
  `serve` dans la même exécution.** La requête traverse le playground et la session, et la réponse
  revient par un tube sous forme de JSON.
- **Un enregistrement jusqu'à ce que l'aperçu le montre prend 24.2 à 29.5 ms en médiane, 0.6 à
  2.3 ms de plus qu'un enregistrement sur le disque et un `GET` depuis `serve` dans la même
  exécution.**
- **Une session occupe 128 MiB dans ses deux processus après son premier aperçu,** 31.7 MiB dans
  son serveur et 96 MiB dans son processus d'analyse, et 142 MiB après 200 enregistrements. Les 15
  sessions d'une exécution occupaient ensemble environ 1.9 GiB, et les 8 sessions qu'un playground
  tient par défaut occupent environ 1.0 GiB. Le playground lui-même occupe 28.8 MiB avec 15
  sessions.

### Une installation neuve sous Linux dans la 0.1.13

La phase `install`, trois exécutions, comme décrit sous 0.1.7, depuis le checkout à `aa1e014`,
dont le code est le code publié à part le numéro de version, que `Cargo.toml` donnait encore comme
0.1.12 ; c'est pourquoi le tableau nomme 0.1.12. Chaque réponse a été vérifiée pour son statut, sa
version, la façon dont elle a été préparée et son corps, et chaque réponse est une ligne d'un
fichier brut. Les exécutions ont commencé à une charge de 3.5, 5.8 et 11.5, la dernière pendant une
compilation d'un autre projet de la machine.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.8 s | 0.7 s | 3.7 s |
| La toolchain, téléchargée et installée | 28.1 s | 25.0 s | 30.1 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 11.4 s | 9.7 s | 11.5 s |
| Taille de la commande installée | 1,732,168 octets | 1,732,128 octets | 1,732,160 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 16.59 s | 16.78 s | 16.86 s |
| Dont la préparation de la bibliothèque standard | 16.58 s | 16.77 s | 16.86 s |
| Taille du dossier de cache ensuite | 105,767,704 octets | 105,768,205 octets | 105,768,126 octets |
| Première requête après le premier démarrage, `/calculator` | 117.89 ms | 115.38 ms | 114.97 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.08 à 30.37 | 31.98 à 34.36 | 49.45 à 50.59 | 55.86 à 73.20 |
| Requête inchangée de la page préparée | 2000 | 0.276 à 0.292 | 0.357 à 0.398 | 0.390 à 0.537 | 0.550 à 0.605 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.292 à 8.002 | 7.469 à 10.944 | 23.024 à 23.251 | 25.153 à 25.959 |
| L'enregistrement lui-même | 200 | 0.139 à 130.974 | 38.687 à 453.123 | 0.225 à 5.901 | 0.267 à 24.101 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.471 à 139.651 | 45.312 à 461.034 | 23.328 à 28.859 | 27.484 à 51.409 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.5 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 155.1 à 162.2 MiB |  |

Ce que disent les chiffres, par rapport à la section de la 0.1.12, mesurée elle aussi sur une
machine occupée :

- **La mise en place unique a pris 52.2 à 62.2 secondes,** contre 44.9 et 47.5 secondes dans deux
  exécutions de la 0.1.12 et 102.5 dans sa troisième. La toolchain a pris 25.0 à 30.1 s pour le
  téléchargement et l'installation, contre 20.5 à 23.1 s dans les deux exécutions plus calmes de la
  0.1.12, la compilation 9.7 à 11.5 s contre 8.5 à 9.2 s, et le premier démarrage 16.6 à 16.9 s
  contre 15.1 s. La part de la charge et celle du nouveau code n'ont pas été mesurées séparément ;
  les premiers démarrages du deuxième passage, en alternance avec la 0.1.12 à une charge plus
  basse, se chevauchent (plus bas). La commande installée a 1,732,128 à 1,732,168 octets, 207,568 à
  207,688 octets de plus que la 0.1.12 ; 58,721 octets de cela sont les fichiers de la page du
  playground et de son exemple, qui y sont compilés.
- **La première requête après un démarrage du serveur, une requête inchangée et la première requête
  après une modification prennent autant de temps que dans la 0.1.12, dans les plages des
  exécutions :** 30.1 à 30.4 ms contre 30.1 à 31.6 ms, 0.28 à 0.29 ms contre 0.28 à 0.30 ms, et 6.3
  à 8.0 ms contre 6.5 à 7.4 ms pour `examples/calculator.rs`, comptés depuis la fin de
  l'enregistrement.
- **L'enregistrement lui-même a pris 79 et 131 ms en médiane dans deux exécutions,** pour la petite
  page, et 0.14 ms dans la troisième ; le disque est un disque dur sur lequel d'autres projets de la
  machine écrivaient en même temps. Un enregistrement de la 0.1.12 avait pris 41 à 45 ms dans une de
  ses exécutions de la même façon.

### Le premier démarrage et la taille dans la 0.1.13

| Mesure | 0.1.12 | 0.1.13 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance, dans le deuxième passage | 14.41 à 14.77 s | 13.85 à 14.62 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,516,368 octets tel qu'installé | 1,727,504 octets |
| `cargo build --release` depuis un répertoire cible vide | 7.87 s dans la section de la 0.1.12 | 8.62 s, à une charge de 0.85 |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 792,072 octets | 792,072 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 33.8 à 35.7 MiB | 34.0 MiB |
| Mémoire résidente du serveur après celles-ci | 33.8 à 35.7 MiB | 34.0 MiB |

Les premiers démarrages des deux versions se chevauchent. La bibliothèque préparée est la même. Le
binaire est 13.9 pour cent plus grand, 211,136 octets de plus que la 0.1.12 telle qu'installée. Les
fichiers de la page du playground et de son exemple, 58,721 octets, y sont compilés ; la répartition
du reste n'a pas été mesurée. Sur les 2,000 préparations du benchmark, le serveur n'a grandi dans
aucune des deux versions.

### Mémoire avec 24 pages dans la 0.1.13

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 15:08, à une
charge de 4.3.

| Après | 0.1.12, serveur | 0.1.13, serveur | 0.1.12, processus d'analyse | 0.1.13, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.6 MiB | 27.1 MiB |
| 24 pages, première préparation de chacune | 75.9 MiB | 75.9 MiB | 112.2 MiB | 114.9 MiB |
| la première modification de chaque page | 82.0 MiB | 82.0 MiB | 130.5 MiB | 130.3 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 132.8 MiB | 130.5 MiB |

- **Le serveur occupe autant de mémoire que dans la 0.1.12,** et le processus d'analyse se situe
  entre 2.3 MiB en dessous et 2.7 MiB au-dessus, avec une exécution chacun, comme entre des versions
  antérieures.

### Le premier passage de la mesure de la 0.1.13

Le premier passage a exécuté les sept phases de 14:08 à 15:27, pendant qu'un autre projet de la
machine exécutait ses tests et ses compilations. Ses chiffres sont conservés avec le journal et les
attentes dans `research/2026-12-04-playground/measure/first-pass/`, le deuxième passage dans
`second-pass/`. Les phases `pages`, `playground` et `install` ci-dessus viennent du premier passage :
les exécutions du playground ont rencontré 0.04 à 1.05 processeurs d'autres processus et la
comparaison de `pages` porte sur la mémoire. Les autres ont été mesurées à nouveau, pour ces
raisons :

- **`benchmarks` :** la troisième exécution de la 0.1.13 a commencé à une charge de 3.3, est tombée
  sur une compilation de l'autre projet avec une charge allant jusqu'à 54 et a pris 9 minutes au
  lieu de 2. `measure.py` l'a refaite deux fois et a gardé l'exécution avec 1.55 processeurs
  d'autres processus, dans laquelle la première requête après une modification du programme de
  196 lignes a pris 121.8 ms en médiane et un dossier enregistré 1085 ms. Des exécutions de la
  0.1.12 ont rencontré 0.75 et 1.48 processeurs et étaient plus hautes sur certaines lignes de la
  même façon.
- **`starts` :** le premier démarrage de la 0.1.12 avec un dossier de cache vide a pris une fois
  150.34 s, à une charge de 7.4, contre 15.1 à 18.0 s pour ses deux autres démarrages et 14.9 à
  15.9 s pour la 0.1.13, et la compilation release depuis un répertoire cible vide a pris 46.26 s à
  une charge de 5.2. Ce sont des preuves de la charge, pas des résultats.
- **`interface` :** dans les trois exécutions et par les quatre voies, la première requête après
  une modification de la petite page a pris 22.73 à 33.17 ms en médiane, et une fois 97.14 ms par
  MCP en HTTP, avec 0.31 à 0.94 processeurs d'autres processus, là où la section de la 0.1.12 avait
  6.70 à 11.64 ms ; la grande page a pris 36.52 à 39.06 ms, comme avant. Côte à côte dans le même
  dossier, avec `serve --api`, un `rusterpret mcp` à côté et 2,000 requêtes avant les modifications,
  les deux programmes ont pris 7.0 à 7.6 ms à une charge de 5 à 7, et dans le deuxième passage la
  phase a donné 6.8 à 7.6 ms. Ce qui a ralenti le premier passage pour la petite page n'a pas été
  trouvé ; ce n'est pas une propriété de la version.
- **`pause`** a été refaite parce qu'elle prend une minute : sans pause, elle a donné 37.4 ms contre
  35.2 ms dans le premier passage et 35.5 ms contre 37.8 ms dans le deuxième.

## 0.1.12

Mesuré le 2026-12-04 entre 10:07 et 10:56 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.11, sur une
machine occupée (voir la charge plus bas). Ce qui a changé sur le chemin d'une requête : le serveur
lit la source d'une page à chaque requête, et chaque fichier qu'il livre, depuis un descripteur
ouvert du dossier servi avec `O_NOFOLLOW`, ce qui fait un `openat`, un `close` et un `lseek` de plus
à chaque requête d'une page préparée (voir « Un dossier ouvert de plus par requête dans la 0.1.12 »)
; les opérations de l'interface parcourent leurs chemins comme le font les appels d'une page ; et
tant que l'interface est activée, le compilateur lit les fichiers d'une page par le même parcours.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,520,104 octets |
| Comparé avec | `rusterpret` 0.1.11 tel qu'installé depuis crates.io, 1,487,272 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | occupée. Les tests, le fuzzing et Miri de deux autres projets de la machine ont tourné toute la matinée, sur le même disque, et une attente d'une machine au repos de 08:00 à 10:07 n'en a trouvé aucune. Avant chaque exécution, `measure.py` a attendu une charge moyenne de la dernière minute inférieure à 0.9 et a affiché l'attente : sur 19 attentes, 9 ont atteint le seuil et 10 non, huit après 60 s et deux après 300 s, avec une charge de 1.80 à 11.06 à leur fin, après quoi il a mesuré quand même. D'autres processus ont utilisé 0.34 à 1.33 processeur pendant les exécutions du benchmark avec la 0.1.11 et 0.05 à 0.61 pendant celles de la 0.1.12, et 0.12, 1.67 et 2.08 processeurs pendant les trois exécutions de la phase `interface`. La phase `install` ne les compte pas ; ses trois exécutions ont commencé sous une charge de 4.75, 4.03 et 2.86 |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec le `measure.py` du dépôt, avec les phases
`benchmarks`, `starts`, `pause`, `pages`, `interface` et `install`, sur le commit `3f7f65c`, dont le
code est le code publié. Les comparaisons côte à côte disent comment elles ont été mesurées. Chaque
tableau donne la valeur la plus basse et la plus haute de trois exécutions, en millisecondes sauf si
une colonne indique autre chose, à l'exception du tableau de la mise en place unique, avec une
valeur par exécution, du tableau de la phase `pause`, avec 15 démarrages par ligne, de celui avec 24
pages, avec une exécution par version, et des comparaisons côte à côte. Les bibliothèques préparées
ont été retirées du cache de pages avant chaque exécution du benchmark. Les phases `written`, `long`
et `endurance` n'ont pas été exécutées pour la 0.1.12 : les processus d'analyse ne lisent autrement
les fichiers d'une page que tant que l'interface est activée, ce que ces phases n'utilisent pas, et
les chiffres de `endurance` de la 0.1.8 valent pour eux. À cause de la charge, les chiffres de cette
section ne sont pas ceux d'une machine au repos. Là où les deux versions ont tourné en alternance
dans la même phase, elles ont rencontré le même genre de charge ; là où une ligne est comparée avec
la section de la 0.1.11, mesurée sur une machine au repos, le texte le dit.

### Une installation neuve sous Linux dans la 0.1.12

La phase `install`, trois exécutions, comme décrit sous 0.1.7, depuis la copie de travail à
`3f7f65c`. Chaque réponse a été vérifiée pour son statut, sa version, sa façon d'être préparée et
son corps, et chaque réponse est une ligne d'un fichier brut. Les trois exécutions ont rencontré la
charge décrite plus haut, la première le plus.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.9 s | 0.8 s | 0.8 s |
| La toolchain, téléchargée et installée | 50.8 s | 20.5 s | 23.1 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 9.2 s | 8.5 s | 8.5 s |
| Taille de la commande installée | 1,524,480 octets | 1,524,520 octets | 1,524,560 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 41.58 s | 15.12 s | 15.12 s |
| Dont la préparation de la bibliothèque standard | 41.57 s | 15.11 s | 15.11 s |
| Taille du dossier de cache ensuite | 105,752,850 octets | 105,752,128 octets | 105,752,064 octets |
| Première requête après le premier démarrage, `/calculator` | 113.48 ms | 114.08 ms | 117.44 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.10 à 31.56 | 34.06 à 42.06 | 49.49 à 50.74 | 57.56 à 64.69 |
| Requête inchangée de la page préparée | 2000 | 0.277 à 0.302 | 0.371 à 0.388 | 0.381 à 0.458 | 0.554 à 0.601 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.486 à 7.358 | 9.258 à 12.039 | 23.344 à 24.294 | 26.730 à 34.536 |
| L'enregistrement lui-même | 200 | 0.162 à 45.167 | 30.310 à 400.027 | 0.193 à 41.014 | 0.268 à 276.456 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.774 à 53.834 | 39.210 à 410.190 | 23.550 à 66.202 | 27.200 à 301.836 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 81.1 à 92.3 MiB |  |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 156.6 à 160.8 MiB |  |

Ce que disent les chiffres, par rapport à la section de la 0.1.11, mesurée sur une machine au repos
:

- **La mise en place unique a pris 44.9 et 47.5 secondes dans la deuxième et la troisième
  exécution,** contre 41.8 à 43.4 secondes pour la 0.1.11, et 102.5 secondes dans la première, dont
  la toolchain a mis 50.8 s à se télécharger et s'installer et dont le premier démarrage a pris 41.6
  s, sous une charge de 4.75 au départ. La bibliothèque standard a pris 15.1 s au premier démarrage
  dans les deux autres exécutions, contre 14.2 à 14.5 s, et la compilation 8.5 à 9.2 s, contre 7.6 à
  7.9 s. La commande installée fait 1,524,480 à 1,524,560 octets, contre 1,491,808 à 1,491,880, et
  le dossier de cache est plus petit de 11,246 à 12,392 octets, ce qui n'a pas été examiné.

- **La première requête après le premier démarrage prend 113 à 117 ms,** contre 111 à 116 ms.
  Après un démarrage ultérieur du serveur, elle prend 30.1 à 31.6 ms pour la petite page et 49.5 à
  50.7 ms pour la page avec un module, contre 29.5 à 30.1 ms et 47.9 à 49.6 ms.

- **Une requête inchangée prend 0.28 à 0.30 ms** pour la petite page, contre 0.28 à 0.29 ms, et 0.38
  à 0.46 ms pour la page avec un module, contre 0.39 à 0.51 ms, avec le client en Python.

- **La première requête après une modification prend 6.5 à 7.4 ms** pour la petite page et 23.3 à
  24.3 ms pour la page avec un module, comptée depuis la fin de l'enregistrement, contre 6.2 à 6.3
  ms et 22.4 à 22.7 ms. L'enregistrement lui-même a pris 0.16 à 0.21 ms de médiane dans les deux
  premières exécutions et 41 à 45 ms dans la troisième, dont la cause n'a pas été examinée.

### Requêtes dans la 0.1.12

Le benchmark de `tests/acceptance.rs`, trois exécutions avec la 0.1.11 et trois avec la 0.1.12, en
alternance.

| Mesure | Échantillons par exécution | Médiane 0.1.11 | p95 0.1.11 | Médiane 0.1.12 | p95 0.1.12 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.739 à 7.209 | 10.148 à 11.518 | 6.734 à 7.085 | 7.442 à 10.777 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.960 à 35.518 | 47.221 à 50.534 | 34.982 à 47.973 | 48.951 à 56.515 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.144 à 0.198 | 0.173 à 0.250 | 0.179 à 0.206 | 0.220 à 0.270 |
| Requête après une modification, programme de 7 lignes | 300 | 6.202 à 6.622 | 6.904 à 7.573 | 6.374 à 6.624 | 7.318 à 7.831 |
| Requête après une modification, programme de 59 lignes | 300 | 8.189 à 8.268 | 9.418 à 36.969 | 8.037 à 8.339 | 8.773 à 11.660 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.326 à 10.693 | 15.387 à 46.151 | 10.257 à 10.410 | 15.108 à 15.968 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 37.358 à 40.291 | 50.003 à 52.240 | 36.686 à 37.178 | 43.347 à 50.052 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.592 à 25.952 | 29.091 à 38.784 | 25.389 à 33.583 | 27.894 à 119.152 |
| Requête `fib(27)`, interprétée | 30 | 33.885 à 34.569 | 35.351 à 42.064 | 32.512 à 34.189 | 34.883 à 35.064 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.554 à 0.559 | 0.567 à 0.573 | 0.530 à 0.557 | 0.562 à 0.569 |
| Requête arrêtée par la limite de pas | 10 | 518.741 à 524.226 | 524.431 à 537.178 | 506.139 à 525.614 | 524.977 à 544.513 |

- **Une requête d'une page préparée de 7 lignes a pris 0.179 à 0.206 ms de médiane,** contre 0.144 à
  0.198 ms, et sa requête la plus rapide se situait 6 à 16 µs au-dessus de celle de la 0.1.11 dans
  chaque paire d'exécutions, 0.140 à 0.151 ms contre 0.134 à 0.135 ms. La raison est un dossier
  ouvert de plus par requête, plus bas.

- **Les autres lignes prennent autant de temps que dans la 0.1.11 ou moins, dans les plages des
  exécutions,** par exemple 6.37 à 6.62 ms contre 6.20 à 6.62 ms après une modification du programme
  de 7 lignes, 36.69 à 37.18 ms contre 37.36 à 40.29 ms après une modification du programme de 196
  lignes, et 32.51 à 34.19 ms contre 33.89 à 34.57 ms pour `fib(27)`. Deux lignes étaient plus
  hautes dans certaines exécutions : la première requête d'un processus neuf a pris 34.98 et 36.30
  ms de médiane dans deux exécutions et 47.97 ms dans la troisième, dont la requête la plus rapide a
  pris 34.20 ms, et la première requête après une modification d'un module a pris 25.39 ms dans une
  exécution et 30.23 et 33.58 ms dans les deux autres, qui ont rencontré 0.59 et 0.61 processeur
  d'autres processus et un p95 de 49.4 et 119.2 ms, contre 25.59 à 25.95 ms pour la 0.1.11.

| Mesure | Échantillons par exécution | Médiane 0.1.11 | p95 0.1.11 | Médiane 0.1.12 | p95 0.1.12 | Plus haute 0.1.12 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 78.128 à 78.525 | 134.608 à 301.749 | 67.220 à 137.792 | 78.817 à 226.415 | 100.593 à 1443.084 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.392 à 0.426 | 0.539 à 0.739 | 0.423 à 0.429 | 0.504 à 0.732 | 1.022 à 1.216 |
| Liste lue depuis le stockage | 300 | 0.369 à 0.396 | 0.397 à 0.419 | 0.376 à 0.398 | 0.397 à 0.660 | 0.709 à 0.718 |

- **Enregistrer un dossier de suivi, ce qui attend deux fois le disque dur, a pris 67.22 à 137.79 ms
  de médiane** contre 78.13 à 78.53 ms, alors que la 0.1.11 avait pris 67.00 à 67.02 ms dans sa
  propre section, sur une machine au repos. Un dossier de suivi déjà enregistré a pris 0.423 à 0.429
  ms contre 0.392 à 0.426 ms, et la liste 0.376 à 0.398 ms contre 0.369 à 0.396 ms.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.11 | Plus basse et plus haute 0.1.11 | Médiane 0.1.12 | Plus basse et plus haute 0.1.12 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 35.1 | 34.1 à 1254.5 | 35.9 | 34.5 à 49.5 |
| 0.2 seconde | 27.3 | 25.7 à 35.0 | 27.2 | 25.9 à 30.2 |
| 0.5 seconde | 26.6 | 25.8 à 29.2 | 27.5 | 26.4 à 44.0 |
| 1.0 seconde | 27.3 | 25.8 à 40.8 | 27.6 | 26.6 à 28.3 |

- **La première requête prend autant de temps que dans la 0.1.11 ou jusqu'à 0.9 ms de plus** en
  médiane : 35.9 ms contre 35.1 ms sans pause, et 27.2 à 27.6 ms contre 26.6 à 27.3 ms après une
  pause.

### Un dossier ouvert de plus par requête dans la 0.1.12

La 0.1.11 lisait la source d'une page à chaque requête par son chemin. La 0.1.12 ouvre le dossier
servi par son chemin canonique avec `O_PATH` et `O_NOFOLLOW`, puis la source relativement à lui,
afin qu'un dossier remplacé entre-temps par un lien ne mène nulle part ailleurs. Compté avec
`strace` sur 100 requêtes inchangées de `tests/programs/doubled.rs`, après 3 requêtes de mise en
route, avec les deux versions compilées avec `cargo install --path` depuis leur étiquette et leur
commit, une requête de la 0.1.12 fait un `openat`, un `close` et un `lseek` de plus qu'une requête
de la 0.1.11, et chaque autre appel système aussi souvent : 2 `openat` contre 1, 3 `close` contre 2,
et le `lseek` que fait `read_to_string` sur un fichier ouvert. Interrogés à tour de rôle par HTTP
avec un client en Python, en neuf tours de 300 requêtes sous une charge de 5.5 à 9.1, la 0.1.11
installée a pris 0.269 à 0.295 ms dans les médianes des tours, le code de la 0.1.11 0.273 à 0.312 ms
et le code de la 0.1.12 0.273 à 0.306 ms, tous deux compilés de la même façon : une différence de
quelques microsecondes est plus petite que la dispersion de ce client. Le benchmark, avec son client
en Rust, montre une différence de 6 à 16 µs pour les requêtes les plus rapides ; la part qu'y
prennent les trois appels n'a pas été mesurée à part. Garder le dossier ouvert entre les requêtes
les économiserait, et c'est un travail ouvert (`research/2026-12-04-request-reads`).

### Pages ordinaires dans la 0.1.12

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.11 | Pas par requête, 0.1.12 | Médiane 0.1.11 | Médiane 0.1.12 | p95 0.1.12 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.143 à 0.192 | 0.177 à 0.193 | 0.220 à 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.204 à 0.247 | 0.229 à 0.271 | 0.329 à 0.372 | 0.34 à 0.36 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.323 à 0.357 | 0.335 à 0.349 | 0.399 à 0.545 | 0.54 à 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 à 0.395 | 0.390 à 0.427 | 0.450 à 0.692 | 1.26 à 1.35 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.379 à 0.389 | 0.372 à 0.388 | 0.430 à 0.652 | 1.67 à 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.461 à 0.483 | 0.469 à 0.478 | 0.507 à 0.740 | 1.87 à 1.90 |
| `system.rs` | 101 | 39,745 à 39,852 | 39,775 à 39,912 | 0.507 à 0.523 | 0.502 à 0.529 | 0.536 à 0.877 | 1.25 à 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.833 à 0.851 | 0.842 à 0.849 | 0.941 à 0.965 | 4.23 à 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.052 à 1.088 | 1.061 à 1.106 | 1.154 à 1.793 | 5.22 à 5.40 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.329 à 3.381 | 3.428 à 3.470 | 3.678 à 4.606 | 24.87 à 25.96 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.983 à 9.145 | 9.131 à 9.168 | 10.470 à 16.016 | 82.02 à 85.43 |

- **Dix des onze programmes répondent aussi vite que dans la 0.1.11.** Leurs plages se recouvrent,
  et chacun d'eux exécute le même nombre de pas qu'avant ; `system.rs` démarre son `HashMap` à
  partir d'octets aléatoires dans les deux versions.

- **`math.rs` était plus haut dans chaque exécution,** avec les mêmes pas : 3.43 à 3.47 ms contre
  3.33 à 3.38 ms. Côte à côte, en sept tours de 200 requêtes avec un client en Python sous une
  charge de 10.7 à 11.0, la 0.1.11 installée, le code de la 0.1.11 et le code de la 0.1.12, tous
  deux compilés avec `cargo install --path`, ont pris 3.618 à 3.760, 3.579 à 3.760 et 3.568 à 3.723
  ms dans les médianes des tours, sans ordre qui suive le code, comme pour la 0.1.11
  (`research/2026-12-04-request-reads`).

### Le même appel par quatre voies dans la 0.1.12

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.11 sont ceux de sa section, mesurés sur une
machine au repos.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.298 à 0.353 | 0.377 à 0.411 | 0.757 à 0.898 |
| API HTTP : run | `/small` | 8 | 2000 | 0.385 à 0.402 | 0.400 à 0.462 | 0.654 à 0.831 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.408 à 0.428 | 0.426 à 0.491 | 0.552 à 0.932 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.091 à 0.097 | 0.097 à 0.103 | 0.167 à 0.200 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.561 à 0.589 | 0.626 à 0.916 | 1.240 à 2.524 |
| API HTTP : run | `/large` | 196 | 2000 | 0.591 à 0.638 | 0.623 à 1.072 | 1.204 à 4.480 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.622 à 0.676 | 0.659 à 1.329 | 1.188 à 3.763 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.293 à 0.315 | 0.560 à 0.564 | 0.692 à 0.717 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 7.111 à 7.904 | 7.808 à 9.005 | 9.055 à 50.419 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.408 à 8.554 | 8.164 à 154.014 | 59.912 à 521.879 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.268 à 11.637 | 8.138 à 230.837 | 11.242 à 1014.234 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.698 à 7.639 | 8.309 à 9.933 | 33.637 à 63.889 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 37.356 à 42.906 | 44.248 à 90.308 | 54.003 à 358.259 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.709 à 51.374 | 50.273 à 232.571 | 54.640 à 527.526 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 38.018 à 62.001 | 49.198 à 250.643 | 52.443 à 657.871 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 37.391 à 136.103 | 50.424 à 240.904 | 113.487 à 827.357 |

- **Dans la première exécution, avec 0.12 processeur d'autres processus, chaque ligne restait dans
  la plage de la 0.1.11 ou au plus 0.006 ms au-dessus pour une page inchangée :** 0.353, 0.385 et
  0.408 ms pour la petite page par le navigateur, l'API HTTP et MCP sur HTTP, contre au plus 0.349,
  0.380 et 0.404 ms, et 0.622 ms contre 0.616 ms pour la grande page par MCP sur HTTP, quelques
  microsecondes comme dans le benchmark. **Après une modification, elle était au plus 0.38 ms
  au-dessus,** 37.391 ms contre au plus 37.010 ms pour la grande page par MCP sur l'entrée standard.

- **Les deux autres exécutions ont rencontré 1.67 et 2.08 processeurs d'autres processus** et
  étaient plus hautes, jusqu'à 0.676 ms pour une page inchangée et jusqu'à 136.1 ms de médiane après
  une modification de la grande page.

### Le premier démarrage et la taille dans la 0.1.12

| Mesure | 0.1.11 | 0.1.12 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.07 à 14.80 s | 14.64 à 14.78 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,487,272 octets tel qu'installé | 1,520,104 octets |
| `cargo build --release` depuis un répertoire cible vide | 7.75 s dans la section de la 0.1.11 | 7.87 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 792,072 octets | 792,072 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 33.7 à 35.6 MiB | 33.8 à 35.7 MiB |
| Mémoire résidente du serveur après celles-ci | 33.7 à 35.6 MiB | 33.8 à 35.7 MiB |

Les premiers démarrages des deux versions se recouvrent ; chacun a attendu une charge inférieure à
0.9 et l'a atteinte. La bibliothèque préparée est la même. Le binaire est plus gros de 2.2 pour
cent, 32,832 octets de plus que la 0.1.11 telle qu'installée. La 0.1.12 ajoute le parcours pour les
opérations de l'interface et pour le compilateur, les lectures liées du serveur et la règle pour un
fichier sans extension. Au fil des 2,000 préparations du benchmark, le serveur n'a grossi dans
aucune des deux versions.

### Mémoire avec 24 pages dans la 0.1.12

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 10:47, sous une
charge de 8.

| Après | 0.1.11, serveur | 0.1.12, serveur | 0.1.11, processus d'analyse | 0.1.12, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.5 MiB |
| 24 pages, première préparation de chacune | 75.9 MiB | 75.9 MiB | 124.2 MiB | 124.0 MiB |
| la première modification de chaque page | 82.0 MiB | 82.0 MiB | 130.5 MiB | 129.2 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 130.6 MiB | 135.4 MiB |

- **Le serveur occupe autant de mémoire que dans la 0.1.11,** et le processus d'analyse se situe
  entre 1.3 MiB en dessous et 4.8 MiB au-dessus, avec une exécution chacun ; dans la 0.1.11, il se
  situait de la même manière 0.5 à 3.9 MiB au-dessus de la 0.1.10.

## 0.1.11

Mesuré le 2026-12-03 entre 23:34 et 00:02 du jour suivant sur la machine Linux décrite sous 0.0.3,
avec la même toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la
0.1.10. Ce qui a changé sur le chemin d'une requête : chaque appel d'une page qui prend un chemin le
parcourt depuis un descripteur ouvert du dossier servi, une requête ouvre ce descripteur à son
premier appel de ce genre, et l'interpréteur répond à `chdir`, `futimens` et `fsetattrlist`. Une
page qui n'appelle aucune fonction de fichier exécute le même code que dans la 0.1.10. Un premier
lancement de la mesure à 23:26 a été arrêté, parce que la version candidate portait encore le numéro
0.1.10 et partageait donc sa bibliothèque préparée avec l'ancien programme ; un arrêt qui n'a pas
atteint le processus de mesure l'a laissé tourner à côté du second lancement pendant six minutes.
Les deux ont été arrêtés, le dossier des résultats a été vidé, et tout ce que contient cette section
vient du lancement de 23:34.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,487,232 octets |
| Comparé avec | `rusterpret` 0.1.10 tel qu'installé depuis crates.io, 1,442,272 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. Avant chaque exécution, `measure.py` a attendu une charge moyenne de la dernière minute inférieure à 0.9, et a affiché l'attente : 19 attentes, qui ont toutes atteint le seuil, la plus longue après 60 s. Les autres processus ont utilisé 0.04 à 0.09 processeur pendant chaque exécution du benchmark. La phase `install` ne les compte pas. Un autre projet de la machine a suspendu son travail lourd pendant ce créneau |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `starts`, `pause`, `pages`, `interface` et `install`, sur le commit `e5d4f0e`, dont le
code est le code publié ; la copie de travail ne contenait que des modifications des documents. Les
comparaisons côte à côte disent comment elles ont été mesurées. Chaque tableau donne la valeur la
plus basse et la plus haute de trois exécutions, en millisecondes sauf si une colonne indique autre
chose, à l'exception du tableau de la mise en place unique, avec une valeur par exécution, du tableau
de la phase `pause`, avec 15 démarrages par ligne, de celui avec 24 pages, avec une exécution par
version, et des comparaisons côte à côte. Les bibliothèques préparées ont été retirées du cache de
pages avant chaque exécution du benchmark. Les phases `written`, `long` et `endurance` n'ont pas été
exécutées pour la 0.1.11 : les processus d'analyse n'ont pas changé, et les chiffres de `endurance`
de la 0.1.8 valent pour elles.

### Une installation neuve sous Linux dans la 0.1.11

La phase `install`, trois exécutions, comme décrit sous 0.1.7, depuis la copie de travail à
`e5d4f0e`. Chaque réponse a été vérifiée pour son statut, sa version, la façon dont elle a été
préparée et son corps, et chaque réponse est une ligne d'un fichier brut.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.6 s | 0.7 s | 0.7 s |
| La toolchain, téléchargée et installée | 20.6 s | 19.0 s | 20.5 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 7.6 s | 7.7 s | 7.9 s |
| Taille de la commande installée | 1,491,808 octets | 1,491,880 octets | 1,491,808 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.50 s | 14.42 s | 14.25 s |
| Dont la préparation de la bibliothèque standard | 14.50 s | 14.42 s | 14.24 s |
| Taille du dossier de cache ensuite | 105,764,168 octets | 105,764,096 octets | 105,764,456 octets |
| Première requête après le premier démarrage, `/calculator` | 111.41 ms | 115.40 ms | 116.21 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 29.54 à 30.13 | 31.76 à 33.06 | 47.93 à 49.58 | 50.16 à 67.46 |
| Requête inchangée de la page préparée | 2000 | 0.280 à 0.292 | 0.349 à 0.354 | 0.388 à 0.506 | 0.483 à 0.534 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.246 à 6.345 | 8.579 à 9.392 | 22.438 à 22.691 | 23.395 à 31.691 |
| L'enregistrement lui-même | 200 | 0.152 à 0.185 | 459.439 à 506.471 | 0.081 à 0.148 | 0.179 à 0.249 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.403 à 6.538 | 468.155 à 517.465 | 22.565 à 22.858 | 23.580 à 32.001 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 ms | 7 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.2 MiB | |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 156.5 à 159.4 MiB | |

Ce que disent les chiffres, face à la section de la 0.1.10 :

- **La mise en place unique prend 41.8 à 43.4 secondes sur cette machine,** contre 42.2 à
  42.6 secondes pour la 0.1.10 : 0.6 à 0.7 s pour rustup, 19.0 à 20.6 s pour la toolchain de 1.5 GB,
  ce qui dépend du réseau, 7.6 à 7.9 s pour la compilation, contre 7.3 à 7.5 s, et 14.2 à 14.5 s pour
  la bibliothèque standard au premier démarrage. La commande installée fait 1,491,808 à
  1,491,880 octets, contre 1,446,672 à 1,446,824, et le dossier de cache est plus gros de 11,097 à
  12,231 octets, ce qui n'a pas été examiné.
- **La première requête après le premier démarrage prend 111 à 116 ms,** contre 112 à 118 ms.
  Après un démarrage ultérieur du serveur, elle prend 29.5 à 30.1 ms pour la petite page et 47.9 à
  49.6 ms pour la page avec un module, contre 29.6 à 30.3 ms et 47.8 à 49.1 ms.
- **Une requête inchangée prend 0.28 à 0.29 ms** pour la petite page, contre 0.28 ms, et 0.39 à
  0.51 ms pour la page avec un module, contre 0.38 à 0.50 ms, avec le client en Python.
- **La première requête après une modification prend 6.2 à 6.3 ms** pour la petite page et 22.4 à
  22.7 ms pour la page avec un module, comptés depuis la fin de l'enregistrement, contre 6.4 à
  6.5 ms et 22.4 à 22.9 ms. L'enregistrement lui-même a pris 0.08 à 0.19 ms de médiane, et son p95
  pour la petite page se situait à 459 à 506 ms, sur le disque dur de cette machine, comme pour la
  0.1.10.

### Requêtes dans la 0.1.11

Le benchmark de `tests/acceptance.rs`, trois exécutions avec la 0.1.10 et trois avec la 0.1.11, en
alternance.

| Mesure | Échantillons par exécution | Médiane 0.1.10 | p95 0.1.10 | Médiane 0.1.11 | p95 0.1.11 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.813 à 7.016 | 7.727 à 10.241 | 6.955 à 7.148 | 8.153 à 10.149 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 35.422 à 35.751 | 51.149 à 53.446 | 35.092 à 35.971 | 50.187 à 52.572 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.174 à 0.194 | 0.233 à 0.257 | 0.144 à 0.165 | 0.181 à 0.223 |
| Requête après une modification, programme de 7 lignes | 300 | 6.441 à 6.659 | 7.567 à 9.787 | 6.388 à 6.506 | 7.433 à 8.066 |
| Requête après une modification, programme de 59 lignes | 300 | 8.260 à 8.370 | 10.478 à 12.398 | 8.091 à 8.170 | 10.952 à 11.779 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.149 à 10.582 | 15.641 à 16.663 | 10.275 à 10.316 | 14.278 à 16.299 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.412 à 37.202 | 42.812 à 47.380 | 36.304 à 36.663 | 43.179 à 43.964 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.303 à 25.844 | 26.812 à 33.023 | 25.265 à 25.507 | 27.747 à 28.831 |
| Requête `fib(27)`, interprétée | 30 | 32.361 à 33.369 | 34.425 à 45.572 | 33.471 à 33.782 | 34.959 à 36.104 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.602 à 0.624 | 0.610 à 0.631 | 0.608 à 0.650 | 0.617 à 0.661 |
| Requête arrêtée par la limite de pas | 10 | 497.417 à 514.858 | 520.192 à 544.723 | 499.488 à 517.631 | 530.534 à 546.586 |

- **Les requêtes de ce tableau prennent autant de temps que dans la 0.1.10 ou moins, sauf
  `fib(27)`.** Une requête d'une page préparée de 7 lignes a pris 0.144 à 0.165 ms de médiane contre
  0.174 à 0.194 ms, et la première requête après une modification du programme de 59 lignes 8.09 à
  8.17 ms contre 8.26 à 8.37 ms. Les plages des médianes se recouvrent pour chaque autre ligne, par
  exemple 6.39 à 6.51 ms contre 6.44 à 6.66 ms après une modification du programme de 7 lignes,
  36.30 à 36.66 ms contre 36.41 à 37.20 ms après une modification du programme de 196 lignes, et
  499.5 à 517.6 ms contre 497.4 à 514.9 ms à la limite de pas.
- **`fib(27)` se situait plus haut dans chaque exécution,** 33.47 à 33.78 ms contre 32.36 à
  33.37 ms, 1.2 à 3.4 pour cent, la plus basse contre la plus basse et la plus haute contre la plus
  haute. Côte à côte, en deux séries de sept tours, chaque programme a servi la même page sur un
  port qui lui est propre, à tour de rôle : la 0.1.10 telle qu'installée depuis crates.io, ainsi que
  le code de la 0.1.10 et le code de la 0.1.11, compilés chacun avec `cargo install --path` depuis
  une copie de travail, dans les deux séries ; dans la seconde série s'y ajoutaient le code de la
  0.1.10 et le code de la 0.1.11, compilés chacun depuis un crate empaqueté de la façon dont
  crates.io le compile, et dans la première la compilation release de la copie de travail mesurée,
  avec 32.35 ms. Les médianes des tours étaient de 31.55 et
  31.38 ms pour la 0.1.10 installée, dans la première et la seconde série, si bien qu'elle était plus
  rapide que chaque compilation de son propre code faite ici : 32.26 et 33.34 ms depuis la copie de
  travail et 32.69 ms depuis le crate empaqueté. Le code de la 0.1.11 a pris 32.43 et 32.34 ms depuis
  la copie de travail et 32.58 ms depuis le crate empaqueté. Compilée de la même façon, la 0.1.11 est
  aussi rapide que la 0.1.10 ; la différence suit la compilation, comme les travaux ouverts le
  décrivent pour deux compilations d'un même interpréteur (`research/2026-12-04-side-by-side`).

| Mesure | Échantillons par exécution | Médiane 0.1.10 | p95 0.1.10 | Médiane 0.1.11 | p95 0.1.11 | Plus haute 0.1.11 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 67.016 à 67.326 | 100.594 à 129.209 | 66.996 à 67.020 | 68.313 à 100.326 | 111.753 à 156.160 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.477 à 0.507 | 0.841 à 0.910 | 0.415 à 0.420 | 0.553 à 0.768 | 1.151 à 1.274 |
| Liste lue depuis le stockage | 300 | 0.385 à 0.413 | 0.436 à 0.469 | 0.388 à 0.390 | 0.458 à 0.666 | 0.716 à 0.728 |

- **Stocker prend autant de temps que dans la 0.1.10, et une affaire déjà stockée moins :** 67.00 à
  67.02 ms contre 67.02 à 67.33 ms pour une nouvelle affaire, 0.415 à 0.420 ms contre 0.477 à
  0.507 ms pour une affaire déjà stockée, et 0.388 à 0.390 ms contre 0.385 à 0.413 ms pour la liste.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.10 | Plus basse et plus haute 0.1.10 | Médiane 0.1.11 | Plus basse et plus haute 0.1.11 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 35.7 | 33.6 à 1229.5 | 35.3 | 33.8 à 49.2 |
| 0.2 seconde | 27.3 | 25.0 à 40.1 | 27.1 | 25.4 à 41.8 |
| 0.5 seconde | 26.8 | 26.3 à 41.4 | 26.9 | 26.1 à 42.4 |
| 1.0 seconde | 27.2 | 26.4 à 40.0 | 27.2 | 26.4 à 29.2 |

- **La première requête prend autant de temps que dans la 0.1.10** après chaque pause : 35.3 ms
  contre 35.7 ms en médiane sans pause, et 26.9 à 27.2 ms contre 26.8 à 27.3 ms après une pause.

### Pages ordinaires dans la 0.1.11

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.10 | Pas par requête, 0.1.11 | Médiane 0.1.10 | Médiane 0.1.11 | p95 0.1.11 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.167 à 0.210 | 0.144 à 0.192 | 0.164 à 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.215 à 0.254 | 0.225 à 0.265 | 0.329 à 0.368 | 0.33 à 0.34 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.332 à 0.337 | 0.334 à 0.372 | 0.385 à 0.536 | 0.49 à 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.382 à 0.428 | 0.392 à 0.395 | 0.467 à 0.651 | 1.30 à 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.375 à 0.413 | 0.386 à 0.420 | 0.571 à 0.640 | 1.66 à 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 à 0.461 | 0.465 à 0.531 | 0.506 à 0.745 | 1.88 à 1.89 |
| `system.rs` | 101 | 39,745 à 39,863 | 39,745 à 39,940 | 0.509 à 0.539 | 0.503 à 0.540 | 0.573 à 0.604 | 1.24 à 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 à 0.874 | 0.842 à 0.885 | 0.942 à 1.026 | 4.30 à 4.60 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.051 à 1.095 | 1.073 à 1.161 | 1.241 à 1.302 | 5.39 à 5.54 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.326 à 3.349 | 3.406 à 3.463 | 4.076 à 4.617 | 24.56 à 26.42 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.798 à 9.088 | 9.004 à 9.131 | 10.201 à 10.552 | 76.63 à 84.95 |

- **Neuf des onze programmes répondent aussi vite que dans la 0.1.10.** Leurs plages se recouvrent,
  et chacun d'eux exécute le même nombre de pas qu'avant ; la `HashMap` de `system.rs` part d'octets
  aléatoires dans les deux versions.
- **`numbers.rs` et `math.rs` se situaient plus haut dans chaque exécution,** avec les mêmes pas :
  0.465 à 0.531 ms contre 0.454 à 0.461 ms, et 3.41 à 3.46 ms contre 3.33 à 3.35 ms. Côte à côte,
  comme pour `fib(27)`, `math.rs` a pris 3.32 à 3.50 ms avec la 0.1.10 installée, 3.585 à 3.635 ms
  avec le code de la 0.1.10 depuis un crate empaqueté et 3.578 à 3.619 ms avec le code de la 0.1.11
  compilé de la même façon. Compilée depuis la copie de travail, la 0.1.11 se situait 2.2 pour cent
  au-dessus de la 0.1.10 dans la médiane des tours, 3.600 contre 3.522 ms. `integers.rs` a pris 9.05
  à 9.96 ms avec les cinq programmes, et `numbers.rs` 0.570 à 0.761 ms, sans ordre qui suive le
  code.

### Le même appel par quatre voies dans la 0.1.11

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.10 sont ceux de sa section.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.289 à 0.349 | 0.357 à 0.373 | 0.695 à 0.884 |
| API HTTP : run | `/small` | 8 | 2000 | 0.319 à 0.380 | 0.347 à 0.398 | 0.561 à 0.626 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.343 à 0.404 | 0.420 à 0.446 | 0.581 à 0.640 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.088 à 0.110 | 0.102 à 0.180 | 0.142 à 0.251 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.555 à 0.628 | 0.589 à 0.722 | 1.083 à 1.226 |
| API HTTP : run | `/large` | 196 | 2000 | 0.587 à 0.699 | 0.612 à 0.731 | 1.164 à 1.209 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.615 à 0.616 | 0.642 à 0.647 | 1.217 à 1.283 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.274 à 0.299 | 0.552 à 0.590 | 0.649 à 0.685 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 7.041 à 7.089 | 7.558 à 7.928 | 10.224 à 13.347 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.235 à 7.515 | 7.908 à 8.445 | 10.995 à 30.355 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.414 à 7.491 | 7.867 à 8.527 | 11.268 à 26.066 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.770 à 6.845 | 7.733 à 10.141 | 14.822 à 71.092 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 36.902 à 37.650 | 47.308 à 47.772 | 55.716 à 62.164 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.378 à 37.854 | 45.135 à 50.819 | 51.743 à 59.869 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.665 à 37.893 | 48.092 à 50.864 | 53.788 à 151.778 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.501 à 37.010 | 42.773 à 44.259 | 48.228 à 63.559 |

- **Chaque voie prend autant de temps que dans la section de la 0.1.10 :** sur les seize lignes,
  les plages des médianes se recouvrent. La première des trois exécutions se situait plus haut pour
  la grande page par le navigateur et par l'API HTTP, 0.628 et 0.699 ms contre 0.552 à 0.555 et
  0.584 à 0.588 ms ; les deux autres exécutions ont pris 0.555 à 0.556 et 0.587 à 0.588 ms.

### Le premier démarrage et la taille dans la 0.1.11

| Mesure | 0.1.10 | 0.1.11 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.40 à 14.56 s | 14.34 à 14.70 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,442,272 octets tel qu'installé | 1,487,232 octets |
| `cargo build --release` depuis un répertoire cible vide | 7.21 s dans la section de la 0.1.10 | 7.75 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 792,072 octets | 792,072 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 33.8 à 35.7 MiB | 33.8 à 35.8 MiB |
| Mémoire résidente du serveur après celles-ci | 33.8 à 35.7 MiB | 33.8 à 35.8 MiB |

Les premiers démarrages des deux versions se recouvrent. La bibliothèque préparée est la même. Le
binaire est 3.1 pour cent plus gros, 44,960 octets de plus que la 0.1.10 telle qu'installée. La
0.1.11 ajoute le parcours, les règles de chaque système pour une barre oblique finale et trois
appels. Au fil des 2,000 préparations du benchmark, le serveur n'a grossi dans aucune des deux
versions.

### Mémoire avec 24 pages dans la 0.1.11

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 23:54.

| Après | 0.1.10, serveur | 0.1.11, serveur | 0.1.10, processus d'analyse | 0.1.11, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| 24 pages, première préparation de chacune | 75.9 MiB | 75.9 MiB | 123.1 MiB | 124.8 MiB |
| la première modification de chaque page | 82.0 MiB | 82.0 MiB | 129.2 MiB | 131.2 MiB |
| la seconde modification de chaque page | 82.3 MiB | 82.3 MiB | 130.7 MiB | 134.6 MiB |

- **Le serveur occupe autant de mémoire que dans la 0.1.10,** et le processus d'analyse se situe
  0.5 à 3.9 MiB plus haut, avec une exécution chacun ; son code n'a pas changé, et dans la 0.1.10, il
  se situait de la même façon 0.2 à 4.3 MiB sous la 0.1.9.

## 0.1.10

Mesuré le 2026-12-03 entre 20:33 et 21:05 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.9. Ce qui a
changé sur le chemin d'une requête : une fonction de la bibliothèque dont le `#[track_caller]`
n'existe que pour Miri ne reçoit plus l'endroit de son appelant, l'analyse lit la ligne d'un tel
attribut dans la source de la toolchain, une écriture sur la sortie d'erreur standard est comparée
aux deux notes du hook de panique, et un dossier est listé par `/.vol` là où `/proc` manque. Une
première mesure de la version candidate `38ea394` à 15:47 a montré chaque requête d'une page préparée
plus lente que dans la 0.1.9 ; sa cause a été trouvée et corrigée, et aucun chiffre de cette mesure
n'est cité comme un chiffre de la 0.1.10 (voir « Une page préparée qui lisait la bibliothèque à
chaque requête » dans le [journal des modifications](CHANGELOG.md)). Une seconde mesure, de
`664db9f` à 19:44, a tourné en partie sur une machine occupée et n'est pas citée non plus.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,442,416 octets |
| Comparé avec | `rusterpret` 0.1.9 tel qu'installé depuis crates.io, 1,422,912 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. Avant chaque exécution, `measure.py` a attendu une charge moyenne de la dernière minute inférieure à 0.9, et a affiché l'attente : 19 attentes, qui ont toutes atteint le seuil, la plus longue après 175 s. Les autres processus ont utilisé 0.04 à 0.08 processeur pendant chaque exécution du benchmark. La phase `install` ne les compte pas. Un autre projet de la machine a suspendu son travail lourd pendant ce créneau |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface`, `pages` et `install`, sur le commit `58ec278`, dont le
code est le code publié, sauf les comparaisons côte à côte, qui disent comment elles ont été
mesurées. Chaque tableau donne la valeur la plus basse et la plus haute de trois exécutions, en
millisecondes sauf si une colonne indique autre chose, à l'exception du tableau de la mise en place
unique, avec une valeur par exécution, du tableau de la phase `pause`, avec 15 démarrages par ligne,
de celui avec 24 pages, avec une exécution par version, et des comparaisons côte à côte. Les
bibliothèques préparées ont été retirées du cache de pages avant chaque exécution du benchmark. Les
phases `written`, `long` et `endurance` n'ont pas été exécutées pour la 0.1.10 : les processus
d'analyse n'ont pas changé d'une manière qui garde de la mémoire, et les chiffres de `endurance` de
la 0.1.8 valent pour elles.

### Une installation neuve sous Linux dans la 0.1.10

La phase `install`, trois exécutions, comme décrit sous 0.1.7, depuis la copie de travail à
`58ec278`. Chaque réponse a été vérifiée pour son statut, sa version, la façon dont elle a été
préparée et son corps, et chaque réponse est une ligne d'un fichier brut.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.7 s | 0.7 s | 0.9 s |
| La toolchain, téléchargée et installée | 19.8 s | 20.1 s | 19.3 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 7.3 s | 7.3 s | 7.5 s |
| Taille de la commande installée | 1,446,824 octets | 1,446,752 octets | 1,446,672 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.41 s | 14.52 s | 14.48 s |
| Dont la préparation de la bibliothèque standard | 14.41 s | 14.51 s | 14.47 s |
| Taille du dossier de cache ensuite | 105,752,416 octets | 105,752,225 octets | 105,752,999 octets |
| Première requête après le premier démarrage, `/calculator` | 112.12 ms | 117.88 ms | 113.58 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 29.63 à 30.33 | 31.03 à 35.49 | 47.82 à 49.06 | 50.38 à 50.73 |
| Requête inchangée de la page préparée | 2000 | 0.277 à 0.281 | 0.355 à 0.372 | 0.382 à 0.504 | 0.485 à 0.543 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.381 à 6.510 | 9.541 à 9.943 | 22.358 à 22.874 | 23.610 à 26.861 |
| L'enregistrement lui-même | 200 | 0.168 à 0.184 | 518.539 à 580.035 | 0.080 à 0.103 | 0.199 à 0.249 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.596 à 6.778 | 526.273 à 591.186 | 22.476 à 23.005 | 23.762 à 30.038 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 à 6 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 91.2 à 92.2 MiB | |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 151.8 à 159.9 MiB | |

Ce que disent les chiffres, face à la section de la 0.1.9, mesurée plus tôt le même jour :

- **La mise en place unique prend 42 à 43 secondes sur cette machine,** contre 42 à 45 secondes
  pour la 0.1.9 : 0.7 à 0.9 s pour rustup, 19.3 à 20.1 s pour la toolchain de 1.5 GB, ce qui dépend
  du réseau, 7.3 à 7.5 s pour la compilation, et 14.4 à 14.5 s pour la bibliothèque standard au
  premier démarrage.
- **La première requête après le premier démarrage prend 112 à 118 ms,** contre 106 à 114 ms.
  Après un démarrage ultérieur du serveur, elle prend 29.6 à 30.3 ms pour la petite page et 47.8 à
  49.1 ms pour la page avec un module, contre 30.0 à 30.4 ms et 47.3 à 48.4 ms.
- **Une requête inchangée prend 0.28 ms** pour la petite page, comme dans la 0.1.9, et 0.38 à
  0.50 ms pour la page avec un module, contre 0.50 à 0.51 ms, avec le client en Python.
- **La première requête après une modification prend 6.4 à 6.5 ms** pour la petite page et 22.4 à
  22.9 ms pour la page avec un module, comptés depuis la fin de l'enregistrement, contre 6.2 à
  6.4 ms et 22.2 à 22.4 ms. L'enregistrement lui-même a pris 0.08 à 0.18 ms de médiane, et son p95
  pour la petite page se situait à 519 à 580 ms, sur le disque dur de cette machine.

### Requêtes dans la 0.1.10

| Mesure | Échantillons par exécution | Médiane 0.1.9 | p95 0.1.9 | Médiane 0.1.10 | p95 0.1.10 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.960 à 7.213 | 7.852 à 10.219 | 6.800 à 7.063 | 9.275 à 11.147 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 35.529 à 37.348 | 52.228 à 53.038 | 35.333 à 36.837 | 49.262 à 52.554 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.142 à 0.209 | 0.172 à 0.259 | 0.162 à 0.193 | 0.217 à 0.233 |
| Requête après une modification, programme de 7 lignes | 300 | 6.437 à 6.446 | 7.921 à 9.300 | 6.357 à 6.569 | 7.310 à 9.037 |
| Requête après une modification, programme de 59 lignes | 300 | 8.065 à 8.241 | 9.232 à 11.698 | 8.035 à 8.326 | 9.562 à 10.991 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.257 à 10.353 | 13.813 à 15.121 | 10.293 à 10.367 | 11.446 à 13.330 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.374 à 36.770 | 43.304 à 45.542 | 36.543 à 37.051 | 44.031 à 44.913 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.252 à 25.509 | 27.313 à 33.047 | 25.327 à 25.588 | 26.751 à 31.748 |
| Requête `fib(27)`, interprétée | 30 | 33.312 à 33.483 | 34.510 à 35.196 | 33.777 à 34.277 | 35.416 à 35.482 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.579 à 0.606 | 0.589 à 0.611 | 0.570 à 0.609 | 0.578 à 0.615 |
| Requête arrêtée par la limite de pas | 10 | 509.183 à 532.577 | 539.932 à 562.619 | 521.000 à 523.128 | 527.237 à 555.438 |

- **Chaque requête de ce tableau prend autant de temps que dans la 0.1.9, sauf `fib(27)`.** Les
  plages des médianes se recouvrent pour chaque autre ligne, par exemple 6.36 à 6.57 ms contre 6.44
  à 6.45 ms après une modification du programme de 7 lignes, 36.54 à 37.05 ms contre 36.37 à
  36.77 ms après une modification du programme de 196 lignes, et 521.0 à 523.1 ms contre 509.2 à
  532.6 ms à la limite de pas.
- **`fib(27)` se situait plus haut dans chaque exécution,** 33.78 à 34.28 ms contre 33.31 à
  33.48 ms, 1.4 à 2.4 pour cent, la plus basse contre la plus basse et la plus haute contre la plus
  haute. Côte à côte, avec le code de la 0.1.9 compilé comme la 0.1.10 et trois commits de la 0.1.10
  compilés de la même façon, `fib(27)` a pris 31.7 à 32.9 ms avec le code de la 0.1.9, 31.8 à
  32.6 ms avec `eebaa8f`, qui contient chaque modification de la 0.1.10 à la boucle de
  l'interpréteur, 32.4 à 33.4 ms avec le commit qui le précède, et 32.2 à 32.9 ms avec le code de la
  publication, qui ne diffère de `eebaa8f` que par la traduction (`fib-side-by-side.txt` dans
  `research/2026-12-03-library-sources`). La différence varie d'une compilation à l'autre et non
  avec le code, comme les travaux ouverts le décrivent pour deux compilations d'un même
  interpréteur.

| Mesure | Échantillons par exécution | Médiane 0.1.9 | p95 0.1.9 | Médiane 0.1.10 | p95 0.1.10 | Plus haute 0.1.10 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 66.938 à 67.314 | 78.388 à 112.121 | 66.851 à 67.054 | 68.163 à 78.895 | 90.052 à 145.831 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.486 à 0.515 | 0.593 à 0.851 | 0.478 à 0.515 | 0.628 à 0.944 | 1.341 à 1.457 |
| Liste lue depuis le stockage | 300 | 0.391 à 0.430 | 0.440 à 0.469 | 0.387 à 0.396 | 0.404 à 0.680 | 0.707 à 0.742 |

- **Stocker prend autant de temps que dans la 0.1.9,** dans le même créneau : 66.9 à 67.1 ms contre
  66.9 à 67.3 ms pour une nouvelle affaire, 0.48 à 0.52 ms contre 0.49 à 0.52 ms pour une affaire
  déjà stockée, et 0.39 à 0.40 ms contre 0.39 à 0.43 ms pour la liste.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.9 | Plus basse et plus haute 0.1.9 | Médiane 0.1.10 | Plus basse et plus haute 0.1.10 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 37.2 | 33.4 à 1133.8 | 35.5 | 34.0 à 50.7 |
| 0.2 seconde | 26.8 | 26.0 à 41.9 | 26.7 | 26.3 à 36.6 |
| 0.5 seconde | 27.0 | 26.0 à 28.2 | 26.9 | 25.8 à 42.6 |
| 1.0 seconde | 27.1 | 26.2 à 43.6 | 26.9 | 25.5 à 39.1 |

- **La première requête prend autant de temps que dans la 0.1.9 ou moins** après chaque pause :
  35.5 ms contre 37.2 ms en médiane sans pause, et 26.7 à 26.9 ms contre 26.8 à 27.1 ms après une
  pause.

### Pages ordinaires dans la 0.1.10

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.9 | Pas par requête, 0.1.10 | Médiane 0.1.9 | Médiane 0.1.10 | p95 0.1.10 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.162 à 0.195 | 0.144 à 0.187 | 0.164 à 0.242 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.224 à 0.264 | 0.222 à 0.254 | 0.273 à 0.333 | 0.34 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.333 à 0.353 | 0.331 à 0.346 | 0.546 à 0.556 | 0.50 à 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.384 à 0.427 | 0.391 à 0.434 | 0.472 à 0.489 | 1.30 à 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 à 0.376 | 0.378 à 0.428 | 0.613 à 0.645 | 1.62 à 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 à 0.487 | 0.474 à 0.513 | 0.544 à 0.566 | 1.79 à 1.94 |
| `system.rs` | 101 | 39,664 à 39,775 | 39,862 à 39,925 | 0.486 à 0.497 | 0.503 à 0.553 | 0.571 à 0.580 | 1.24 à 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 à 0.870 | 0.867 à 0.870 | 1.002 à 1.049 | 4.30 à 4.65 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.054 à 1.104 | 1.066 à 1.098 | 1.217 à 1.255 | 5.19 à 5.59 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.357 à 3.376 | 3.390 à 3.441 | 4.384 à 4.641 | 24.92 à 27.13 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.926 à 8.957 | 8.992 à 9.092 | 10.290 à 10.469 | 82.66 à 87.55 |

- **Sept des onze programmes répondent aussi vite que dans la 0.1.9.** Leurs plages se recouvrent,
  et chacun d'eux exécute le même nombre de pas qu'avant.
- **`shapes.rs`, `math.rs` et `integers.rs` se situaient plus haut dans chaque exécution,** avec
  les mêmes pas : 0.378 à 0.428 ms contre 0.370 à 0.376 ms, 3.39 à 3.44 ms contre 3.36 à 3.38 ms, et
  8.99 à 9.09 ms contre 8.93 à 8.96 ms. Pour `math.rs` et `integers.rs`, cela fait 0.7 à 1.9 pour
  cent, calculés comme pour `fib(27)`, dans le même sens que `fib(27)` et dans la limite de l'écart
  entre deux compilations qui y est décrit ; `shapes.rs` se situait 0.002 à 0.008 ms plus haut dans deux exécutions et 0.058 ms
  dans une.
- **`system.rs` se situait plus haut dans chaque exécution,** 0.503 à 0.553 ms contre 0.486 à
  0.497 ms. Sa `HashMap` part d'octets aléatoires dans les deux versions, et dans chaque exécution
  de la 0.1.10, le programme a exécuté 87 à 261 pas de plus que dans les exécutions de la 0.1.9.
- **La version candidate `38ea394` a pris 0.18 à 0.69 ms de plus** pour neuf de ces programmes, et
  la cause est corrigée. Côte à côte, la page `numbers.rs` de 35,693 pas :

| Programme | Médiane d'un tour, la plus basse | Médiane d'un tour, la plus haute |
| --- | ---: | ---: |
| `99000d0`, le code de la 0.1.9 | 0.568 | 0.718 |
| `6ee3bd3`, la correction de l'endroit d'une panique | 1.019 | 1.087 |
| `662a14a`, une version candidate ultérieure | 0.958 | 1.150 |
| `fa1d51d`, la première correction, par l'emplacement d'un fichier | 0.555 | 0.736 |
| `9a3a1d5`, la correction par l'origine | 0.573 | 0.791 |

Chaque programme a servi la page sur un port qui lui est propre et a été interrogé 300 fois par
tour, à tour de rôle, cinq à sept tours, après 20 requêtes de chauffe, sur une machine sur laquelle
d'autres projets maintenaient une charge moyenne de 11 à 17. `strace` a montré la raison : chaque
requête de `6ee3bd3` ouvrait 13 sources de la bibliothèque avec 1,057,755 octets, et chaque requête
des corrections n'en ouvrait aucune (`research/2026-12-03-library-sources`).

### Le même appel par quatre voies dans la 0.1.10

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.9 sont ceux de sa section, mesurés plus tôt
le même jour.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.296 à 0.350 | 0.375 à 0.388 | 0.864 à 1.029 |
| API HTTP : run | `/small` | 8 | 2000 | 0.379 à 0.381 | 0.395 à 0.398 | 0.570 à 0.620 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.402 à 0.404 | 0.417 à 0.421 | 0.551 à 0.569 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.088 à 0.104 | 0.111 à 0.181 | 0.170 à 0.252 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.552 à 0.555 | 0.578 à 0.603 | 1.139 à 1.211 |
| API HTTP : run | `/large` | 196 | 2000 | 0.584 à 0.588 | 0.613 à 0.614 | 1.264 à 1.326 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.613 à 0.616 | 0.635 à 0.644 | 1.164 à 1.383 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.291 à 0.300 | 0.305 à 0.658 | 0.651 à 0.749 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 7.050 à 7.103 | 8.122 à 8.545 | 10.003 à 37.061 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.474 à 7.529 | 8.094 à 8.615 | 11.118 à 42.154 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.472 à 7.555 | 8.032 à 8.728 | 10.941 à 32.499 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.761 à 6.789 | 7.785 à 8.512 | 10.451 à 60.013 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 37.182 à 37.552 | 43.677 à 45.712 | 50.127 à 57.470 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.424 à 37.761 | 43.896 à 50.685 | 53.050 à 298.873 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.461 à 37.904 | 45.366 à 48.624 | 52.483 à 97.615 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.989 à 37.061 | 42.944 à 44.471 | 51.136 à 149.608 |

- **Une page inchangée prend autant de temps que dans la section de la 0.1.9 par chaque voie sauf
  une.** Les médianes se recouvrent sur sept des huit lignes, par exemple 0.552 à 0.555 ms contre
  0.555 à 0.626 ms quand un navigateur demande la grande page. L'API HTTP a pris 0.379 à 0.381 ms
  pour la petite page contre 0.307 à 0.325 ms, de nouveau la valeur de la section de la 0.1.8.
- **Après une modification, quatre des huit lignes se situent plus haut,** de 0.2 à 0.6 ms entre
  les milieux de leurs plages : la petite page par le navigateur, 7.05 à 7.10 ms contre 6.78 à
  6.90 ms, et par l'API HTTP, et la grande page par l'API HTTP, 37.42 à 37.76 ms contre 36.67 à
  37.32 ms, et par MCP sur l'entrée standard. La section de la 0.1.9 a été mesurée huit heures plus
  tôt. Le benchmark, qui exécute les deux versions en alternance, trouve la première
  requête après une modification du programme de 7 lignes et du programme de 196 lignes aussi
  rapide que dans la 0.1.9.

### Le premier démarrage et la taille dans la 0.1.10

| Mesure | 0.1.9 | 0.1.10 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.13 à 14.83 s | 14.51 à 14.76 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,422,912 octets tel qu'installé | 1,442,416 octets |
| `cargo build --release` depuis un répertoire cible vide | 7.34 s dans la section de la 0.1.9 | 7.21 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 787,551 octets | 792,072 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 33.9 à 34.0 MiB | 33.8 à 35.7 MiB |
| Mémoire résidente du serveur après celles-ci | 33.9 à 34.0 MiB | 33.8 à 35.7 MiB |

Les premiers démarrages des deux versions se recouvrent. La bibliothèque préparée est la même. Le
binaire est 1.4 pour cent plus gros, 19,504 octets de plus que la 0.1.9 telle qu'installée. Le
fichier des fonctions de bibliothèque traduites est plus gros de 4,521 octets : il garde la réponse
de la vérification de `track_caller` pour chaque fonction de la bibliothèque qu'il contient. Au fil
des 2,000 préparations du benchmark, le serveur n'a grossi dans aucune des deux versions.

### Mémoire avec 24 pages dans la 0.1.10

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 21:00.

| Après | 0.1.9, serveur | 0.1.10, serveur | 0.1.9, processus d'analyse | 0.1.10, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.7 MiB | 26.5 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 75.9 MiB | 124.9 MiB | 120.6 MiB |
| la première modification de chaque page | 82.4 MiB | 82.0 MiB | 132.9 MiB | 130.3 MiB |
| la seconde modification de chaque page | 82.7 MiB | 82.3 MiB | 135.0 MiB | 134.1 MiB |

- **Le serveur occupe autant de mémoire que dans la 0.1.9, au plus 0.4 MiB de moins,** et le
  processus d'analyse se situe 0.2 à 4.3 MiB plus bas, avec une exécution chacun.

## 0.1.9

Mesuré le 2026-12-03 entre 12:32 et 13:01 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.8. Ce qui a
changé sur le chemin d'une requête : l'interpréteur répond à davantage d'appels de la bibliothèque C
pour les fichiers, les fichiers d'une requête savent quels descripteurs partagent un verrou et quels
listages sont ouverts, et l'attente d'un verrou réessaie avec des pauses. La préparation et les
processus d'analyse n'ont pas changé. Une première mesure de la version candidate `703bb68` à midi a
montré l'interpréteur plus lent que la 0.1.8 ; sa cause a été trouvée et corrigée, et aucun chiffre
de cette mesure n'est cité comme un chiffre de la 0.1.9 (voir « Une instruction ralentie par la
disposition d'une erreur »).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,424,224 octets |
| Comparé avec | `rusterpret` 0.1.8 tel qu'installé depuis crates.io, 1,366,816 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. Avant chaque exécution, `measure.py` a attendu une charge moyenne de la dernière minute inférieure à 0.9, et a affiché l'attente : 19 attentes, qui ont toutes atteint le seuil, la plus longue après 55 s. Les autres processus ont utilisé 0.03 à 0.17 processeur pendant chaque exécution qui les compte, 0.17 dans une exécution de la 0.1.8 et au plus 0.05 dans chacune des autres, aucune exécution n'a donc été répétée. La phase `install` ne les compte pas. Un autre projet de la machine avait accepté de suspendre son travail lourd pendant ce créneau |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface`, `pages` et `install`, sur le commit `1e71aea`, dont le
code est le code publié à une vérification près, qui ne tourne que quand le programme est compilé,
sauf les comparaisons côte à côte, qui disent comment elles ont été mesurées. Chaque tableau donne
la valeur la plus basse et la plus haute de trois exécutions, en millisecondes sauf si une colonne
indique autre chose, à l'exception du tableau de la mise en place unique, avec une valeur par
exécution, du tableau de la phase `pause`, avec 15 démarrages par ligne, de celui avec 24 pages,
avec une exécution par version, et des comparaisons côte à côte. Les bibliothèques préparées ont été
retirées du cache de pages avant chaque exécution du benchmark. Les phases `written`, `long` et
`endurance` n'ont pas été exécutées pour la 0.1.9 : la préparation et les processus d'analyse n'ont
pas changé, et les chiffres de `endurance` de la 0.1.8 valent pour elles. `written` et `long` n'ont
pas non plus été exécutées pour la 0.1.8.

### Une installation neuve sous Linux dans la 0.1.9

La phase `install`, trois exécutions, comme décrit sous 0.1.7, depuis la copie de travail à
`1e71aea`. Chaque réponse a été vérifiée pour son statut, sa version, la façon dont elle a été
préparée et son corps, et chaque réponse est une ligne d'un fichier brut.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.7 s | 0.7 s | 0.6 s |
| La toolchain, téléchargée et installée | 22.3 s | 20.8 s | 19.7 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 7.2 s | 7.3 s | 7.4 s |
| Taille de la commande installée | 1,428,488 octets | 1,428,448 octets | 1,428,496 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.42 s | 14.54 s | 14.47 s |
| Dont la préparation de la bibliothèque standard | 14.41 s | 14.54 s | 14.46 s |
| Taille du dossier de cache ensuite | 105,752,958 octets | 105,752,708 octets | 105,752,446 octets |
| Première requête après le premier démarrage, `/calculator` | 105.98 ms | 114.45 ms | 112.17 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 30.04 à 30.37 | 31.90 à 36.16 | 47.31 à 48.42 | 48.94 à 51.93 |
| Requête inchangée de la page préparée | 2000 | 0.280 à 0.292 | 0.350 à 0.371 | 0.496 à 0.506 | 0.527 à 0.537 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.217 à 6.377 | 9.406 à 10.720 | 22.180 à 22.419 | 23.364 à 23.857 |
| L'enregistrement lui-même | 200 | 0.156 à 0.165 | 433.291 à 570.521 | 0.079 à 0.145 | 0.172 à 0.193 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.414 à 6.566 | 441.128 à 579.393 | 22.297 à 22.570 | 23.587 à 24.018 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.2 à 92.3 MiB | |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 158.2 à 162.5 MiB | |

Ce que disent les chiffres, face à la section de la 0.1.8, mesurée deux jours plus tôt :

- **La mise en place unique prend 42 à 45 secondes sur cette machine,** contre 39 à 43 secondes
  pour la 0.1.8 : 0.6 à 0.7 s pour rustup, 19.7 à 22.3 s pour la toolchain de 1.5 GB, ce qui dépend
  du réseau, 7.2 à 7.4 s pour la compilation, et 14.4 à 14.5 s pour la bibliothèque standard au
  premier démarrage.
- **La première requête après le premier démarrage prend 106 à 114 ms,** contre 109 à 123 ms.
  Après un démarrage ultérieur du serveur, elle prend 30.0 à 30.4 ms pour la petite page et 47.3 à
  48.4 ms pour la page avec un module, contre 29.3 à 30.1 ms et 47.1 à 47.5 ms.
- **Une requête inchangée prend 0.28 à 0.29 ms** pour la petite page, comme dans la 0.1.8, et 0.50
  à 0.51 ms pour la page avec un module, contre 0.39 à 0.51 ms, avec le client en Python.
- **La première requête après une modification prend 6.2 à 6.4 ms** pour la petite page et 22.2 à
  22.4 ms pour la page avec un module, comptés depuis la fin de l'enregistrement, contre 5.9 à
  6.3 ms et 22.2 à 22.6 ms. L'enregistrement lui-même a pris 0.08 à 0.17 ms de médiane, et son p95
  pour la petite page se situait à 433 à 571 ms, sur le disque dur de cette machine.

### Requêtes dans la 0.1.9

| Mesure | Échantillons par exécution | Médiane 0.1.8 | p95 0.1.8 | Médiane 0.1.9 | p95 0.1.9 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.733 à 6.820 | 7.171 à 9.823 | 6.720 à 7.008 | 7.478 à 10.813 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.731 à 35.226 | 45.202 à 51.365 | 34.977 à 35.375 | 37.480 à 52.312 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.144 à 0.199 | 0.177 à 0.224 | 0.168 à 0.193 | 0.217 à 0.232 |
| Requête après une modification, programme de 7 lignes | 300 | 6.492 à 6.614 | 7.810 à 14.587 | 6.403 à 6.520 | 7.413 à 8.813 |
| Requête après une modification, programme de 59 lignes | 300 | 8.126 à 8.218 | 9.123 à 10.585 | 8.110 à 8.163 | 10.133 à 11.314 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.288 à 10.417 | 11.717 à 25.147 | 10.116 à 10.334 | 15.307 à 15.434 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.450 à 36.778 | 43.663 à 46.761 | 36.222 à 36.738 | 42.871 à 43.634 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.140 à 25.334 | 27.044 à 28.458 | 25.154 à 25.351 | 26.744 à 27.524 |
| Requête `fib(27)`, interprétée | 30 | 33.276 à 33.848 | 34.539 à 36.025 | 33.329 à 33.600 | 34.284 à 35.168 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.605 à 0.661 | 0.608 à 0.668 | 0.563 à 0.625 | 0.577 à 0.634 |
| Requête arrêtée par la limite de pas | 10 | 517.379 à 520.444 | 527.925 à 548.396 | 513.697 à 521.112 | 523.942 à 537.269 |

- **Chaque requête de ce tableau prend autant de temps que dans la 0.1.8.** Les plages des
  médianes se recouvrent pour chaque ligne, par exemple 6.40 à 6.52 ms contre 6.49 à 6.61 ms après
  une modification du programme de 7 lignes, 33.33 à 33.60 ms contre 33.28 à 33.85 ms pour
  `fib(27)`, et 513.7 à 521.1 ms contre 517.4 à 520.4 ms à la limite de pas. Le benchmark a indiqué
  190.1 à 191.8 millions de pas par seconde pour la 0.1.9 et 188.6 à 192.0 millions pour la 0.1.8.

| Mesure | Échantillons par exécution | Médiane 0.1.8 | p95 0.1.8 | Médiane 0.1.9 | p95 0.1.9 | Plus haute 0.1.9 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 78.003 à 78.123 | 78.977 à 88.991 | 77.318 à 78.038 | 78.912 à 79.062 | 100.631 à 133.786 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.472 à 0.509 | 0.667 à 0.907 | 0.476 à 0.501 | 0.863 à 0.902 | 1.122 à 1.317 |
| Liste lue depuis le stockage | 300 | 0.388 à 0.408 | 0.406 à 0.450 | 0.391 à 0.408 | 0.417 à 0.482 | 0.720 à 0.767 |

- **Stocker prend autant de temps que dans la 0.1.8,** dans le même créneau. Stocker une affaire a
  pris 77 à 78 ms dans les deux versions le 2026-12-03, là où la section de la 0.1.8 avait 56 à 67 ms
  deux jours plus tôt : ce temps est celui de `sync_all` sur le disque dur de cette machine.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.8 | Plus basse et plus haute 0.1.8 | Médiane 0.1.9 | Plus basse et plus haute 0.1.9 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 40.9 | 33.9 à 1109.5 | 35.9 | 33.8 à 52.1 |
| 0.2 seconde | 26.6 | 25.3 à 38.1 | 26.6 | 24.9 à 42.3 |
| 0.5 seconde | 27.4 | 26.0 à 42.8 | 27.2 | 25.8 à 41.3 |
| 1.0 seconde | 27.0 | 26.4 à 36.6 | 27.2 | 26.2 à 27.8 |

### Pages ordinaires dans la 0.1.9

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.8 | Pas par requête, 0.1.9 | Médiane 0.1.8 | Médiane 0.1.9 | p95 0.1.9 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.164 à 0.198 | 0.161 à 0.166 | 0.189 à 0.227 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.217 à 0.231 | 0.222 à 0.228 | 0.330 à 0.336 | 0.31 à 0.36 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.312 à 0.343 | 0.317 à 0.358 | 0.365 à 0.539 | 0.49 à 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.376 à 0.384 | 0.380 à 0.386 | 0.460 à 0.624 | 1.27 à 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 à 0.377 | 0.375 à 0.421 | 0.455 à 0.631 | 1.58 à 1.68 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 à 0.462 | 0.462 à 0.472 | 0.511 à 0.663 | 1.78 à 1.90 |
| `system.rs` | 101 | 39,664 à 39,925 | 39,755 à 39,937 | 0.484 à 0.525 | 0.485 à 0.531 | 0.553 à 0.575 | 1.23 à 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.817 à 0.840 | 0.824 à 0.864 | 0.966 à 1.012 | 4.41 à 4.59 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.036 à 1.051 | 1.062 à 1.105 | 1.178 à 1.234 | 5.37 à 5.66 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.235 à 3.362 | 3.316 à 3.433 | 3.992 à 4.609 | 25.63 à 26.47 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.719 à 9.211 | 8.723 à 9.092 | 10.052 à 10.360 | 74.86 à 86.94 |

- **Dix des onze programmes répondent aussi vite que dans la 0.1.8.** Leurs plages se recouvrent,
  et chacun d'eux exécute le même nombre de pas qu'avant, sauf `system.rs`, dont la `HashMap` part
  d'octets aléatoires dans les deux versions.
- **`collections.rs` se situait plus haut dans chaque exécution,** 1.062 à 1.105 ms contre 1.036 à
  1.051 ms, avec les mêmes pas. Côte à côte, les deux versions ont pris le même temps :
  `research/2026-12-03-fault/page.py` a servi la page avec la 0.1.8 et la 0.1.9 sur trois ports, la
  0.1.8 deux fois, et a interrogé chacun 300 fois par tour, à tour de rôle, sept tours, à une charge
  moyenne d'environ 1. Les médianes des tours se situaient à 1.17 à 1.35 ms et 1.25 à 1.32 ms pour
  les deux serveurs de la 0.1.8 et à 1.16 à 1.32 ms pour la 0.1.9 (`collections-1.txt` dans ce
  dossier).

### Une instruction ralentie par la disposition d'une erreur

La première mesure, de la version candidate `703bb68` à midi, a trouvé `fib(27)` à 35.0 à 35.5 ms
contre 33.3 à 34.3 ms pour la 0.1.8, et la limite de pas à 539 à 545 ms contre 508 à 525 ms, dans
chaque exécution. `research/2026-12-03-fault/fib.py` a ensuite servi `fib(27)` avec six programmes
côte à côte sur six ports et a interrogé chacun 40 fois par tour, à tour de rôle, sept tours, après
20 requêtes de chauffe, à une charge moyenne de 0.4 à 1.1 (`fib-1.txt` dans ce dossier). Les
médianes des tours, en ms :

| Programme | Plus basse | Plus haute |
| --- | ---: | ---: |
| 0.1.8 tel qu'installé depuis crates.io | 31.476 | 32.044 |
| 0.1.8 compilé avec `cargo install --path` depuis sa source | 31.435 | 32.303 |
| `703bb68`, compilé de la même façon | 35.179 | 35.410 |
| `703bb68` avec `#[inline(never)]` sur la fonction qui répond aux appels au système | 35.102 | 35.485 |
| `703bb68` avec `Fault::Waited(String)` au lieu de `Fault::Waited(String, u64)` | 31.438 | 31.840 |
| `1e71aea`, la compilation release de la copie de travail | 31.528 | 32.172 |

`Fault` est l'erreur que peut renvoyer chaque instruction de l'interpréteur, et chaque instruction
vérifie si elle en a reçu une. Avec la variante `Waited(String, u64)`, le type a gardé sa taille de
32 octets, mais le compilateur gardait la sorte de l'erreur dans une niche d'un champ de 8 octets au
lieu d'une étiquette de 4 octets qui lui est propre : `research/2026-12-03-fault/layout.rs` montre
l'`i32` de la variante `Exit` à l'octet 8 avec deux champs et à l'octet 4 avec un seul
(`layout.txt` dans ce dossier). Avec un seul champ, l'instruction est aussi rapide que dans la
0.1.8. `Fault::LAID_OUT` maintient désormais cette disposition quand le programme est compilé.

### Le même appel par quatre voies dans la 0.1.9

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.8 sont ceux de sa section, mesurés deux
jours plus tôt.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.281 à 0.389 | 0.387 à 0.418 | 0.856 à 0.896 |
| API HTTP : run | `/small` | 8 | 2000 | 0.307 à 0.325 | 0.334 à 0.438 | 0.514 à 0.539 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.339 à 0.405 | 0.376 à 0.454 | 0.550 à 0.602 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.087 à 0.110 | 0.095 à 0.187 | 0.146 à 0.274 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.555 à 0.626 | 0.584 à 0.656 | 0.992 à 1.707 |
| API HTTP : run | `/large` | 196 | 2000 | 0.586 à 0.670 | 0.613 à 0.718 | 1.107 à 1.391 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.611 à 0.645 | 0.643 à 0.731 | 1.111 à 2.648 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.285 à 0.296 | 0.296 à 0.485 | 0.383 à 0.571 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 6.779 à 6.904 | 7.240 à 8.821 | 14.269 à 73.160 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.242 à 7.386 | 7.830 à 8.030 | 10.976 à 56.541 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.187 à 7.499 | 7.582 à 8.356 | 9.359 à 28.877 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.725 à 6.761 | 7.705 à 9.628 | 13.150 à 38.608 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 36.832 à 37.496 | 43.643 à 45.363 | 51.184 à 54.019 |
| API HTTP : write et run | `/large` | 196 | 200 | 36.674 à 37.315 | 44.156 à 44.984 | 51.456 à 56.933 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.289 à 37.640 | 45.228 à 49.579 | 51.434 à 52.103 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.668 à 36.741 | 42.043 à 43.184 | 45.564 à 55.410 |

- **Chaque voie prend autant de temps que dans la section de la 0.1.8, ou moins.** Les médianes se
  recouvrent sur 14 des 16 lignes, par exemple 0.087 à 0.110 ms contre 0.102 à 0.107 ms par MCP sur
  l'entrée standard pour la petite page, et 36.83 à 37.50 ms contre 36.90 à 37.36 ms quand un
  navigateur demande la grande page après une modification. Deux lignes se situent plus bas : l'API
  HTTP pour la petite page inchangée, 0.307 à 0.325 ms contre 0.379 à 0.380 ms, et le navigateur
  pour la petite page après une modification, 6.78 à 6.90 ms contre 6.98 à 7.02 ms.

### Le premier démarrage et la taille dans la 0.1.9

| Mesure | 0.1.8 | 0.1.9 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.10 à 14.60 s | 13.98 à 14.73 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,366,728 octets dans la copie de travail, 1,366,816 octets tel qu'installé | 1,424,224 octets |
| `cargo build --release` depuis un répertoire cible vide | 6.62 à 13.08 s dans la section de la 0.1.8 | 7.34 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 787,551 octets | 787,551 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 33.8 à 33.9 MiB | 33.9 à 35.7 MiB |
| Mémoire résidente du serveur après celles-ci | 33.8 à 33.9 MiB | 33.9 à 35.7 MiB |

Les premiers démarrages des deux versions se recouvrent : par paire, 0.06 s de plus, 0.30 s de
moins et 0.13 s de plus. La bibliothèque préparée est la même. Le binaire est 4.2 pour cent plus
gros, 57,496 octets de plus que la compilation de la 0.1.8 dans sa copie de travail. Le code final
ajoute `Fault::LAID_OUT`, une vérification qui tourne quand le programme est compilé, et sa
compilation fait 1,424,248 octets, 24 de plus. Au fil des 2,000 préparations du benchmark, le
serveur n'a grossi dans aucune des deux versions.

### Mémoire avec 24 pages dans la 0.1.9

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 12:55.

| Après | 0.1.8, serveur | 0.1.9, serveur | 0.1.8, processus d'analyse | 0.1.9, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.9 MiB | 26.1 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 112.8 MiB | 123.9 MiB |
| la première modification de chaque page | 82.4 MiB | 82.4 MiB | 127.5 MiB | 132.6 MiB |
| la seconde modification de chaque page | 82.7 MiB | 82.7 MiB | 128.9 MiB | 133.2 MiB |

- **Le serveur occupe exactement autant de mémoire que dans la 0.1.8.** Le processus d'analyse, qui
  n'a pas changé, se situe 0.8 MiB plus bas et jusqu'à 11.1 MiB plus haut, avec une exécution
  chacun ; dans la section de la 0.1.8, le même programme avait 116.9, 134.4 et 135.2 MiB aux trois
  dernières lignes.

## 0.1.8

Mesuré le 2026-12-01 entre 23:01 et 23:58 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.7. Ce qui a
changé sur le chemin d'une requête : le serveur compare une adresse avec le chemin canonique du
fichier qu'il a trouvé et, hors de macOS, demande le nom de chaque partie avec les majuscules et les
minuscules échangées ; une requête par un lien ou dans une autre graphie lit les dossiers sur son
chemin. Et les fichiers d'une requête connaissent l'adresse et le journal du serveur, pour dire
quand une requête attend un verrou. L'interpréteur, la préparation et les processus d'analyse n'ont
pas changé.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,366,728 octets |
| Comparé avec | `rusterpret` 0.1.7 tel qu'installé depuis crates.io, 1,359,928 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. Avant chaque exécution, `measure.py` a attendu une charge moyenne de la dernière minute inférieure à 0.9, et a affiché l'attente : 22 attentes, qui ont toutes atteint le seuil, la plus longue après 105 s. Les autres processus ont utilisé 0.03 à 0.06 processeur pendant chaque exécution qui les compte, aucune exécution n'a donc été répétée. La phase `install` ne les compte pas ; ses exécutions ont commencé à une charge moyenne de 0.87 à 0.89. Un autre projet de la machine a suspendu son propre travail pendant ce créneau |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance`, `pages` et `install`, sur le commit
`39cb19e`, dont le code est le code publié, sauf la comparaison sous « La graphie d'une adresse,
côte à côte », qui dit comment elle a été mesurée. Chaque tableau donne la valeur la plus basse et
la plus haute de trois exécutions, en millisecondes sauf si une colonne indique autre chose, à
l'exception du tableau de la mise en place unique, avec une valeur par exécution, du tableau de la
phase `pause`, avec 15 démarrages par ligne, de celui avec 24 pages, avec une exécution par
version, et des comparaisons côte à côte. Les bibliothèques préparées ont été retirées du cache de
pages avant chaque exécution du benchmark et de `endurance`. Les phases `written` et `long` n'ont
pas été exécutées pour la 0.1.8.

### Une installation neuve sous Linux dans la 0.1.8

La phase `install`, trois exécutions, comme décrit sous 0.1.7, depuis la copie de travail à
`39cb19e`. Chaque réponse a été vérifiée pour son statut, sa version, la façon dont elle a été
préparée et son corps, et chaque réponse est une ligne d'un fichier brut.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.6 s | 0.6 s | 0.6 s |
| La toolchain, téléchargée et installée | 21.5 s | 17.7 s | 20.2 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 6.8 s | 6.6 s | 6.8 s |
| Taille de la commande installée | 1,371,008 octets | 1,370,992 octets | 1,371,064 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.36 s | 14.46 s | 14.29 s |
| Dont la préparation de la bibliothèque standard | 14.35 s | 14.45 s | 14.29 s |
| Taille du dossier de cache ensuite | 105,749,054 octets | 105,748,803 octets | 105,749,222 octets |
| Première requête après le premier démarrage, `/calculator` | 122.66 ms | 109.12 ms | 111.34 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 29.30 à 30.12 | 31.44 à 41.79 | 47.05 à 47.54 | 50.78 à 54.33 |
| Requête inchangée de la page préparée | 2000 | 0.282 à 0.291 | 0.350 à 0.383 | 0.387 à 0.505 | 0.466 à 0.541 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 5.903 à 6.338 | 7.136 à 10.132 | 22.206 à 22.633 | 23.379 à 30.779 |
| L'enregistrement lui-même | 200 | 0.075 à 0.176 | 0.138 à 488.434 | 0.081 à 0.165 | 0.183 à 201.361 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.012 à 6.560 | 7.554 à 499.004 | 22.312 à 22.839 | 23.594 à 224.896 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.1 à 92.2 MiB | |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 156.4 à 161.7 MiB | |

Ce que disent les chiffres :

- **La mise en place unique prend 39 à 43 secondes sur cette machine,** contre 41 à 44 secondes
  pour la 0.1.7 : 0.6 s pour rustup, 18 à 22 s pour la toolchain de 1.5 GB, ce qui dépend du
  réseau, 6.6 à 6.8 s pour la compilation, et 14.3 à 14.5 s pour la bibliothèque standard au
  premier démarrage.
- **La première requête après le premier démarrage prend 109 à 123 ms,** contre 106 à 111 ms pour
  la 0.1.7. Après un démarrage ultérieur du serveur, elle prend 29.3 à 30.1 ms pour la petite page
  et 47.1 à 47.5 ms pour la page avec un module, contre 29.3 à 29.7 ms et 46.9 à 47.2 ms.
- **Une requête inchangée prend 0.28 à 0.29 ms** pour la petite page et 0.39 à 0.51 ms pour la page
  avec un module, avec le client en Python, comme dans la 0.1.7.
- **La première requête après une modification prend 5.9 à 6.3 ms** pour la petite page et 22.2 à
  22.6 ms pour la page avec un module, comptés depuis la fin de l'enregistrement, avec un p95 d'au
  plus 10.1 ms et 30.8 ms, comme dans la 0.1.7. L'enregistrement lui-même a pris 0.08 à 0.18 ms de
  médiane. 131 des 1,200 enregistrements ont pris plus de 10 ms, le plus long 1,131 ms, sur le
  disque dur de cette machine, comme dans la 0.1.7.

### Requêtes dans la 0.1.8

| Mesure | Échantillons par exécution | Médiane 0.1.7 | p95 0.1.7 | Médiane 0.1.8 | p95 0.1.8 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.706 à 6.938 | 7.486 à 10.865 | 6.733 à 6.852 | 8.451 à 11.044 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.917 à 35.418 | 48.471 à 51.261 | 34.633 à 35.809 | 50.753 à 55.708 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.144 à 0.209 | 0.189 à 0.247 | 0.149 à 0.199 | 0.191 à 0.241 |
| Requête après une modification, programme de 7 lignes | 300 | 6.353 à 6.434 | 7.455 à 8.378 | 6.381 à 6.568 | 7.809 à 8.655 |
| Requête après une modification, programme de 59 lignes | 300 | 8.028 à 8.234 | 8.968 à 11.307 | 8.004 à 8.263 | 8.951 à 10.003 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.066 à 10.480 | 11.876 à 14.833 | 10.124 à 10.283 | 11.685 à 16.026 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.286 à 36.561 | 42.338 à 44.365 | 36.212 à 36.876 | 44.562 à 45.465 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 24.836 à 25.427 | 26.618 à 32.474 | 25.135 à 25.191 | 26.426 à 34.182 |
| Requête `fib(27)`, interprétée | 30 | 33.840 à 34.278 | 35.483 à 37.331 | 33.279 à 34.172 | 34.670 à 42.667 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.555 à 0.606 | 0.567 à 0.614 | 0.576 à 0.634 | 0.590 à 0.662 |
| Requête arrêtée par la limite de pas | 10 | 511.731 à 525.237 | 524.219 à 537.549 | 511.148 à 514.921 | 526.856 à 536.564 |

Ce que disent les chiffres :

- **Chaque requête de ce tableau prend autant de temps que dans la 0.1.7.** Les plages des
  médianes se recouvrent pour chaque ligne, par exemple 6.38 à 6.57 ms contre 6.35 à 6.43 ms après
  une modification du programme de 7 lignes, 36.21 à 36.88 ms contre 36.29 à 36.56 ms pour
  196 lignes, et 0.149 à 0.199 ms contre 0.144 à 0.209 ms sur une version réutilisée. Le benchmark
  a indiqué 187.1 à 190.8 millions de pas par seconde pour la 0.1.8 et 186.4 à 191.9 millions pour
  la 0.1.7.

| Mesure | Échantillons par exécution | Médiane 0.1.7 | p95 0.1.7 | Médiane 0.1.8 | p95 0.1.8 | Plus haute 0.1.8 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 56.482 à 66.943 | 67.926 à 68.369 | 56.027 à 66.803 | 68.303 à 78.378 | 100.439 à 235.154 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.489 à 0.512 | 0.596 à 0.858 | 0.500 à 0.539 | 0.848 à 0.941 | 1.199 à 1.228 |
| Liste lue depuis le stockage | 300 | 0.384 à 0.404 | 0.442 à 0.473 | 0.407 à 0.436 | 0.452 à 0.623 | 0.490 à 0.766 |

- **Une ligne du stockage se situait plus haut dans chaque exécution :** la liste lue depuis le
  stockage, 0.407 à 0.436 ms contre 0.384 à 0.404 ms. Côte à côte, la même page a répondu dans le
  même temps dans les deux versions (voir « La graphie d'une adresse, côte à côte »). Le stockage
  d'une affaire et le formulaire pour une affaire déjà stockée se recouvrent.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.7 | Plus basse et plus haute 0.1.7 | Médiane 0.1.8 | Plus basse et plus haute 0.1.8 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 36.4 | 33.4 à 1037.6 | 34.3 | 33.3 à 50.8 |
| 0.2 seconde | 27.1 | 26.0 à 36.7 | 27.0 | 25.2 à 42.8 |
| 0.5 seconde | 27.1 | 25.3 à 28.4 | 27.3 | 26.0 à 42.2 |
| 1.0 seconde | 26.9 | 25.3 à 42.2 | 26.6 | 25.4 à 43.9 |

### Pages ordinaires dans la 0.1.8

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.7 | Pas par requête, 0.1.8 | Médiane 0.1.7 | Médiane 0.1.8 | p95 0.1.8 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.141 à 0.163 | 0.142 à 0.180 | 0.164 à 0.215 | 0.03 à 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.225 à 0.231 | 0.221 à 0.229 | 0.248 à 0.335 | 0.34 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.322 à 0.332 | 0.310 à 0.357 | 0.359 à 0.554 | 0.49 à 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 à 0.387 | 0.366 à 0.387 | 0.446 à 0.628 | 1.29 à 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 à 0.381 | 0.371 à 0.373 | 0.421 à 0.617 | 1.67 à 1.73 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.466 à 0.469 | 0.463 à 0.469 | 0.505 à 0.532 | 1.82 à 1.95 |
| `system.rs` | 101 | 39,743 à 39,915 | 39,775 à 39,848 | 0.499 à 0.505 | 0.490 à 0.530 | 0.531 à 0.565 | 1.27 à 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.849 à 0.857 | 0.823 à 0.864 | 0.904 à 0.996 | 4.36 à 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.069 à 1.114 | 1.047 à 1.086 | 1.075 à 1.235 | 5.32 à 5.64 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.405 à 3.455 | 3.309 à 3.335 | 3.695 à 4.621 | 24.90 à 26.75 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.996 à 9.123 | 8.711 à 8.862 | 9.784 à 9.989 | 79.37 à 82.53 |

- **Neuf des onze programmes répondent aussi vite que dans la 0.1.7.** Leurs plages se recouvrent,
  et chacun d'eux exécute le même nombre de pas qu'avant, sauf `system.rs`, dont la `HashMap` part
  d'octets aléatoires dans les deux versions.
- **Deux programmes sont plus rapides dans chaque exécution,** en comparant les bornes des plages :
  `math.rs` de 2.1 à 4.2 pour cent et `integers.rs` de 1.5 à 4.5 pour cent, avec les mêmes pas. La
  0.1.8 n'a changé aucune des instructions qu'ils exécutent ; les travaux ouverts consignent que
  deux compilations d'un même interpréteur diffèrent de quelques pour cent.

### La graphie d'une adresse, côte à côte

Ce que coûte le contrôle de la graphie a été mesuré avec un programme qui lui est propre,
`research/2026-12-01-spelling/cost.py` : la 0.1.7 et la 0.1.8 ont servi le même dossier côte à
côte, sur deux ports, et un client en Python a demandé chaque adresse du tableau 2,000 fois par
programme, à tour de rôle, chaque fois sur une nouvelle connexion, après 50 requêtes de chauffe. Le
dossier contient une page, un fichier, un lien vers le fichier, une page à trois dossiers de
profondeur, une page dans un dossier de 1,000 fichiers, un lien vers ce dossier et la liste de
l'exemple de stockage. Deux exécutions, à 23:58, juste après la mesure, à une charge moyenne de
1.63 et 1.23 avant elles. Une première exécution à 18:25 n'avait pas la liste de l'exemple de
stockage et n'est pas comptée. La sortie brute des trois, une ligne par requête, est gardée avec les
résultats de la mesure.

| Adresse | Ce qu'elle atteint | Médiane 0.1.7, deux exécutions | Médiane 0.1.8, deux exécutions | p95 0.1.7 | p95 0.1.8 |
| --- | --- | ---: | ---: | ---: | ---: |
| `/` | une page, `index.rs` | 0.230 et 0.251 | 0.226 et 0.253 | 0.282 et 0.290 | 0.279 et 0.286 |
| `/style.css` | un fichier | 0.205 et 0.230 | 0.205 et 0.232 | 0.251 | 0.250 et 0.254 |
| `/linked.css` | un lien vers ce fichier | 0.208 et 0.231 | 0.221 et 0.246 | 0.246 et 0.253 | 0.267 et 0.273 |
| `/deep/er/still/page` | une page à trois dossiers de profondeur | 0.262 et 0.283 | 0.268 et 0.293 | 0.303 et 0.306 | 0.315 |
| `/big/page` | une page dans un dossier de 1,000 fichiers | 0.249 et 0.266 | 0.250 et 0.272 | 0.289 et 0.292 | 0.293 et 0.297 |
| `/via/page` | la même page par un lien vers ce dossier | 0.256 et 0.273 | 0.583 et 0.595 | 0.298 | 0.625 et 0.637 |
| `/vorgaenge` | la liste de l'exemple de stockage | 0.375 et 0.388 | 0.370 et 0.389 | 0.418 et 0.423 | 0.420 et 0.428 |

- **Une page ou un fichier coûte au plus 0.010 ms de plus,** et dans certaines exécutions moins :
  les médianes se situent entre 0.005 ms au-dessous et 0.010 ms au-dessus de celles de la 0.1.7, le
  plus pour la page à trois dossiers de profondeur, pour laquelle le nom de chaque dossier est
  demandé dans l'autre graphie.
- **Un fichier par un lien prend 0.013 à 0.014 ms de plus,** parce que le chemin canonique diffère
  de l'adresse et que le serveur lit le dossier du lien.
- **Une page par un lien vers un dossier de 1,000 fichiers prend 0.32 à 0.33 ms de plus,** parce
  que ce dossier est lu en chemin. Une page du même dossier adressée sans le lien coûte autant
  qu'avant.
- **La liste de l'exemple de stockage prend autant de temps que dans la 0.1.7,** 0.370 et 0.389 ms
  contre 0.375 et 0.388 ms. La différence dans le benchmark vient des exécutions, pas de la version.

### Le même appel par quatre voies dans la 0.1.8

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.7 sont ceux de sa section, mesurés le même
jour à 15:41.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.280 à 0.348 | 0.351 à 0.379 | 0.758 à 0.850 |
| API HTTP : run | `/small` | 8 | 2000 | 0.379 à 0.380 | 0.395 à 0.396 | 0.588 à 0.688 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.402 à 0.403 | 0.418 à 0.420 | 0.569 à 0.577 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.102 à 0.107 | 0.108 à 0.174 | 0.138 à 0.260 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.551 à 0.555 | 0.584 à 0.598 | 1.144 à 1.231 |
| API HTTP : run | `/large` | 196 | 2000 | 0.585 à 0.587 | 0.610 à 0.617 | 1.151 à 1.287 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.614 à 0.618 | 0.640 à 0.656 | 1.154 à 1.350 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.288 à 0.298 | 0.306 à 0.541 | 0.339 à 0.662 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 6.980 à 7.017 | 7.611 à 7.941 | 10.614 à 49.060 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.362 à 7.401 | 7.832 à 8.299 | 11.370 à 33.875 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.399 à 7.432 | 7.849 à 8.111 | 11.156 à 37.705 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.606 à 6.760 | 8.352 à 8.938 | 10.282 à 30.944 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 36.896 à 37.355 | 42.847 à 44.418 | 52.761 à 59.341 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.197 à 37.488 | 45.631 à 47.079 | 51.200 à 52.049 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.316 à 37.412 | 48.004 à 50.639 | 54.648 à 56.465 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.554 à 36.796 | 42.362 à 43.520 | 53.773 à 54.971 |

- **Par un navigateur, l'API HTTP et MCP sur HTTP, chaque appel prend autant de temps que dans la
  0.1.7.** Les médianes se recouvrent ou s'écartent d'au plus 0.006 ms, par exemple 0.280 à
  0.348 ms contre 0.278 à 0.346 ms pour la petite page telle qu'un navigateur la demande, et 36.90 à
  37.36 ms contre 37.03 à 37.21 ms pour la première requête après une modification de la grande.
- **MCP sur l'entrée standard se situait plus haut pour une page inchangée dans chaque exécution,**
  0.102 à 0.107 ms contre 0.085 à 0.089 ms pour la petite page et 0.288 à 0.298 ms contre 0.265 à
  0.286 ms pour la grande. La première requête après une modification se recouvre. Côte à côte, la
  0.1.7 et la 0.1.8 ont pris le même temps : `research/2026-12-01-spelling/stdio.py` a lancé les
  deux avec `rusterpret mcp` sur les deux mêmes pages et a appelé `run` 2,000 fois par programme et
  par page, en dix tours de 200 en alternance, deux fois, à 00:40, pendant qu'un autre projet de la
  machine compilait son code, à une charge moyenne de 2.6 à 2.9.

| Exécution | Page | Médiane 0.1.7 | Médiane 0.1.8 | p95 0.1.7 | p95 0.1.8 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | `/small` | 0.092 | 0.091 | 0.166 | 0.169 |
| 1 | `/large` | 0.293 | 0.286 | 0.493 | 0.482 |
| 2 | `/small` | 0.100 | 0.102 | 0.107 | 0.109 |
| 2 | `/large` | 0.295 | 0.296 | 0.303 | 0.304 |

Les médianes des deux programmes s'écartent d'au plus 0.007 ms, dans les deux sens. La différence
dans la phase vient des heures entre les deux mesures, pas de la version.

### Le premier démarrage et la taille dans la 0.1.8

| Mesure | 0.1.7 | 0.1.8 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.37 à 14.60 s | 14.60 à 14.80 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,359,824 octets dans la copie de travail, 1,359,928 octets tel qu'installé | 1,366,728 octets |
| `cargo build --release` depuis un répertoire cible vide | 6.58 s | 13.08 s dans la phase `starts`, 6.87 et 6.62 s lors de deux compilations ensuite |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 787,551 octets | 787,551 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 33.8 à 35.7 MiB | 33.8 à 35.6 MiB |
| Mémoire résidente du serveur après celles-ci | 33.8 à 35.7 MiB | 33.8 à 35.6 MiB |

Le premier démarrage prend 0.0 à 0.4 s de plus dans chaque paire, et la bibliothèque préparée est la
même. Le binaire est 0.5 pour cent plus gros, 6,904 octets de plus que la compilation de la 0.1.7
dans sa copie de travail. La compilation dans la phase `starts` a pris 13.08 s ; compilé encore deux
fois à 23:58 depuis un répertoire cible vide, le programme a pris 6.87 et 6.62 s, comme pour la
0.1.7. Pourquoi la première compilation a pris plus longtemps n'a pas été examiné. Au fil des 2,000
préparations du benchmark, le serveur n'a grossi dans aucune des deux versions. Le temps de
compilation de la 0.1.7 est celui mesuré pour sa propre section.

### Préparations avec quatre clients et sur une machine chargée dans la 0.1.8

Le test ignoré `endurance`, comme dans la section de la 0.1.0, trois exécutions, avec la
bibliothèque retirée du cache de pages avant chaque exécution. « Occupé » signifie qu'un processus
par processeur, 32 en tout, exécutait une boucle sans fin pendant la mesure. Les chiffres de la
0.1.7 sont ceux de sa section, mesurés le même jour entre 15:44 et 16:11.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 77.668 à 81.435 | 89.670 à 97.306 | 104.053 à 105.512 | 862.546 à 1042.920 |
| Préparation, un client, machine au repos | 300 | 33.882 à 34.646 | 36.384 à 36.460 | 43.052 à 45.210 | 50.354 à 56.867 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 30.668 à 31.205 | 36.174 à 36.430 | 42.858 à 45.111 | 53.272 à 54.665 |
| Préparation, un client, tous les processeurs occupés | 300 | 61.111 à 74.844 | 103.816 à 103.891 | 113.859 à 116.029 | 123.369 à 137.866 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 49.704 à 55.574 | 102.715 à 102.915 | 114.684 à 115.151 | 130.272 à 136.015 |

- **Les préparations prennent autant de temps que dans la 0.1.7, ou jusqu'à 1.7 pour cent de
  plus :** 36.4 à 36.5 ms avec un client sur une machine au repos contre 36.2 à 36.3 ms, 36.2 à
  36.4 ms avec quatre clients contre 36.0 à 36.3 ms, et 103.8 à 103.9 ms avec un client sur une
  machine chargée contre 102.1 à 103.2 ms. Elles ont été mesurées à huit heures d'intervalle, pas
  en alternance, et la préparation n'a pas changé.
- **Un processus d'analyse neuf a besoin de 90 à 97 ms pour sa première préparation de ce
  programme,** contre 94 à 98 ms.

### Mémoire au fil de 25,005 préparations dans la 0.1.8

Les trois mêmes exécutions de `endurance` ont relevé la taille résidente de chaque processus, et sa
mémoire anonyme dans `/proc/<pid>/smaps_rollup` : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 à 27.8 | 1 | 30.4 | 58.2 | 12.7 |
| 1 | 1 | 31.7 à 31.8 | 1 | 98.6 à 98.8 | 130.3 à 130.5 | 37.4 à 37.6 |
| 1,001 | 1 | 32.3 à 32.4 | 1 | 119.9 à 120.6 | 152.3 à 152.9 | 59.0 à 59.7 |
| 3,001 | 1 | 32.6 à 32.7 | 1 | 115.8 à 121.1 | 148.5 à 153.7 | 55.2 à 60.5 |
| 5,001 | 1 | 32.6 à 32.7 | 1 | 119.7 à 121.2 | 152.3 à 153.8 | 59.1 à 60.5 |
| 4 | 4 | 41.0 à 42.9 | 4 | 98.3 à 98.9 | 435.5 à 437.9 | 137.5 à 139.3 |
| 4,004 | 4 | 44.9 à 45.4 | 4 | 116.8 à 139.1 | 540.0 à 579.3 | 240.5 à 280.3 |
| 12,004 | 4 | 45.1 à 45.4 | 4 | 119.9 à 139.1 | 548.7 à 580.7 | 249.2 à 281.6 |
| 20,004 | 4 | 45.1 à 46.0 | 4 | 120.0 à 139.4 | 555.8 à 572.9 | 256.1 à 273.6 |

- **La mémoire est la même que dans la 0.1.7.** Les plages de tous les processus ensemble se
  recouvrent sur chaque ligne sauf les deux premières, qui se situent 0.1 à 0.4 MiB plus bas. À
  partir de 4,004 préparations, chacun des quatre processus d'analyse se situe entre 116.8 et
  139.4 MiB, variant d'une exécution à l'autre, comme dans la 0.1.7.

### Mémoire avec 24 pages dans la 0.1.8

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 23:51, juste après
la mesure `endurance`.

| Après | 0.1.7, serveur | 0.1.8, serveur | 0.1.7, processus d'analyse | 0.1.8, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.2 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 124.1 MiB | 116.9 MiB |
| la première modification de chaque page | 82.4 MiB | 82.4 MiB | 131.1 MiB | 134.4 MiB |
| la seconde modification de chaque page | 82.7 MiB | 82.7 MiB | 131.7 MiB | 135.2 MiB |

- **Le serveur occupe exactement autant de mémoire que dans la 0.1.7.** Le processus d'analyse, qui
  n'a pas changé, se situe 7.2 MiB plus bas et 3.5 MiB plus haut ; dans la section de la 0.1.7, le
  même programme avait 124.8, 132.1 et 133.1 MiB.

### La 0.1.7 sur un Mac

Mesuré par l'agent « Rusterpret Debugger » le 2026-12-01 entre 17:07 et 17:57 avec `measure.py`,
sur la version candidate `9396fd0`, dont le code est celui de la 0.1.7 : d'abord la phase `install`
depuis le checkout, puis les phases `benchmarks`, `starts` et `pause` contre `rusterpret` 0.1.6
compilé depuis l'étiquette `v0.1.6`. Le Mac était en cours d'utilisation : ces chiffres ne sont donc
pas une comparaison avec la machine Linux, et le benchmark n'a pas de comparaison avec la 0.1.6
(voir plus bas).

| Environnement | Valeur |
| --- | --- |
| Machine | MacBook avec Apple M5 Max, 18 processeurs logiques, 64 GiB de mémoire, sur secteur |
| Système | macOS 27.0.1 (26A434), `aarch64-apple-darwin`, APFS qui ne distingue pas les majuscules des minuscules |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5, rustup 1.29.3 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,238,528 octets, compilé en 5.17 s depuis un dossier cible vide |
| Charge | partagée. Sur 49 relevés, un par minute de 17:09 à 17:57, la charge moyenne de la dernière minute était de 2.83 à 7.29. Avant chaque exécution, `measure.py` a attendu une charge inférieure à 0.9, 5 minutes d'abord et 1 minute après une attente qui ne l'a pas atteinte, et a mesuré quand même. Pendant les trois exécutions du benchmark qui ont été gardées, les autres processus ont utilisé 1.12, 1.32 et 3.08 processeurs en moyenne |
| Cache de pages | macOS ne peut pas en retirer un fichier sans droits particuliers, les bibliothèques préparées y sont donc restées |

La phase `install`, trois exécutions, comme décrit pour Linux sous 0.1.7, avec les deux mêmes pages.
Chacune des 13,299 réponses a été vérifiée et avait le statut 200.

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 5.1 s | 4.4 s | 5.2 s |
| La toolchain, téléchargée et installée | 114.9 s | 110.5 s | 96.6 s |
| Taille de la toolchain | 1,120,459,555 octets | 1,120,459,555 octets | 1,120,459,555 octets |
| `cargo install` | 9.0 s | 6.9 s | 9.4 s |
| Taille de la commande installée | 1,238,528 octets | 1,238,528 octets | 1,238,528 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 7.69 s | 7.72 s | 8.31 s |
| Dont la préparation de la bibliothèque standard | 7.46 s | 7.48 s | 8.04 s |
| Taille du dossier de cache ensuite | 99,568,908 octets | 99,568,796 octets | 99,569,070 octets |
| Première requête après le premier démarrage, `/calculator` | 146.93 ms | 147.42 ms | 152.29 ms |

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 25.24 à 27.38 | 26.24 à 28.29 | 32.34 à 35.97 | 33.09 à 39.56 |
| Requête inchangée de la page préparée | 2000 | 0.137 à 0.147 | 0.198 à 0.201 | 0.189 à 0.195 | 0.233 à 0.256 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 2.393 à 3.321 | 2.614 à 4.176 | 10.631 à 12.167 | 11.371 à 13.023 |
| L'enregistrement lui-même | 200 | 0.068 à 0.135 | 0.090 à 0.216 | 0.158 à 0.188 | 0.177 à 0.228 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 2.470 à 3.471 | 2.687 à 4.332 | 10.799 à 12.375 | 11.536 à 13.242 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 17 à 19 ms | 18 à 20 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 34.0 MiB | |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 93.6 à 95.7 MiB | |

Le benchmark de la 0.1.7, trois exécutions. Chacune des neuf exécutions contre la 0.1.6 s'est
terminée à `system.rs`, parce que la 0.1.6 y répond par un 501 sous macOS (voir le journal des
modifications de la 0.1.8) : il n'y a donc pas de colonne de la 0.1.6. La première ligne inclut le
temps qu'il a fallu à une enveloppe de l'agent pour choisir un port libre dans la plage que son
runner peut utiliser, avec `lsof`, et n'est pas le démarrage de Rusterpret seul.

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port, avec le choix du port | 20 | 44.539 à 45.406 | 47.392 à 49.110 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 25.356 à 25.684 | 25.861 à 26.979 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.089 | 0.105 à 0.108 |
| Requête après une modification, programme de 7 lignes | 300 | 2.280 à 2.310 | 2.585 à 2.686 |
| Requête après une modification, programme de 59 lignes | 300 | 3.031 à 3.137 | 3.299 à 3.596 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 3.329 à 3.437 | 3.624 à 3.971 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 14.608 à 15.046 | 15.608 à 16.316 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 9.982 à 10.461 | 10.704 à 14.481 |
| Requête `fib(27)`, interprétée | 30 | 17.402 à 17.477 | 17.946 à 18.070 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.262 | 0.272 à 0.283 |
| Requête arrêtée par la limite de pas | 10 | 271.083 à 274.630 | 272.984 à 279.399 |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 8.804 à 8.964 | 9.757 à 9.909 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.329 à 0.373 | 0.801 à 0.888 |
| Liste lue depuis le stockage | 300 | 0.204 à 0.243 | 0.269 à 0.280 |

| Programme | Lignes | Pas par requête | Médiane | p95 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 485 | 0.089 à 0.091 | 0.101 à 0.103 | 0.00 |
| `waiting.rs` | 49 | 5,018 | 0.107 à 0.113 | 0.120 à 0.123 | 0.12 |
| `examples/vorgaenge`, page et module | 101 | 9,995 | 0.155 à 0.164 | 0.169 à 0.185 | 0.25 à 0.29 |
| `abstractions.rs` | 196 | 25,710 | 0.194 à 0.196 | 0.205 à 0.211 | 0.54 à 0.58 |
| `shapes.rs` | 169 | 26,563 | 0.182 à 0.186 | 0.192 à 0.199 | 0.75 à 0.79 |
| `numbers.rs` | 72 | 35,731 | 0.217 à 0.221 | 0.228 à 0.243 | 0.75 à 0.79 |
| `system.rs` | 101 | 40,003 à 40,163 | 0.282 à 0.290 | 0.304 à 0.307 | 0.54 à 0.58 |
| `details.rs` | 212 | 83,540 | 0.430 à 0.436 | 0.456 à 0.466 | 2.00 |
| `collections.rs` | 127 | 131,076 | 0.527 à 0.531 | 0.557 à 0.565 | 2.33 à 2.46 |
| `math.rs` | 189 | 392,586 | 1.256 à 1.271 | 1.331 à 1.336 | 10.88 à 11.04 |
| `integers.rs` | 214 | 1,148,999 | 3.391 à 3.435 | 3.475 à 3.535 | 28.67 à 30.62 |

Les temps natifs sur le Mac viennent par paliers d'environ 0.042 µs, la résolution de l'horloge
là-bas, si bien que la plus petite page affiche 0.00.

Le premier démarrage avec un dossier de cache vide, trois fois par programme à tour de rôle : 7.65,
7.72 et 7.94 s pour la 0.1.6, 7.47, 7.74 et 8.00 s pour la 0.1.7, chacun avec 98,683,170 octets dans
le dossier de cache.

Ce que disent les chiffres :

- **La mise en place unique a pris 120 à 137 secondes :** rustup en 4.4 à 5.2 s, la toolchain de
  1.1 GB en 97 à 115 s, ce qui dépend du réseau, `cargo install` en 6.9 à 9.4 s, et la bibliothèque
  standard en 7.5 à 8.0 s au premier démarrage. La première requête qui a suivi a pris 147 à
  152 ms.
- **Le travail avec la commande installée :** après un démarrage du serveur, la première requête a
  pris 25.2 à 27.4 ms pour la petite page et 32.3 à 36.0 ms pour la page avec un module. Une
  requête inchangée a pris 0.14 à 0.15 ms et 0.19 à 0.20 ms avec le client en Python, 0.089 ms dans
  le benchmark, qui est écrit en Rust. La première requête après une modification a pris 2.4 à
  3.3 ms et 10.6 à 12.2 ms depuis la fin de l'enregistrement, avec un p95 d'au plus 4.2 ms et
  13.0 ms.
- **L'interpréteur a exécuté `fib(27)` en 17.4 à 17.5 ms,** 66 fois les 0.262 ms natifs, à environ
  366 millions de pas par seconde.
- **Non mesuré sur le Mac :** les phases `endurance`, `pages`, `long` et `interface`, et la
  comparaison avec une version plus ancienne.

## 0.1.7

Mesuré le 2026-12-01 entre 15:22 et 16:18 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.6. La 0.1.7
répond aux appels que fait la bibliothèque standard de macOS et mesure une installation neuve (voir
[`CHANGELOG.md`](CHANGELOG.md)). Ce qui a changé sur le chemin d'une requête sous Linux : chaque
requête lit la plateforme pour laquelle elle interprète dans une valeur que garde le processus, une
erreur du système passe par une traduction qui ne change rien quand la cible est l'hôte, et
`Instant` lit une horloge de la requête. Le nouveau tableau « Une installation neuve sous Linux »
mesure la façon dont un développeur installe Rusterpret et travaille avec, de rustup à la première
requête après une modification. Rien dans cette section n'a été mesuré sur un Mac.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,359,824 octets |
| Comparé avec | `rusterpret` 0.1.6 tel qu'installé depuis crates.io, 1,343,264 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. `measure.py` lance une exécution quand la charge moyenne de la dernière minute ne dépasse pas 0.9. Les autres processus ont utilisé 0.02 à 0.04 processeur pendant chaque exécution qui les compte, aucune exécution n'a donc été répétée. La phase `install` ne les compte pas ; ses exécutions ont commencé à une charge moyenne de 0.85 à 0.90. La mesure s'est arrêtée une fois, à 15:37, après les phases `benchmarks` et `pause`, à cause d'une erreur dans `measure.py` (voir le journal des modifications). Les phases restantes ont été exécutées à partir de 15:38 sur le même programme |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance`, `pages` et `install`, sur le code qui
est publié, sauf la comparaison sous « Une ligne examinée à nouveau », qui dit comment elle a été
mesurée. Chaque tableau donne la valeur la plus basse et la plus haute de trois exécutions, en
millisecondes sauf si une colonne indique autre chose, à l'exception du tableau de la mise en place
unique, avec une valeur par exécution, du tableau de la phase `pause`, avec 15 démarrages par ligne,
de celui avec 24 pages, avec une exécution par version, et de celui de la ligne examinée à nouveau,
avec une valeur par tour. Les bibliothèques préparées ont été retirées du cache de pages avant
chaque exécution du benchmark et de `endurance`. Les phases `written` et `long` n'ont pas été
exécutées pour la 0.1.7.

### Une installation neuve sous Linux

La phase `install`, trois exécutions. Chaque exécution part d'un répertoire personnel vide :
l'installeur officiel de rustup depuis https://sh.rustup.rs, puis la toolchain avec les trois
composants que nomme le README, puis `cargo install` du code qui est publié, depuis la copie de
travail, dans un `CARGO_HOME` vide et un dossier cible vide. L'environnement de chaque étape et du
serveur ne contient aucune variable de rustup, de cargo, de Rust ou de Rusterpret provenant de la
session. Ensuite, deux pages du dépôt sont servies depuis un dossier qui leur est propre :
`examples/calculator.rs`, 8 lignes, à `/calculator`, et la page et le module de
`examples/vorgaenge`, 101 lignes en deux fichiers, à `/vorgaenge?status=offen`. Chaque requête
ouvre une nouvelle connexion depuis un client en Python et est chronométrée jusqu'au dernier octet
de la réponse. Chaque réponse a été vérifiée pour son statut, sa version, la façon dont elle a été
préparée et son corps, et chaque réponse est une ligne d'un fichier brut.

La mise en place unique, une valeur par exécution :

| Étape | Exécution 1 | Exécution 2 | Exécution 3 |
| --- | ---: | ---: | ---: |
| rustup, téléchargé et configuré | 0.7 s | 0.7 s | 0.7 s |
| La toolchain, téléchargée et installée | 22.0 s | 19.2 s | 21.1 s |
| Taille de la toolchain | 1,527,084,112 octets | 1,527,084,112 octets | 1,527,084,112 octets |
| `cargo install` | 6.7 s | 6.6 s | 6.6 s |
| Taille de la commande installée | 1,364,200 octets | 1,364,168 octets | 1,364,168 octets |
| Premier démarrage avec un dossier de cache vide, jusqu'à l'affichage de l'adresse | 14.20 s | 14.32 s | 14.47 s |
| Dont la préparation de la bibliothèque standard | 14.20 s | 14.32 s | 14.46 s |
| Taille du dossier de cache ensuite | 105,749,227 octets | 105,748,665 octets | 105,748,947 octets |
| Première requête après le premier démarrage, `/calculator` | 109.87 ms | 105.85 ms | 111.20 ms |

Le travail avec les deux pages, par exécution et par page : 15 démarrages du serveur avec la
bibliothèque préparée, chacun suivi d'une requête ; puis, sur un seul serveur, 2,000 requêtes
inchangées et 200 modifications, chacune une nouvelle valeur : `let x = 8;` avec un autre nombre, et
A-103 dans le module basculée entre ouverte et réglée.

| Mesure | Échantillons par exécution | Médiane `/calculator` | p95 `/calculator` | Médiane `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête après un démarrage du serveur | 15 | 29.30 à 29.71 | 30.82 à 33.00 | 46.89 à 47.16 | 50.37 à 57.58 |
| Requête inchangée de la page préparée | 2000 | 0.272 à 0.289 | 0.345 à 0.362 | 0.370 à 0.500 | 0.417 à 0.527 |
| Première requête après une modification, depuis la fin de l'enregistrement | 200 | 6.028 à 6.168 | 7.782 à 9.289 | 21.994 à 22.728 | 23.220 à 29.330 |
| L'enregistrement lui-même | 200 | 0.080 à 0.155 | 62.059 à 275.191 | 0.078 à 0.145 | 0.159 à 79.169 |
| D'avant l'enregistrement jusqu'à la réponse | 200 | 6.132 à 6.351 | 69.034 à 283.352 | 22.116 à 22.883 | 23.339 à 102.564 |

| Mesure | Échantillons par exécution | Médiane | p95 |
| --- | ---: | ---: | ---: |
| Démarrage du serveur avec la bibliothèque préparée, jusqu'à l'affichage de l'adresse | 30 | 5 ms | 8 à 9 ms |
| Mémoire résidente du serveur après l'exécution | 1 | 92.1 à 92.2 MiB | |
| Mémoire résidente de ses processus d'analyse après l'exécution | 1 | 157.9 à 159.4 MiB | |

Ce que disent les chiffres :

- **La mise en place unique prend 41 à 44 secondes sur cette machine :** 0.7 s pour rustup, 19 à
  22 s pour la toolchain de 1.5 GB, ce qui dépend du réseau, 6.6 à 6.7 s pour la compilation, et
  14.2 à 14.5 s pour la bibliothèque standard au premier démarrage. Du premier démarrage, tout sauf
  au plus 0.01 s est la préparation de la bibliothèque standard.
- **La première requête après le premier démarrage prend 106 à 111 ms.** Le premier processus
  d'analyse d'un nouveau dossier de cache traduit les fonctions de bibliothèque avec lesquelles il
  démarre et les écrit dans le dossier de cache, et un processus ultérieur les y lit. Après un
  démarrage ultérieur du serveur, la première requête prend 29.3 à 29.7 ms pour la petite page et
  46.9 à 47.2 ms pour la page avec un module.
- **Une requête inchangée prend 0.27 à 0.29 ms** pour la petite page et 0.37 à 0.50 ms pour la page
  avec un module, avec un p95 d'au plus 0.53 ms. Le client en Python ajoute du temps : le benchmark,
  qui est écrit en Rust, a besoin de 0.15 à 0.20 ms pour une page de 7 lignes.
- **La première requête après une modification prend 6.0 à 6.2 ms** pour la petite page et 22.0 à
  22.7 ms pour la page avec un module, comptés depuis la fin de l'enregistrement, avec un p95 d'au
  plus 9.3 ms et 29.3 ms. L'enregistrement lui-même a pris 0.08 à 0.16 ms de médiane. 91 des 1,200
  enregistrements ont pris plus de 10 ms, le plus long 946 ms. Un enregistrement, c'est le client
  qui écrit le fichier sur ce disque dur avant de demander à Rusterpret : ces enregistrements
  figurent donc dans le p95 de la dernière ligne et non dans le temps de Rusterpret. Pourquoi
  certains enregistrements ont attendu aussi longtemps n'a pas été examiné.

### Requêtes dans la 0.1.7

| Mesure | Échantillons par exécution | Médiane 0.1.6 | p95 0.1.6 | Médiane 0.1.7 | p95 0.1.7 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.799 à 7.384 | 7.851 à 9.763 | 6.774 à 6.846 | 8.004 à 10.904 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.841 à 36.287 | 49.800 à 51.375 | 34.747 à 35.657 | 42.199 à 53.308 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.142 à 0.160 | 0.174 à 0.205 | 0.161 à 0.204 | 0.188 à 0.270 |
| Requête après une modification, programme de 7 lignes | 300 | 6.355 à 6.600 | 7.428 à 8.942 | 6.376 à 6.590 | 8.365 à 9.906 |
| Requête après une modification, programme de 59 lignes | 300 | 8.126 à 8.215 | 9.433 à 11.670 | 8.098 à 8.281 | 8.708 à 11.029 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.272 à 10.469 | 15.160 à 16.180 | 10.260 à 10.402 | 10.791 à 14.834 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.592 à 36.628 | 43.626 à 45.963 | 36.146 à 36.656 | 43.079 à 43.867 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.320 à 25.401 | 26.859 à 27.142 | 25.343 à 25.588 | 26.935 à 29.456 |
| Requête `fib(27)`, interprétée | 30 | 33.460 à 33.858 | 34.892 à 36.451 | 33.704 à 33.898 | 34.388 à 35.778 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.601 à 0.619 | 0.606 à 0.633 | 0.571 à 0.601 | 0.581 à 0.631 |
| Requête arrêtée par la limite de pas | 10 | 511.384 à 518.749 | 521.450 à 525.299 | 497.066 à 516.023 | 529.805 à 549.955 |
| Formulaire qui stocke une affaire (`examples/ablage`) | 300 | 55.997 à 57.613 | 67.824 à 68.331 | 56.031 à 56.123 | 67.723 à 68.240 |
| Formulaire pour une affaire déjà stockée | 300 | 0.486 à 0.525 | 0.639 à 0.894 | 0.486 à 0.528 | 0.603 à 0.895 |
| Liste lue depuis le stockage | 300 | 0.386 à 0.403 | 0.423 à 0.450 | 0.400 à 0.449 | 0.427 à 0.479 |

Ce que disent les chiffres :

- **Une requête après une modification prend autant de temps que dans la 0.1.6 :** 6.38 à 6.59 ms
  contre 6.36 à 6.60 ms pour le programme de 7 lignes, 36.15 à 36.66 ms contre 36.59 à 36.63 ms
  pour 196 lignes, et 25.34 à 25.59 ms contre 25.32 à 25.40 ms pour la page avec un module. Les
  plages se recouvrent.
- **`fib(27)`, la limite de pas, le démarrage et le stockage prennent autant de temps que dans la
  0.1.6.** Les plages se recouvrent. Le benchmark a indiqué 188.7 à 189.5 millions de pas par
  seconde pour la 0.1.7 et 188.6 à 190.8 millions pour la 0.1.6.
- **Une requête sur une version réutilisée se situait plus haut dans chaque exécution,** 0.161 à
  0.204 ms contre 0.142 à 0.160 ms. La même page de 7 lignes dans le tableau ci-dessous, demandée
  plus tard dans les mêmes exécutions, se situe à 0.152 à 0.189 ms contre 0.163 à 0.174 ms, et une
  comparaison côte à côte ne montre aucune différence (voir plus bas).
- **Stocker une affaire a pris 56.0 à 57.6 ms de médiane dans les deux versions,** contre 66.4 à
  67.1 ms pour la 0.1.6 la veille. Les deux versions ont bougé de la même façon : c'est donc le
  disque qui décide de cette ligne, pas la version.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.6 | Plus basse et plus haute 0.1.6 | Médiane 0.1.7 | Plus basse et plus haute 0.1.7 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 35.5 | 33.4 à 963.9 | 35.0 | 33.5 à 43.9 |
| 0.2 seconde | 27.2 | 25.6 à 31.5 | 26.8 | 25.5 à 28.3 |
| 0.5 seconde | 27.6 | 26.6 à 42.0 | 27.0 | 25.8 à 40.5 |
| 1.0 seconde | 27.4 | 25.9 à 42.4 | 27.0 | 25.6 à 28.6 |

### Pages ordinaires dans la 0.1.7

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.6 | Pas par requête, 0.1.7 | Médiane 0.1.6 | Médiane 0.1.7 | p95 0.1.7 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.163 à 0.174 | 0.152 à 0.189 | 0.193 à 0.236 | 0.03 à 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.193 à 0.231 | 0.219 à 0.259 | 0.246 à 0.359 | 0.32 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.319 à 0.335 | 0.314 à 0.361 | 0.457 à 0.532 | 0.50 à 0.54 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.415 à 0.428 | 0.376 à 0.414 | 0.430 à 0.492 | 1.27 à 1.29 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.372 à 0.381 | 0.367 à 0.400 | 0.413 à 0.464 | 1.59 à 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.463 à 0.498 | 0.455 à 0.486 | 0.499 à 0.571 | 1.80 à 1.91 |
| `system.rs` | 101 | 39,834 à 39,915 | 39,755 à 39,862 | 0.491 à 0.529 | 0.508 à 0.532 | 0.556 à 0.587 | 1.24 à 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 à 0.901 | 0.844 à 0.874 | 0.906 à 1.011 | 4.34 à 4.42 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.049 à 1.127 | 1.044 à 1.080 | 1.175 à 1.247 | 5.20 à 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.456 à 3.512 | 3.320 à 3.380 | 3.786 à 4.560 | 25.29 à 26.09 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.985 à 9.021 | 8.839 à 8.950 | 10.029 à 10.385 | 77.74 à 83.91 |

- **Huit des onze programmes répondent aussi vite que dans la 0.1.6.** Leurs plages se recouvrent,
  et chacun d'eux exécute le même nombre de pas qu'avant, sauf `system.rs`, dont la `HashMap` part
  d'octets aléatoires dans les deux versions.
- **Trois programmes sont plus rapides dans chaque exécution,** en comparant les bornes des plages :
  `math.rs` de 2.2 à 5.5 pour cent, `integers.rs` de 0.4 à 2.0 pour cent et `abstractions.rs` de
  0.2 à 12.1 pour cent, avec les mêmes pas : la 0.1.7 n'a changé aucune des instructions qu'ils
  exécutent. Les travaux ouverts consignent que deux compilations d'un même interpréteur diffèrent
  de 1 à 3 pour cent, et des exécutions isolées de davantage. Cela n'a pas été examiné plus avant.

### Une ligne examinée à nouveau

La requête sur une version réutilisée était plus haute dans chaque exécution du benchmark. Après la
mesure, à 16:24, un petit client en Python (`ab_probe.py` dans le dossier de la session, pas dans le
dépôt) a lancé la 0.1.6 et la 0.1.7 côte à côte avec la même page de 7 lignes et les a interrogées à
tour de rôle, quatre tours de 5,000 requêtes par programme, chacune sur une nouvelle connexion. La
sortie brute est gardée avec les résultats.

| Tour | Médiane 0.1.6 | p95 0.1.6 | Médiane 0.1.7 | p95 0.1.7 |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.157 | 0.202 | 0.169 | 0.206 |
| 2 | 0.154 | 0.211 | 0.179 | 0.235 |
| 3 | 0.182 | 0.232 | 0.178 | 0.227 |
| 4 | 0.192 | 0.226 | 0.179 | 0.225 |

La 0.1.7 a été plus lente dans les deux premiers tours et plus rapide dans les deux derniers. Aucune
différence n'apparaît qui soit plus grande que la différence entre deux tours du même programme.

### Le même appel par quatre voies

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.6 sont ceux de sa section, mesurés la
veille.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.278 à 0.346 | 0.307 à 0.383 | 0.813 à 0.866 |
| API HTTP : run | `/small` | 8 | 2000 | 0.374 à 0.377 | 0.391 | 0.513 à 0.591 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.400 à 0.402 | 0.417 à 0.420 | 0.569 à 0.641 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.085 à 0.089 | 0.095 à 0.107 | 0.134 à 0.166 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.548 à 0.551 | 0.570 à 0.599 | 0.998 à 1.108 |
| API HTTP : run | `/large` | 196 | 2000 | 0.582 à 0.585 | 0.609 à 0.616 | 1.170 à 1.276 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.612 à 0.614 | 0.643 à 0.649 | 0.993 à 1.324 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.265 à 0.286 | 0.274 à 0.589 | 0.335 à 0.692 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 6.919 à 7.012 | 7.458 à 7.912 | 10.333 à 33.665 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.370 à 7.377 | 7.797 à 8.296 | 10.993 à 11.216 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.396 à 7.443 | 7.977 à 8.269 | 22.361 à 41.685 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.617 à 6.717 | 7.537 à 8.279 | 9.776 à 15.173 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 37.029 à 37.207 | 43.208 à 44.909 | 51.707 à 55.368 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.268 à 37.578 | 44.492 à 50.647 | 51.400 à 53.681 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.418 à 37.460 | 46.951 à 50.271 | 52.153 à 54.541 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.614 à 36.906 | 42.760 à 43.468 | 47.968 à 50.301 |

- **Chaque voie prend autant de temps que dans la 0.1.6.** Les médianes de la première requête après
  une modification recouvrent celles de la 0.1.6 ou s'en écartent d'au plus 0.1 ms par chaque voie
  et pour les deux pages, par exemple 6.92 à 7.01 ms contre 7.02 à 7.10 ms pour la petite page telle
  qu'un navigateur la demande, et 37.03 à 37.21 ms contre 36.97 à 37.53 ms pour la grande. Les
  médianes d'un appel inchangé se recouvrent ou s'écartent d'au plus 0.002 ms. Elles ont été
  mesurées à un jour d'intervalle, pas en alternance.

### Le premier démarrage et la taille dans la 0.1.7

| Mesure | 0.1.6 | 0.1.7 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.48 à 14.72 s | 14.57 à 14.74 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,338,992 octets dans la copie de travail, 1,343,264 octets tel qu'installé | 1,359,824 octets |
| `cargo build --release` depuis un répertoire cible vide | 6.46 s | 6.58 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 787,551 octets | 787,551 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 32.9 à 33.8 MiB | 33.8 à 33.9 MiB |
| Mémoire résidente du serveur après celles-ci | 32.9 à 33.8 MiB | 33.8 à 33.9 MiB |

Le premier démarrage prend autant de temps qu'avant, et la bibliothèque préparée est la même. Le
binaire est 1.6 pour cent plus gros, 20,832 octets. Au fil des 2,000 préparations du benchmark, le
serveur n'a grossi dans aucune des deux versions. Le temps de compilation de la 0.1.6 est celui
mesuré pour sa propre section.

### Préparations avec quatre clients et sur une machine chargée

Le test ignoré `endurance`, comme dans la section de la 0.1.0 : il modifie encore et encore un
programme de 196 lignes (`abstractions.rs`) et le demande, chaque requête est donc une préparation.
Il a été exécuté trois fois, avec la bibliothèque retirée du cache de pages avant chaque exécution.
« Occupé » signifie qu'un processus par processeur, 32 en tout, exécutait une boucle sans fin
pendant la mesure. Les chiffres de la 0.1.6 sont ceux de sa section, mesurés la veille.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 78.037 à 81.070 | 93.647 à 98.362 | 102.719 à 108.819 | 893.007 à 913.645 |
| Préparation, un client, machine au repos | 300 | 32.806 à 34.423 | 36.170 à 36.271 | 42.679 à 43.479 | 50.024 à 51.309 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 30.527 à 30.611 | 35.996 à 36.254 | 42.079 à 42.322 | 51.742 à 56.056 |
| Préparation, un client, tous les processeurs occupés | 300 | 56.016 à 75.208 | 102.132 à 103.190 | 113.818 à 113.947 | 124.071 à 130.847 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 52.991 à 67.873 | 102.259 à 103.029 | 114.864 à 116.040 | 128.966 à 136.941 |

- **Les préparations prennent autant de temps que dans la 0.1.6 ou un peu moins :** 36.2 à 36.3 ms
  avec un client sur une machine au repos contre 36.4 à 36.6 ms, 36.0 à 36.3 ms avec quatre clients
  contre 36.2 ms, et 102.1 à 103.2 ms avec un client sur une machine chargée contre 103.8 à
  104.5 ms. Elles ont été mesurées à un jour d'intervalle, pas en alternance.
- **Un processus d'analyse neuf a besoin de 94 à 98 ms pour sa première préparation de ce
  programme,** contre 88 à 98 ms.

### Mémoire au fil de 25,005 préparations dans la 0.1.7

Les trois mêmes exécutions de `endurance` ont relevé la taille résidente de chaque processus, et sa
mémoire anonyme dans `/proc/<pid>/smaps_rollup` : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 à 28.0 | 1 | 30.5 | 58.3 à 58.4 | 12.7 |
| 1 | 1 | 31.7 à 31.8 | 1 | 98.8 à 99.0 | 130.6 à 130.7 | 37.5 à 37.6 |
| 1,001 | 1 | 32.4 à 32.5 | 1 | 120.1 à 120.7 | 152.5 à 153.1 | 59.1 à 59.8 |
| 3,001 | 1 | 32.7 à 32.8 | 1 | 120.4 à 120.8 | 153.1 à 153.5 | 59.7 à 60.1 |
| 5,001 | 1 | 32.7 à 32.8 | 1 | 120.3 à 120.8 | 153.1 à 153.5 | 59.6 à 60.1 |
| 4 | 4 | 42.9 à 43.0 | 4 | 97.4 à 99.3 | 436.0 à 438.8 | 139.5 à 139.7 |
| 4,004 | 4 | 45.3 à 45.8 | 4 | 118.2 à 139.0 | 538.8 à 560.9 | 241.2 à 261.1 |
| 12,004 | 4 | 45.3 à 45.9 | 4 | 118.3 à 139.4 | 564.6 à 569.4 | 265.1 à 269.3 |
| 20,004 | 4 | 45.5 à 46.2 | 4 | 116.3 à 139.6 | 551.6 à 572.1 | 253.7 à 271.9 |

- **Le serveur occupe autant de mémoire que dans la 0.1.6 :** 32.7 à 32.8 MiB après 5,001
  préparations avec un client, contre 32.6 MiB, et 45.3 à 46.2 MiB avec quatre clients, contre 45.2
  à 46.0 MiB.
- **Tous les processus ensemble occupent 533 à 572 MiB avec quatre clients, contre 536 à 593 MiB,**
  sur tous les relevés à partir de 4,004 préparations, y compris ceux après 8,004 et 16,004, que le
  tableau ne montre pas. Sur les mêmes relevés, un seul processus d'analyse a occupé 116 à 140 MiB,
  contre 112 à 140 MiB.

### Mémoire avec 24 pages

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 16:11, juste après
la mesure `endurance`.

| Après | 0.1.6, serveur | 0.1.7, serveur | 0.1.6, processus d'analyse | 0.1.7, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.2 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 125.9 MiB | 124.8 MiB |
| la première modification de chaque page | 82.4 MiB | 82.4 MiB | 132.3 MiB | 132.1 MiB |
| la seconde modification de chaque page | 82.7 MiB | 82.7 MiB | 132.6 MiB | 133.1 MiB |

- **24 pages occupent autant de mémoire que dans la 0.1.6 :** le serveur exactement autant, le
  processus d'analyse à 1.1 MiB près dans les deux sens.

## 0.1.6

Mesuré le 2026-11-30 entre 19:57 et 21:01 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.5. La 0.1.6
permet à une page de stocker des données dans des fichiers (voir [`CHANGELOG.md`](CHANGELOG.md)). Ce
qui a changé sur le chemin d'une requête : l'interpréteur répond aux appels de la bibliothèque pour
les fichiers, chaque requête reçoit une table de fichiers ouverts, qui est vide tant qu'une page
n'en ouvre pas un, et une requête qui a attendu une préparation vérifie les fichiers à partir
desquels elle a été construite. Aucune des pages des tableaux antérieurs n'ouvre de fichier. Le
nouveau tableau « Stocker une affaire » mesure les pages qui le font.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Disque des dossiers mesurés | WDC WD30EFRX, un disque dur rotatif de 3 TB, avec ext4 (`noatime`) |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,338,992 octets |
| Comparé avec | `rusterpret` 0.1.5 tel qu'installé depuis crates.io, 1,321,192 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. `measure.py` lance une exécution quand la charge moyenne de la dernière minute ne dépasse pas 0.9. Les autres processus ont utilisé 0.02 à 0.07 processeur pendant chaque exécution, aucune exécution n'a donc été répétée. Deux lancements antérieurs de la mesure ont été arrêtés à la main parce que le code a été modifié (voir le journal des modifications) : celui de 19:39 avant sa première exécution, celui de 19:43 après cinq exécutions du benchmark. Rien d'eux ne figure dans cette section |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance` et `pages`, sur le code qui est publié,
sauf la colonne native de « Stocker une affaire » et la comparaison sous « Deux lignes examinées à
nouveau », qui disent comment elles ont été mesurées. Chaque tableau donne la valeur la plus basse et la plus haute de trois exécutions, en
millisecondes sauf si une colonne indique autre chose, à l'exception du tableau de la phase `pause`,
avec 15 démarrages par ligne, et de celui avec 24 pages, avec une exécution par version. Les
bibliothèques préparées ont été retirées du cache de pages avant chaque exécution du benchmark et de
`endurance`. Les phases `written` et `long` n'ont pas été exécutées pour la 0.1.6 : l'état du cache
de pages se trouve dans la section de la 0.1.1, la mémoire au fil de 100,000 préparations dans la
section de la 0.1.0.

### Requêtes dans la 0.1.6

| Mesure | Échantillons par exécution | Médiane 0.1.5 | p95 0.1.5 | Médiane 0.1.6 | p95 0.1.6 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.788 à 6.929 | 7.527 à 8.521 | 7.244 à 7.394 | 10.119 à 10.764 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.870 à 36.194 | 50.800 à 52.333 | 34.694 à 42.349 | 52.793 à 56.168 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.183 à 0.200 | 0.223 à 0.251 | 0.185 à 0.198 | 0.231 à 0.251 |
| Requête après une modification, programme de 7 lignes | 300 | 6.429 à 6.535 | 9.234 à 9.963 | 6.372 à 6.613 | 7.447 à 8.932 |
| Requête après une modification, programme de 59 lignes | 300 | 8.038 à 8.232 | 11.190 à 12.150 | 8.034 à 8.221 | 10.916 à 11.388 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.255 à 10.388 | 10.927 à 16.214 | 10.274 à 10.416 | 15.485 à 15.627 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.291 à 36.837 | 44.062 à 46.018 | 36.646 à 37.181 | 43.787 à 49.558 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.532 à 25.897 | 27.691 à 34.233 | 25.204 à 25.606 | 27.435 à 34.948 |
| Requête `fib(27)`, interprétée | 30 | 33.498 à 34.496 | 35.551 à 52.767 | 32.705 à 33.863 | 34.954 à 35.812 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.520 à 0.554 | 0.526 à 0.555 | 0.519 à 0.539 | 0.528 à 0.543 |
| Requête arrêtée par la limite de pas | 10 | 517.698 à 529.204 | 531.618 à 545.230 | 501.927 à 519.015 | 526.720 à 543.577 |

Ce que disent les chiffres :

- **Une requête après une modification prend autant de temps que dans la 0.1.5 :** 6.37 à 6.61 ms
  contre 6.43 à 6.54 ms pour le programme de 7 lignes, 36.65 à 37.18 ms contre 36.29 à 36.84 ms
  pour 196 lignes, et 25.20 à 25.61 ms contre 25.53 à 25.90 ms pour la page avec un module. Les
  plages se recouvrent.
- **`fib(27)` et la limite de pas prennent autant de temps que dans la 0.1.5 :** `fib(27)` prend
  32.71 à 33.86 ms contre 33.50 à 34.50 ms, et la limite de pas est atteinte après 501.9 à 519.0 ms
  contre 517.7 à 529.2 ms. Les plages se recouvrent. Le benchmark a indiqué 188.8 à 195.5 millions
  de pas par seconde pour la 0.1.6 et 185.3 à 190.8 millions pour la 0.1.5.
- **Le démarrage du processus se situe environ 0.46 ms plus haut dans le benchmark,** 7.24 à
  7.39 ms contre 6.79 à 6.93 ms, dans chaque exécution. Une comparaison des seuls démarrages ensuite
  ne montre aucune différence (voir plus bas).
- **La première requête d'un processus neuf** a la même médiane la plus basse, 34.69 ms contre
  34.87 ms. Une exécution de la 0.1.6 a eu une médiane de 42.35 ms ; ses 20 échantillons s'étalaient
  de 34.6 à 900.5 ms, comme le fait la première requête d'un processus neuf dans chaque version.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.5 | Plus basse et plus haute 0.1.5 | Médiane 0.1.6 | Plus basse et plus haute 0.1.6 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 35.6 | 34.4 à 898.1 | 34.5 | 33.7 à 52.3 |
| 0.2 seconde | 26.7 | 25.7 à 36.2 | 27.8 | 26.5 à 42.1 |
| 0.5 seconde | 27.3 | 26.4 à 38.5 | 27.5 | 26.2 à 33.8 |
| 1.0 seconde | 27.1 | 25.8 à 27.9 | 27.4 | 26.2 à 43.7 |

### Stocker une affaire

Trois nouvelles lignes du benchmark, sur `examples/ablage` avec ses deux fichiers. Avant chaque
échantillon de la première ligne, le test supprime la liste stockée, pour que chaque formulaire
stocke à nouveau son affaire. La deuxième ligne envoie à nouveau la même affaire : elle est trouvée
dans la liste et rien n'est stocké. La troisième demande la liste. La 0.1.5 ne sait pas stocker, le
benchmark laisse donc ces lignes de côté pour elle, et la colonne native vient d'un programme à
part : le même `speicher.rs`, compilé avec `rustc -C opt-level=3` et appelé 300 fois par ligne dans
un dossier sur le même disque, trois exécutions de 21:00 à 21:01, après la mesure. Il appelle les
fonctions de `speicher.rs` sans HTTP et ne construit aucune page.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute | Médiane native |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulaire qui stocke une affaire : verrou, nouveau fichier, `sync_all`, `rename`, `sync_all` du dossier | 300 | 43.913 à 55.485 | 66.403 à 67.111 | 78.138 à 78.344 | 79.481 à 122.846 | 67.057 à 67.092 |
| Formulaire pour une affaire déjà stockée : verrou et lecture | 300 | 0.442 à 0.446 | 0.466 à 0.501 | 0.800 à 0.893 | 1.056 à 1.294 | 0.029 |
| Liste lue depuis le stockage | 300 | 0.362 à 0.379 | 0.401 à 0.427 | 0.429 à 0.470 | 0.717 à 0.794 | 0.012 à 0.013 |

Ce que disent les chiffres :

- **Stocker une affaire prend le temps dont le disque a besoin :** 66.4 à 67.1 ms en HTTP, en
  interprété, contre 67.1 ms pour la même fonction en Rust natif, sans HTTP. Les deux `sync_all`
  attendent un disque dur rotatif. Sur un disque sans pièces mobiles, la ligne serait bien plus
  courte ; cela n'a pas été mesuré.
- **Un formulaire dont l'affaire est déjà stockée** prend 0.47 à 0.50 ms, et la liste 0.40 à
  0.43 ms. Une requête à la plus petite page préparée prend 0.19 à 0.20 ms dans le tableau
  ci-dessus : lire le stockage et construire la page prennent donc environ 0.2 à 0.3 ms en
  interprété. Le programme natif a besoin de 0.01 à 0.03 ms pour les seuls appels de `speicher.rs`.

### Pages ordinaires dans la 0.1.6

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.5 | Pas par requête, 0.1.6 | Médiane 0.1.5 | Médiane 0.1.6 | p95 0.1.6 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.141 à 0.167 | 0.157 à 0.172 | 0.188 à 0.238 | 0.03 à 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.248 à 0.263 | 0.209 à 0.256 | 0.273 à 0.347 | 0.33 à 0.34 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.316 à 0.361 | 0.324 à 0.358 | 0.509 à 0.541 | 0.50 à 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.370 à 0.418 | 0.376 à 0.384 | 0.436 à 0.634 | 1.29 à 1.31 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.363 à 0.395 | 0.369 à 0.372 | 0.406 à 0.625 | 1.54 à 1.57 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 à 0.492 | 0.459 à 0.503 | 0.570 à 0.745 | 1.75 à 1.89 |
| `system.rs` | 101 | 39,745 à 39,852 | 39,745 à 39,808 | 0.472 à 0.481 | 0.485 à 0.487 | 0.557 à 0.569 | 1.23 à 1.26 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.792 à 0.841 | 0.830 à 0.834 | 0.981 à 0.994 | 4.51 à 4.66 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.012 à 1.057 | 1.027 à 1.036 | 1.141 à 1.208 | 5.16 à 5.30 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.142 à 3.193 | 3.325 à 3.364 | 4.463 à 4.665 | 24.47 à 25.88 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.546 à 8.611 | 8.704 à 8.847 | 9.803 à 10.253 | 77.48 à 83.74 |

- **Huit des onze programmes répondent aussi vite que dans la 0.1.5.** Leurs plages se recouvrent,
  et chacun d'eux exécute le même nombre de pas qu'avant.
- **Trois programmes sont plus lents dans chaque exécution,** en comparant les bornes des plages :
  `math.rs` de 4.1 à 7.1 pour cent, 3.325 à 3.364 ms contre 3.142 à 3.193 ms, `integers.rs` de 1.1
  à 3.5 pour cent, 8.704 à 8.847 ms contre 8.546 à 8.611 ms, et `system.rs` de 0.8 à 3.2 pour cent,
  0.485 à 0.487 ms contre 0.472 à 0.481 ms. Aucun d'eux n'ouvre de fichier. `math.rs` et
  `integers.rs` exécutent les mêmes pas qu'avant. `system.rs` remplit une `HashMap` dont les
  hachages partent d'octets aléatoires, si bien que son nombre de pas diffère d'une requête à
  l'autre dans les deux versions. `math.rs` a été mesuré à nouveau, voir plus bas.

### Deux lignes examinées à nouveau

Quatre lignes du benchmark étaient plus hautes dans chaque exécution : le démarrage du processus,
`math.rs`, `integers.rs` et `system.rs`. Après la mesure, deux d'entre elles, `math.rs`, le plus
grand écart des trois programmes, et le démarrage, ont été mesurées une nouvelle fois par un petit
client en Python (`tools/ab.py` dans le dossier de la session, pas dans le dépôt), avec quatre
serveurs côte à côte et interrogés à tour de rôle, trois séries à la suite de 20:58 à 21:00, avec
une charge moyenne entre 0.4 et 1.0 :

- la 0.1.5 telle qu'installée depuis crates.io avec `cargo install`, qui l'a compilée sur cette
  machine,
- le code source de la 0.1.5 (`e74bcb5`) compilé dans une copie de travail avec
  `cargo build --release`,
- la 0.1.6 telle que mesurée ci-dessus,
- et un essai de la 0.1.6 où le code pour les fichiers a été sorti de la fonction de l'interpréteur
  qui répond aux appels de la bibliothèque, fonction que `math.rs` appelle pour chaque fonction
  mathématique.

Par série, 2,000 requêtes à `math.rs` avec `x=39` par serveur et 30 démarrages par programme de
`doubled.rs` comme fichier unique, chacun jusqu'à l'affichage de l'adresse.

| Programme | Médiane de `math.rs`, trois séries | Médiane du démarrage, trois séries |
| --- | ---: | ---: |
| 0.1.5 telle qu'installée | 3.149 à 3.210 | 6.340 à 6.478 |
| 0.1.5, le même code source compilé dans une copie de travail | 3.274 à 3.322 | 6.451 à 6.535 |
| 0.1.6 | 3.360 à 3.414 | 6.366 à 6.516 |
| 0.1.6 avec le code pour les fichiers sorti | 3.437 à 3.462 | 6.373 à 6.494 |

- **Environ la moitié de l'écart de `math.rs` vient de la compilation, l'autre moitié du code :**
  le même code source de la 0.1.5 compilé dans une copie de travail est 2.6 à 4.0 pour cent plus
  lent que le programme installé dans chaque série, et la 0.1.6 se situe 1.5 à 4.3 pour cent
  au-dessus de cette compilation. Les deux plages se recouvrent. Les travaux ouverts consignent
  depuis la 0.1.1 que deux compilations d'un même interpréteur diffèrent de 1 à 3 pour cent ; ici,
  l'écart atteint 4.0 pour cent.
- **Sortir le code pour les fichiers l'a rendu plus lent,** dans les trois séries : la taille de
  cette fonction n'est donc pas la raison. L'essai n'a pas été retenu.
- **Le démarrage prend autant de temps que dans la 0.1.5** quand les programmes sont lancés côte à
  côte : 6.37 à 6.52 ms contre 6.34 à 6.48 ms. Les 0.46 ms du benchmark ne sont pas apparues ici.
  Les deux mesures diffèrent : le benchmark crée un dossier et écrit le code source avant chaque
  démarrage, définit les variables que ses tests définissent, et lance chaque programme 20 fois de
  suite, chaque fois juste après l'arrêt du précédent avec son processus d'analyse. La différence
  dans le benchmark n'est pas expliquée.

### Le même appel par quatre voies

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.5 sont ceux de sa section, mesurés le même
jour à 17:21, trois heures plus tôt.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.289 à 0.343 | 0.324 à 0.364 | 0.779 à 0.858 |
| API HTTP : run | `/small` | 8 | 2000 | 0.357 à 0.375 | 0.391 à 0.411 | 0.614 à 0.642 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.398 à 0.400 | 0.414 à 0.420 | 0.545 à 0.647 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.085 à 0.102 | 0.101 à 0.196 | 0.119 à 0.251 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.546 à 0.548 | 0.571 à 0.586 | 1.143 à 1.294 |
| API HTTP : run | `/large` | 196 | 2000 | 0.580 à 0.581 | 0.609 à 0.618 | 1.194 à 1.375 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.608 à 0.610 | 0.633 à 0.639 | 1.107 à 1.341 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.285 à 0.290 | 0.295 à 0.536 | 0.651 à 0.819 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 7.024 à 7.099 | 7.680 à 7.978 | 10.372 à 10.723 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.403 à 7.438 | 8.170 à 8.792 | 11.203 à 11.805 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.471 à 7.480 | 8.329 à 8.617 | 32.258 à 52.983 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.683 à 6.848 | 8.297 à 9.556 | 13.621 à 23.558 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 36.966 à 37.533 | 45.044 à 51.834 | 55.171 à 58.143 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.430 à 37.723 | 44.240 à 51.249 | 53.369 à 57.219 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.556 à 37.960 | 48.657 à 50.882 | 55.975 à 59.147 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.609 à 37.120 | 43.746 à 48.803 | 54.784 à 57.396 |

- **La première requête après une modification prend autant de temps que dans la 0.1.5 par chaque
  voie.** Les médianes recouvrent celles de la 0.1.5 par chaque voie et pour les deux pages, par
  exemple 7.02 à 7.10 ms contre 7.04 à 7.14 ms pour la petite page telle qu'un navigateur la
  demande, et 36.97 à 37.53 ms contre 37.29 à 37.62 ms pour la grande.
- **Un appel inchangé de la petite page par les trois voies de l'interface se situe plus bas que
  les chiffres de la 0.1.5 :** 0.357 à 0.375 ms contre 0.381 à 0.395 ms par l'API HTTP, 0.398 à
  0.400 ms contre 0.403 à 0.414 ms par MCP sur HTTP, 0.085 à 0.102 ms contre 0.106 à 0.108 ms par
  MCP sur l'entrée standard. Ils ont été mesurés à trois heures d'intervalle, pas en alternance.

### Le premier démarrage et la taille dans la 0.1.6

| Mesure | 0.1.5 | 0.1.6 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.47 à 14.53 s | 14.44 à 14.74 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,321,072 octets dans la copie de travail, 1,321,192 octets tel qu'installé | 1,338,992 octets |
| `cargo build --release` depuis un répertoire cible vide | 6.37 s | 6.46 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 787,551 octets | 787,551 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 35.6 à 35.7 MiB | 33.8 à 33.9 MiB |
| Mémoire résidente du serveur après celles-ci | 35.6 à 35.7 MiB | 33.8 à 33.9 MiB |

Le premier démarrage prend autant de temps qu'avant, et la bibliothèque préparée est la même. Le
binaire est 1.4 pour cent plus gros. Au fil des 2,000 préparations du benchmark, le serveur n'a
grossi dans aucune des deux versions. Dans le benchmark, le serveur de la 0.1.6 occupait 1.7 à
1.9 MiB de moins que celui de la 0.1.5, dans chaque exécution ; dans `endurance`, les deux
occupaient autant. Cela n'a pas été examiné. Le temps de compilation de la 0.1.5 est celui mesuré
pour sa propre section.

### Préparations avec quatre clients et sur une machine chargée

Le test ignoré `endurance`, comme dans la section de la 0.1.0 : il modifie encore et encore un
programme de 196 lignes (`abstractions.rs`) et le demande, chaque requête est donc une préparation.
Il a été exécuté trois fois, avec la bibliothèque retirée du cache de pages avant chaque exécution.
« Occupé » signifie qu'un processus par processeur, 32 en tout, exécutait une boucle sans fin
pendant la mesure. Les chiffres de la 0.1.5 sont ceux de sa section, mesurés le même jour de 17:24
à 17:51, trois heures plus tôt.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 79.660 à 82.142 | 88.279 à 98.064 | 104.151 à 106.984 | 917.468 à 945.028 |
| Préparation, un client, machine au repos | 300 | 33.951 à 34.413 | 36.399 à 36.627 | 45.470 à 46.942 | 51.248 à 62.753 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 30.675 à 30.936 | 36.163 à 36.218 | 43.242 à 43.925 | 52.692 à 55.007 |
| Préparation, un client, tous les processeurs occupés | 300 | 55.298 à 62.847 | 103.820 à 104.499 | 114.820 à 116.015 | 122.017 à 130.709 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 52.688 à 60.481 | 102.656 à 103.409 | 115.111 à 116.840 | 129.839 à 133.812 |

- **Les préparations sur une machine au repos prennent autant de temps que dans la 0.1.5 :** 36.4 à
  36.6 ms avec un client contre 36.3 à 36.6 ms, et 36.2 ms avec quatre clients contre 36.1 à
  36.2 ms.
- **Sur une machine chargée, un client se situe 0.7 à 2.4 ms plus haut,** 103.8 à 104.5 ms contre
  102.1 à 103.1 ms, en comparant les bornes des plages. Avec quatre clients, les plages se
  recouvrent : 102.7 à 103.4 ms contre 102.2 à 102.9 ms. Les deux versions ont été mesurées à trois
  heures d'intervalle, avec 32 boucles sans fin sur la machine, et cela n'a pas été examiné plus
  avant.
- **Un processus d'analyse neuf a besoin de 88 à 98 ms pour sa première préparation de ce
  programme,** contre 84 à 98 ms.

### Mémoire au fil de 25,005 préparations dans la 0.1.6

Les trois mêmes exécutions de `endurance` ont relevé la taille résidente de chaque processus, et sa
mémoire anonyme dans `/proc/<pid>/smaps_rollup` : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.8 à 27.9 | 1 | 30.4 à 30.5 | 58.2 à 58.3 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.8 à 99.1 | 130.5 à 130.8 | 37.5 à 37.7 |
| 1,001 | 1 | 32.3 | 1 | 120.3 à 120.8 | 152.6 à 153.0 | 59.3 à 59.7 |
| 3,001 | 1 | 32.6 | 1 | 120.5 à 120.8 | 153.1 à 153.3 | 59.7 à 60.0 |
| 5,001 | 1 | 32.6 | 1 | 120.5 à 121.0 | 153.1 à 153.5 | 59.7 à 60.2 |
| 4 | 4 | 42.8 à 43.0 | 4 | 98.7 à 99.2 | 438.1 à 438.8 | 139.7 à 140.0 |
| 4,004 | 4 | 45.2 à 45.3 | 4 | 111.8 à 139.0 | 536.3 à 572.9 | 236.5 à 272.9 |
| 12,004 | 4 | 45.3 à 45.4 | 4 | 121.1 à 139.6 | 568.2 à 578.8 | 268.2 à 278.6 |
| 20,004 | 4 | 45.3 à 46.0 | 4 | 121.5 à 139.8 | 568.8 à 587.4 | 268.8 à 287.1 |

- **Le serveur occupe autant de mémoire que dans la 0.1.5 :** 32.6 MiB après 5,001 préparations
  avec un client, contre 32.6 à 32.7 MiB, et 45.2 à 46.0 MiB avec quatre clients, contre 45.1 à
  45.5 MiB.
- **Tous les processus ensemble occupent 536 à 593 MiB avec quatre clients, contre 527 à 598 MiB,**
  sur tous les relevés à partir de 4,004 préparations, y compris ceux après 8,004 et 16,004, que le
  tableau ne montre pas. Sur les mêmes relevés, un seul processus d'analyse a occupé 112 à 140 MiB,
  contre 107 à 140 MiB.

### Mémoire avec 24 pages

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 20:47, juste après
la mesure `endurance`.

| Après | 0.1.5, serveur | 0.1.6, serveur | 0.1.5, processus d'analyse | 0.1.6, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.5 MiB |
| 24 pages, première préparation de chacune | 76.0 MiB | 76.0 MiB | 119.7 MiB | 123.1 MiB |
| la première modification de chaque page | 82.4 MiB | 82.4 MiB | 132.6 MiB | 130.0 MiB |
| la seconde modification de chaque page | 82.7 MiB | 82.7 MiB | 133.5 MiB | 130.3 MiB |

- **24 pages occupent autant de mémoire dans le serveur que dans la 0.1.5.** Le processus d'analyse
  était 3.4 MiB plus gros après la première préparation de chaque page et 2.6 à 3.2 MiB plus petit
  après les modifications. Lors de l'exécution pour la section de la 0.1.5, la 0.1.5 compilée dans
  la copie de travail avait 124.8 MiB après les premières préparations : deux exécutions de la 0.1.5
  diffèrent donc de 5 MiB à cet endroit.

## 0.1.5

Mesuré le 2026-11-30 entre 16:55 et 17:51 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.4. La 0.1.5
permet à une page de répondre à un formulaire (voir [`CHANGELOG.md`](CHANGELOG.md)). Ce qui a changé
sur le chemin d'une requête qui n'est pas un formulaire : le serveur lit la méthode avant de choisir
la page, le processus d'analyse cherche un second point d'entrée `post` quand il prépare une page,
et l'interpréteur reçoit le point d'entrée à appeler au lieu de le trouver dans le programme. Aucune
des pages mesurées ici n'a `pub fn post`, ces chiffres montrent donc ce que le changement coûte aux
pages existantes.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,321,072 octets |
| Comparé avec | `rusterpret` 0.1.4 tel qu'installé depuis crates.io, 1,291,176 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos, à une perturbation près. `measure.py` lance une exécution quand la charge moyenne de la dernière minute ne dépasse pas 0.9, et répète une exécution du benchmark pendant laquelle d'autres processus ont utilisé beaucoup de temps processeur. À 17:00, une vérification d'une autre session a tourné sur la même machine pendant environ une minute : la première exécution du benchmark de la 0.1.5 et la deuxième exécution de la 0.1.4 ont été répétées, et la première exécution conservée de la 0.1.5 a vu d'autres processus utiliser 0.19 processeur. Dans toutes les autres exécutions, les autres processus ont utilisé 0.04 à 0.09 processeur |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance` et `pages`, sur le code qui est publié,
sauf la comparaison directe sous le premier tableau, qui dit comment elle a été mesurée. Chaque
tableau donne la valeur la plus basse et la plus haute de trois exécutions, en millisecondes sauf si
une colonne indique autre chose, à l'exception du tableau de la phase `pause`, avec 15 démarrages
par ligne, et de celui avec 24 pages, avec une exécution par version. Les bibliothèques préparées
ont été retirées du cache de pages avant chaque exécution du benchmark et de `endurance`. Les phases
`written` et `long` n'ont pas été exécutées pour la 0.1.5 : l'état du cache de pages se trouve dans
la section de la 0.1.1, la mémoire au fil de 100,000 préparations dans la section de la 0.1.0.

### Requêtes dans la 0.1.5

| Mesure | Échantillons par exécution | Médiane 0.1.4 | p95 0.1.4 | Médiane 0.1.5 | p95 0.1.5 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.627 à 6.718 | 7.619 à 10.982 | 6.663 à 7.174 | 8.848 à 11.072 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.822 à 36.073 | 51.711 à 52.613 | 34.977 à 36.702 | 48.356 à 52.414 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.141 à 0.182 | 0.171 à 0.222 | 0.165 à 0.203 | 0.206 à 0.260 |
| Requête après une modification, programme de 7 lignes | 300 | 6.333 à 6.553 | 7.271 à 9.852 | 6.341 à 6.537 | 7.165 à 9.387 |
| Requête après une modification, programme de 59 lignes | 300 | 8.009 à 8.216 | 9.142 à 12.083 | 8.072 à 8.253 | 8.861 à 10.970 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.224 à 10.301 | 15.030 à 15.730 | 10.208 à 10.309 | 11.485 à 13.720 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 36.486 à 36.694 | 43.281 à 45.304 | 36.346 à 36.858 | 43.529 à 44.003 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 25.299 à 25.680 | 27.443 à 38.900 | 25.381 à 25.594 | 27.402 à 33.158 |
| Requête `fib(27)`, interprétée | 30 | 34.670 à 35.070 | 35.970 à 38.366 | 34.866 à 36.683 | 36.243 à 58.171 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.574 à 0.596 | 0.586 à 0.601 | 0.578 à 0.601 | 0.587 à 0.612 |
| Requête arrêtée par la limite de pas | 10 | 525.530 à 531.504 | 537.357 à 548.200 | 530.292 à 555.426 | 536.948 à 569.071 |

Ce que disent les chiffres :

- **Une requête après une modification prend autant de temps que dans la 0.1.4 :** 6.34 à 6.54 ms
  contre 6.33 à 6.55 ms pour le programme de 7 lignes, 36.35 à 36.86 ms contre 36.49 à 36.69 ms
  pour 196 lignes, et 25.38 à 25.59 ms contre 25.30 à 25.68 ms pour la page avec un module.
- **Une exécution de la 0.1.5 a été plus lente dans chaque ligne qui ne fait que calculer.** La
  deuxième exécution a pris 36.68 ms pour `fib(27)` et 555.4 ms jusqu'à la limite de pas, et le
  benchmark a indiqué 174.2 millions de pas par seconde, là où les deux autres exécutions de la
  0.1.5 indiquaient 183.3 et 182.9 millions et celles de la 0.1.4 182.0 à 184.3 millions. Les
  autres processus ont utilisé 0.04 processeur pendant cette exécution. Une comparaison directe
  juste après la série, avec les deux programmes lancés côte à côte et interrogés à tour de rôle,
  40 tours deux fois, a donné le même `fib(27)` pour les deux : des médianes de 34.51 et 34.52 ms
  pour la 0.1.5 contre 34.62 et 34.40 ms pour la 0.1.4. L'interpréteur n'a pas changé dans la
  0.1.5, à part le point d'entrée qu'il reçoit. Les travaux ouverts dans `CONTRIBUTING.md`
  consignent depuis la 0.1.1 que des exécutions isolées d'une même compilation diffèrent davantage
  que deux compilations entre elles.
- **Une requête inchangée au programme de 7 lignes** prend 0.165 à 0.203 ms contre 0.141 à
  0.182 ms. Les plages se recouvrent. Dans la comparaison directe, les médianes étaient de 0.419 et
  0.413 ms contre 0.422 et 0.403 ms, mesurées depuis Python avec une nouvelle connexion par requête.
- **La première requête d'un processus neuf** prend 34.98 à 36.70 ms contre 34.82 à 36.07 ms.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.4 | Plus basse et plus haute 0.1.4 | Médiane 0.1.5 | Plus basse et plus haute 0.1.5 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 35.1 | 33.3 à 1053.1 | 34.0 | 33.0 à 49.3 |
| 0.2 seconde | 26.6 | 25.2 à 30.4 | 26.3 | 25.3 à 40.3 |
| 0.5 seconde | 26.6 | 25.2 à 29.4 | 27.4 | 25.2 à 40.8 |
| 1.0 seconde | 26.6 | 25.3 à 42.5 | 26.6 | 25.0 à 41.4 |

### Pages ordinaires dans la 0.1.5

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.4 | Pas par requête, 0.1.5 | Médiane 0.1.4 | Médiane 0.1.5 | p95 0.1.5 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.158 à 0.177 | 0.140 à 0.164 | 0.158 à 0.224 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.228 à 0.248 | 0.210 à 0.255 | 0.265 à 0.335 | 0.32 à 0.34 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.314 à 0.329 | 0.324 à 0.330 | 0.467 à 0.538 | 0.50 à 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.369 à 0.378 | 0.373 à 0.402 | 0.416 à 0.614 | 1.27 à 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.366 à 0.368 | 0.346 à 0.373 | 0.423 à 0.609 | 1.62 à 1.64 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.448 à 0.452 | 0.444 à 0.458 | 0.483 à 0.677 | 1.82 à 1.93 |
| `system.rs` | 101 | 39,664 à 39,824 | 39,755 à 39,834 | 0.479 à 0.563 | 0.478 à 0.552 | 0.533 à 0.591 | 1.25 à 1.30 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.795 à 0.826 | 0.817 à 0.845 | 0.920 à 1.013 | 4.45 à 4.62 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.017 à 1.026 | 1.023 à 1.067 | 1.131 à 1.213 | 5.25 à 5.58 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.194 à 3.248 | 3.168 à 3.365 | 3.727 à 4.521 | 26.30 à 26.57 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.628 à 9.224 | 8.402 à 9.015 | 9.644 à 10.387 | 83.25 à 86.48 |

- **Les onze programmes répondent aussi vite que dans la 0.1.4.** Leurs plages se recouvrent, et
  chaque programme exécute le même nombre de pas, sauf `system.rs`, qui remplit une `HashMap` dont
  les hachages partent d'octets aléatoires, si bien que son nombre de pas diffère d'une requête à
  l'autre dans les deux versions.

### Le même appel par quatre voies

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.4 sont ceux de sa section, mesurés le même
jour à 13:06, environ quatre heures plus tôt.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.296 à 0.349 | 0.368 à 0.377 | 0.761 à 0.874 |
| API HTTP : run | `/small` | 8 | 2000 | 0.381 à 0.395 | 0.399 à 0.412 | 0.564 à 0.770 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.403 à 0.414 | 0.420 à 0.433 | 0.552 à 0.793 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.106 à 0.108 | 0.112 à 0.194 | 0.147 à 0.269 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.548 à 0.552 | 0.575 à 0.606 | 1.143 à 1.232 |
| API HTTP : run | `/large` | 196 | 2000 | 0.580 | 0.609 à 0.613 | 1.214 à 1.309 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.607 à 0.611 | 0.634 à 0.638 | 1.158 à 1.241 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.282 à 0.293 | 0.505 à 0.538 | 0.617 à 0.875 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 7.043 à 7.141 | 7.816 à 11.679 | 10.368 à 131.280 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.355 à 7.504 | 7.794 à 8.823 | 11.015 à 37.963 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.427 à 7.471 | 7.917 à 8.622 | 10.321 à 23.509 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.681 à 6.779 | 7.644 à 10.121 | 10.591 à 72.578 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 37.292 à 37.622 | 42.958 à 47.450 | 53.757 à 62.141 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.425 à 37.795 | 48.193 à 50.585 | 55.525 à 57.381 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.712 à 37.957 | 44.717 à 51.950 | 52.327 à 70.860 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.197 à 37.158 | 42.413 à 45.246 | 53.580 à 167.931 |

Ce que disent les chiffres :

- **Une modification de la petite page prend autant de temps que dans la 0.1.4** par chaque voie,
  par exemple 7.04 à 7.14 ms contre 7.00 à 7.06 ms telle qu'un navigateur la demande.
- **Une modification de la grande page se situe 0.2 à 0.5 ms plus haut telle qu'un navigateur la
  demande, par l'API HTTP et par MCP sur HTTP,** en comparant les bornes des plages : 37.29 à
  37.62 ms contre 37.09 à 37.17 ms telle qu'un navigateur la demande, et 37.71 à 37.96 ms contre
  37.38 à 37.59 ms par MCP sur HTTP. Par MCP sur l'entrée standard, les plages se recouvrent. Le
  benchmark, qui a mesuré les deux versions en alternance, ne montre aucune différence pour le même
  programme, 36.35 à 36.86 ms contre 36.49 à 36.69 ms.
- **Un appel inchangé de la petite page se situe 0.002 à 0.017 ms plus haut par les trois voies de
  l'interface,** en comparant les bornes des plages : 0.381 à 0.395 ms contre 0.377 à 0.378 ms par
  l'API HTTP, 0.403 à 0.414 ms contre 0.401 à 0.403 ms par MCP sur HTTP, et 0.106 à 0.108 ms contre
  0.089 à 0.106 ms par MCP sur l'entrée standard. Telle qu'un navigateur la demande, la petite page
  prend 0.296 à 0.349 ms contre 0.291 à 0.351 ms, et, par chaque voie, la grande page s'écarte d'au
  plus 0.004 ms de la 0.1.4.

### Le premier démarrage et la taille dans la 0.1.5

| Mesure | 0.1.4 | 0.1.5 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.67 à 14.75 s | 14.53 à 14.75 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,291,024 octets dans la copie de travail, 1,291,176 octets tel qu'installé | 1,321,072 octets |
| `cargo build --release` depuis un répertoire cible vide | 6.12 s | 6.37 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 787,551 octets | 787,551 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 33.8 à 35.6 MiB | 35.7 MiB |
| Mémoire résidente du serveur après celles-ci | 33.8 à 35.6 MiB | 35.7 MiB |

Le premier démarrage prend autant de temps qu'avant, et la bibliothèque préparée est la même. Le
binaire est 2 pour cent plus gros. Au fil des 2,000 préparations du benchmark, le serveur n'a grossi
dans aucune des deux versions. Le temps de compilation de la 0.1.4 est celui mesuré pour sa propre
section.

### Préparations avec quatre clients et sur une machine chargée

Le test ignoré `endurance`, comme dans la section de la 0.1.0 : il modifie encore et encore un
programme de 196 lignes (`abstractions.rs`) et le demande, chaque requête est donc une préparation.
Il a été exécuté trois fois, avec la bibliothèque retirée du cache de pages avant chaque exécution.
« Occupé » signifie qu'un processus par processeur, 32 en tout, exécutait une boucle sans fin
pendant la mesure. Les chiffres de la 0.1.4 sont ceux de sa section, mesurés le même jour à 13:09,
environ quatre heures plus tôt.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 78.228 à 79.187 | 84.133 à 97.614 | 99.558 à 106.117 | 877.120 à 903.681 |
| Préparation, un client, machine au repos | 300 | 34.263 à 34.810 | 36.335 à 36.586 | 43.585 à 46.641 | 51.424 à 60.888 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 30.489 à 30.987 | 36.125 à 36.202 | 42.672 à 45.058 | 53.816 à 56.697 |
| Préparation, un client, tous les processeurs occupés | 300 | 61.260 à 77.515 | 102.069 à 103.122 | 113.808 à 116.065 | 127.613 à 132.931 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 51.918 à 64.012 | 102.221 à 102.870 | 114.054 à 117.254 | 127.160 à 135.650 |

Ce que disent les chiffres :

- **Les préparations prennent autant de temps que dans la 0.1.4 :** 36.3 à 36.6 ms avec un client
  contre 36.2 ms, 36.1 à 36.2 ms avec quatre clients, comme avant, et 102 à 103 ms sur une machine
  chargée contre 102 à 104 ms.
- **Un processus d'analyse neuf a besoin de 84 à 98 ms pour sa première préparation de ce
  programme,** contre 85 à 94 ms.

### Mémoire au fil de 25,005 préparations dans la 0.1.5

Les trois mêmes exécutions de `endurance` ont relevé la taille résidente de chaque processus, et sa
mémoire anonyme dans `/proc/<pid>/smaps_rollup` : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 | 1 | 30.3 à 30.5 | 58.2 à 58.4 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.7 à 98.9 | 130.4 à 130.7 | 37.5 à 37.8 |
| 1,001 | 1 | 32.3 à 32.4 | 1 | 120.0 à 120.2 | 152.4 à 152.6 | 59.2 à 59.3 |
| 3,001 | 1 | 32.6 à 32.7 | 1 | 120.1 à 120.5 | 152.8 à 153.2 | 59.6 à 59.9 |
| 5,001 | 1 | 32.6 à 32.7 | 1 | 120.1 à 120.5 | 152.8 à 153.2 | 59.5 à 59.9 |
| 4 | 4 | 42.1 à 42.9 | 4 | 98.8 à 99.2 | 438.0 à 438.5 | 139.1 à 139.9 |
| 4,004 | 4 | 45.1 à 45.3 | 4 | 106.7 à 139.2 | 526.9 à 560.7 | 227.1 à 260.9 |
| 12,004 | 4 | 45.1 à 45.5 | 4 | 119.4 à 139.6 | 559.7 à 582.0 | 259.9 à 282.1 |
| 20,004 | 4 | 45.1 à 45.5 | 4 | 124.4 à 139.7 | 564.2 à 592.7 | 264.3 à 292.7 |

Ce que disent les chiffres :

- **Le serveur occupe autant de mémoire que dans la 0.1.4 :** 32.6 à 32.7 MiB après 5,001
  préparations avec un client, contre 32.6 MiB, et 45.1 à 45.5 MiB avec quatre clients, contre 45.2
  à 45.9 MiB.
- **Tous les processus ensemble occupent 527 à 598 MiB avec quatre clients, contre 517 à 574 MiB,**
  sur tous les relevés à partir de 4,004 préparations, y compris ceux après 8,004 et 16,004, que le
  tableau ne montre pas. Les plages se recouvrent, et la 0.1.5 monte 24 MiB plus haut. Sur les
  mêmes relevés, un seul processus d'analyse a occupé 107 à 140 MiB, contre 112 à 140 MiB dans la 0.1.4 : le maximum est le
  même, et dans la 0.1.5 davantage des quatre en étaient proches au même relevé. Leur code pour une
  page sans formulaire n'a pas changé, à part la recherche de `post`.

### Mémoire avec 24 pages

La phase `pages`, comme dans la section de la 0.1.4, une exécution par version, à 17:51, juste après
la mesure `endurance`.

| Après | 0.1.4, serveur | 0.1.5, serveur | 0.1.4, processus d'analyse | 0.1.5, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.3 MiB |
| 24 pages, première préparation de chacune | 76.3 MiB | 76.0 MiB | 125.3 MiB | 124.8 MiB |
| la première modification de chaque page | 82.6 MiB | 82.4 MiB | 132.4 MiB | 132.3 MiB |
| la seconde modification de chaque page | 82.9 MiB | 82.7 MiB | 133.1 MiB | 133.3 MiB |

- **24 pages occupent autant de mémoire que dans la 0.1.4,** dans le serveur et dans le processus
  d'analyse. Le serveur de la 0.1.4 a occupé autant que lors de l'exécution pour sa propre section,
  à 0.1 MiB près.

## 0.1.4

Mesuré le 2026-11-30 entre 12:50 et 13:39 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 à la 0.1.3. La 0.1.4
change le chemin d'une préparation (voir [`CHANGELOG.md`](CHANGELOG.md)) : le processus d'analyse
envoie au serveur les fonctions de bibliothèque conservées d'une page une seule fois, et ensuite
seulement celles qu'il a ajoutées, et une page va au processus d'analyse qui conserve ses fonctions
chaque fois que celui-ci est libre. L'interpréteur trouve une fonction dans deux listes au lieu
d'une.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,291,024 octets |
| Comparé avec | `rusterpret` 0.1.3 tel qu'installé depuis crates.io, 1,254,872 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. `measure.py` lance une exécution quand la charge moyenne de la dernière minute ne dépasse pas 0.9. Les autres processus ont utilisé 0.02 à 0.03 processeur pendant les exécutions |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance` et `pages`, sur le code qui est publié,
sauf la comparaison de la première requête sous le premier tableau, qui dit comment elle a été
mesurée. Chaque tableau donne la valeur la plus basse et la plus haute de trois exécutions, en
millisecondes sauf si une colonne indique autre chose, à l'exception du tableau de la phase
`pause`, avec 15 démarrages par ligne, et de celui avec 24 pages, avec une exécution par version.
Les bibliothèques préparées ont été retirées du cache de pages avant chaque exécution du benchmark
et de `endurance`. Les phases `written` et `long` n'ont pas été exécutées pour la 0.1.4 : l'état du
cache de pages se trouve dans la section de la 0.1.1, la mémoire au fil de 100,000 préparations
dans la section de la 0.1.0.

### Requêtes dans la 0.1.4

| Mesure | Échantillons par exécution | Médiane 0.1.3 | p95 0.1.3 | Médiane 0.1.4 | p95 0.1.4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.597 à 6.706 | 7.174 à 7.535 | 6.583 à 6.926 | 7.812 à 10.042 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.405 à 35.239 | 48.870 à 50.916 | 34.813 à 36.151 | 50.482 à 54.412 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.141 à 0.178 | 0.177 à 0.229 | 0.141 à 0.189 | 0.176 à 0.220 |
| Requête après une modification, programme de 7 lignes | 300 | 10.042 à 10.171 | 11.168 à 11.474 | 6.334 à 6.566 | 7.323 à 9.229 |
| Requête après une modification, programme de 59 lignes | 300 | 11.601 à 11.997 | 12.385 à 13.218 | 7.985 à 8.222 | 9.234 à 11.304 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.218 à 10.282 | 11.728 à 14.100 | 10.147 à 10.341 | 11.763 à 13.386 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 40.894 à 41.277 | 46.869 à 47.417 | 36.134 à 36.404 | 42.132 à 42.520 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 28.875 à 29.298 | 30.379 à 31.236 | 25.089 à 25.211 | 26.641 à 26.966 |
| Requête `fib(27)`, interprétée | 30 | 34.136 à 34.728 | 35.615 à 44.645 | 34.212 à 34.974 | 35.418 à 43.102 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.525 à 0.567 | 0.537 à 0.576 | 0.537 à 0.545 | 0.547 à 0.553 |
| Requête arrêtée par la limite de pas | 10 | 509.138 à 528.476 | 529.812 à 560.361 | 524.708 à 526.547 | 537.160 à 553.659 |

Ce que disent les chiffres :

- **Une requête après une modification prend 3.4 à 5.2 ms de moins :** 6.33 à 6.57 ms contre 10.04
  à 10.17 ms pour le programme de 7 lignes, 7.99 à 8.22 ms contre 11.60 à 12.00 ms pour 59 lignes,
  36.13 à 36.40 ms contre 40.89 à 41.28 ms pour 196 lignes, et 25.09 à 25.21 ms contre 28.88 à
  29.30 ms pour la page avec un module. Pour la plus petite page, cela fait un tiers de moins. La
  section de la 0.1.3 avait mesuré environ 0.004 ms pour chaque fonction de bibliothèque conservée
  que transporte une préparation, et 973 d'entre elles font 3.9 ms.
- **La réponse avec un diagnostic prend autant de temps qu'avant,** 10.15 à 10.34 ms contre 10.22 à
  10.28 ms. Elle n'envoie aucun programme.
- **L'interpréteur est aussi rapide que dans la 0.1.3.** `fib(27)` prend 34.21 à 34.97 ms contre
  34.14 à 34.73 ms, le benchmark indique 182.5 à 186.8 millions de pas par seconde contre 183.9 à
  187.0 millions, et une requête que la limite de pas arrête prend 524.7 à 526.5 ms contre 509.1 à
  528.5 ms. Les plages se recouvrent.
- **La première requête d'un processus neuf** prend 34.81 à 36.15 ms contre 34.41 à 35.24 ms dans
  ce tableau. Sa première préparation envoie toutes les fonctions conservées, comme avant. Une
  comparaison directe a ensuite lancé chaque programme 100 fois en alternance, trois fois, avec
  `examples/calculator.rs` et la requête envoyée dès que l'adresse était affichée : les médianes
  étaient de 34.19, 34.30 et 34.18 ms pour la 0.1.4 contre 34.30, 34.24 et 34.16 ms pour la 0.1.3.
  Il n'y a pas de différence.
- **Une requête inchangée au programme de 7 lignes** prend 0.141 à 0.189 ms contre 0.141 à
  0.178 ms.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.3 | Plus basse et plus haute 0.1.3 | Médiane 0.1.4 | Plus basse et plus haute 0.1.4 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 34.8 | 33.3 à 833.3 | 35.5 | 34.0 à 52.1 |
| 0.2 seconde | 26.5 | 25.4 à 28.2 | 26.7 | 25.7 à 40.5 |
| 0.5 seconde | 26.9 | 26.0 à 41.8 | 26.8 | 26.1 à 27.7 |
| 1.0 seconde | 27.3 | 26.2 à 43.2 | 26.8 | 26.1 à 28.7 |

### Pages ordinaires dans la 0.1.4

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.3 | Pas par requête, 0.1.4 | Médiane 0.1.3 | Médiane 0.1.4 | p95 0.1.4 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 447 | 447 | 0.142 à 0.165 | 0.144 à 0.180 | 0.169 à 0.213 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.208 à 0.229 | 0.213 à 0.261 | 0.257 à 0.319 | 0.32 à 0.34 |
| `examples/vorgaenge`, page et module | 101 | 9,957 | 9,957 | 0.304 à 0.316 | 0.301 à 0.318 | 0.337 à 0.530 | 0.49 à 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 à 0.383 | 0.372 à 0.421 | 0.450 à 0.627 | 1.25 à 1.32 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.361 à 0.369 | 0.368 à 0.411 | 0.454 à 0.601 | 1.56 à 1.66 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 à 0.511 | 0.451 à 0.523 | 0.514 à 0.564 | 1.78 à 1.87 |
| `system.rs` | 101 | 39,692 à 39,962 | 39,725 à 40,045 | 0.475 à 0.496 | 0.477 à 0.509 | 0.528 à 0.583 | 1.26 à 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.813 à 0.822 | 0.798 à 0.849 | 0.905 à 0.982 | 4.53 à 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.020 à 1.028 | 1.024 à 1.049 | 1.149 à 1.191 | 5.09 à 5.48 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.234 à 3.286 | 3.215 à 3.284 | 4.266 à 4.325 | 24.51 à 26.19 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.580 à 8.692 | 8.476 à 8.990 | 9.849 à 10.158 | 79.23 à 87.20 |

- **Les onze programmes répondent tous aussi vite que dans la 0.1.3.** Leurs plages se recouvrent,
  et chaque programme exécute le même nombre de pas, sauf `system.rs`, qui remplit une `HashMap`
  dont les hachages partent d'octets aléatoires, si bien que son nombre de pas diffère d'une requête
  à l'autre dans les deux versions.

### Le même appel par quatre voies

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python. La phase ne
mesure que le nouveau programme. Les chiffres de la 0.1.3 sont ceux de sa section, mesurés la veille
au soir, après le même démarrage de la machine.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.291 à 0.351 | 0.364 à 0.394 | 0.730 à 0.928 |
| API HTTP : run | `/small` | 8 | 2000 | 0.377 à 0.378 | 0.393 à 0.395 | 0.531 à 0.576 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.401 à 0.403 | 0.417 à 0.421 | 0.558 à 0.648 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.089 à 0.106 | 0.095 à 0.113 | 0.127 à 0.176 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.549 à 0.551 | 0.575 à 0.584 | 1.037 à 1.232 |
| API HTTP : run | `/large` | 196 | 2000 | 0.577 à 0.578 | 0.602 à 0.611 | 1.133 à 1.177 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.608 à 0.609 | 0.633 à 0.637 | 1.092 à 1.215 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.279 à 0.292 | 0.291 à 0.538 | 0.455 à 0.656 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 7.002 à 7.055 | 7.586 à 8.468 | 10.313 à 21.189 |
| API HTTP : write et run | `/small` | 8 | 200 | 7.336 à 7.388 | 7.780 à 8.055 | 10.731 à 11.196 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 7.431 à 7.478 | 8.257 à 8.829 | 10.562 à 54.539 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 6.668 à 6.693 | 7.252 à 7.869 | 10.572 à 35.866 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 37.091 à 37.168 | 43.678 à 46.200 | 54.388 à 59.272 |
| API HTTP : write et run | `/large` | 196 | 200 | 37.211 à 37.574 | 45.026 à 50.365 | 51.474 à 54.849 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 37.380 à 37.586 | 48.057 à 49.165 | 51.682 à 58.481 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 36.456 à 37.022 | 42.107 à 44.128 | 48.312 à 57.870 |

Ce que disent les chiffres :

- **Une modification prend 3.0 à 5.4 ms de moins, par chaque voie :** 7.00 à 7.06 ms contre 10.33 à
  10.71 ms pour la petite page telle qu'un navigateur la demande, et 37.09 à 37.17 ms contre 41.70 à
  41.98 ms pour la grande. L'écart le plus faible concerne la petite page par MCP sur l'entrée
  standard, 3.0 à 3.4 ms, le plus fort la grande page par la même voie, jusqu'à 5.4 ms.
- **Un appel inchangé prend à peu près autant de temps que dans la 0.1.3 :** 0.377 à 0.378 ms par
  l'API HTTP pour la petite page, comme avant. Pour la grande page, les médianes se situent 0.002 à
  0.005 ms plus haut par trois des quatre voies, par exemple 0.577 à 0.578 ms contre 0.574 à
  0.576 ms par l'API HTTP, mesurés sur deux jours différents.

### Le premier démarrage et la taille dans la 0.1.4

| Mesure | 0.1.3 | 0.1.4 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.51 à 14.63 s | 14.16 à 14.66 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,254,856 octets dans la copie de travail, 1,254,872 octets tel qu'installé | 1,291,024 octets |
| `cargo build --release` depuis un répertoire cible vide | 5.84 s | 6.12 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 787,733 octets | 787,551 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 36.0 à 38.0 MiB | 33.9 à 35.7 MiB |
| Mémoire résidente du serveur après celles-ci | 36.0 à 38.0 MiB | 33.9 à 35.7 MiB |

Le premier démarrage prend autant de temps qu'avant. Le binaire est 3 pour cent plus gros, et la
compilation de la 0.1.3 est celle mesurée pour sa propre section. Dans le benchmark, le serveur
occupe 2.1 à 2.4 MiB de moins, et au fil des 2,000 préparations il n'a grossi dans aucune des deux
versions.

### Préparations avec quatre clients et sur une machine chargée

Le test ignoré `endurance`, comme dans la section de la 0.1.0 : il modifie encore et encore un
programme de 196 lignes (`abstractions.rs`) et le demande, chaque requête est donc une préparation.
Il a été exécuté trois fois, avec la bibliothèque retirée du cache de pages avant chaque exécution.
« Occupé » signifie qu'un processus par processeur, 32 en tout, exécutait une boucle sans fin
pendant la mesure. Les chiffres de la 0.1.3 sont ceux de sa section.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 78.198 à 78.687 | 85.496 à 94.477 | 103.671 à 105.657 | 849.806 à 914.037 |
| Préparation, un client, machine au repos | 300 | 32.580 à 34.827 | 36.206 à 36.237 | 42.266 à 43.177 | 50.059 à 50.944 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 30.364 à 31.093 | 36.098 à 36.183 | 42.129 à 42.994 | 53.530 à 55.050 |
| Préparation, un client, tous les processeurs occupés | 300 | 54.379 à 67.119 | 102.102 à 104.030 | 113.748 à 114.840 | 124.003 à 132.979 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 53.320 à 54.439 | 102.048 à 102.342 | 114.679 à 115.688 | 131.573 à 137.088 |

Ce que disent les chiffres :

- **Les préparations prennent 9 à 14 pour cent de moins que dans la 0.1.3 :** 36.2 ms avec un
  client contre 40.8 à 41.5 ms, 36.1 à 36.2 ms avec quatre clients contre 41.8 à 42.0 ms, et 102 à
  104 ms sur une machine chargée contre 114 à 116 ms.
- **Un processus d'analyse neuf a besoin de 85 à 94 ms pour sa première préparation de ce
  programme,** contre 87 à 97 ms.
- **La préparation la plus lente sur une machine chargée a pris 137 ms, la plus lente de toutes
  0.91 seconde.** Celle-ci est la première d'une exécution, quand la bibliothèque n'est pas dans le
  cache de pages et est lue depuis le disque.

### Mémoire au fil de 25,005 préparations dans la 0.1.4

Les trois mêmes exécutions de `endurance` ont relevé la taille résidente de chaque processus, et sa
mémoire anonyme dans `/proc/<pid>/smaps_rollup` : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 à 27.8 | 1 | 30.5 | 58.2 à 58.3 | 12.7 |
| 1 | 1 | 31.6 à 31.7 | 1 | 98.7 à 98.8 | 130.4 à 130.5 | 37.4 à 37.5 |
| 1,001 | 1 | 32.2 à 32.3 | 1 | 120.0 à 120.9 | 152.3 à 153.2 | 59.0 à 59.9 |
| 3,001 | 1 | 32.6 | 1 | 120.1 à 121.0 | 152.7 à 153.6 | 59.3 à 60.2 |
| 5,001 | 1 | 32.6 | 1 | 120.1 à 121.0 | 152.7 à 153.6 | 59.4 à 60.2 |
| 4 | 4 | 42.8 à 42.9 | 4 | 98.4 à 99.0 | 437.7 à 438.7 | 139.1 à 139.9 |
| 4,004 | 4 | 45.2 à 45.3 | 4 | 112.4 à 137.8 | 516.5 à 544.0 | 216.4 à 244.3 |
| 12,004 | 4 | 45.2 à 45.9 | 4 | 112.6 à 135.6 | 535.6 à 554.0 | 235.5 à 253.8 |
| 20,004 | 4 | 45.2 à 45.9 | 4 | 116.0 à 139.2 | 544.9 à 563.4 | 245.1 à 263.1 |

Ce que disent les chiffres :

- **Avant la première requête, le serveur et son processus d'analyse occupent ensemble 58 MiB,**
  comme dans la 0.1.3.
- **Avec un client, le serveur occupe 32.6 MiB après 5,001 préparations, contre 36.0 MiB,** et le
  processus d'analyse 120 à 121 MiB contre 121 à 124 MiB.
- **Avec quatre clients, le serveur occupe 45 à 46 MiB, contre 51 à 57 MiB dans la 0.1.3,** et tous
  les processus ensemble 517 à 574 MiB contre 616 à 674 MiB. Comme dans la section de la 0.1.3, ces
  plages couvrent tous les relevés à partir de 4,004 préparations, y compris ceux après 8,004 et
  16,004, que le tableau ne montre pas. Le serveur ne relit plus les fonctions conservées d'une page
  à chaque préparation.

### Mémoire avec 24 pages

La phase `pages`, comme dans la section de la 0.1.0 : un dossier de 24 pages construit à partir de
neuf des programmes de test, chaque page demandée une fois puis modifiée deux fois, avec la mémoire
anonyme du processus d'analyse et du serveur après chaque page. Une exécution par version, à
13:38.

| Après | 0.1.3, serveur | 0.1.4, serveur | 0.1.3, processus d'analyse | 0.1.4, processus d'analyse |
| --- | ---: | ---: | ---: | ---: |
| la première page | 7.1 MiB | 7.1 MiB | 26.8 MiB | 26.8 MiB |
| 24 pages, première préparation de chacune | 76.2 MiB | 76.3 MiB | 125.7 MiB | 114.7 MiB |
| la première modification de chaque page | 84.0 MiB | 82.6 MiB | 132.9 MiB | 133.7 MiB |
| la seconde modification de chaque page | 85.5 MiB | 82.9 MiB | 133.6 MiB | 134.4 MiB |

- **24 pages occupent autant de mémoire dans le serveur qu'avant,** environ 3 MiB pour chacune. La
  première préparation de chaque page envoie toujours toutes les fonctions conservées, et le serveur
  en garde une copie pour chaque page, parce que le processus d'analyse garde séparées les fonctions
  de chaque page. Les modifications qui suivent ajoutent moins : 6.6 MiB pour deux modifications de
  chaque page, contre 9.3 MiB.
- **Partager une seule copie entre les pages d'un processus d'analyse** ferait baisser ces 3 MiB par
  page. Cela figure dans les travaux ouverts.

## 0.1.3

Mesuré le 2026-11-29 entre 20:04 et 20:59 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1 et de la 0.1.2. La
0.1.3 corrige l'interpréteur (voir [`CHANGELOG.md`](CHANGELOG.md)). Ce qui a changé sur le chemin
d'une requête : avant `run`, l'interpréteur appelle ce que le runtime de la bibliothèque appelle pour
noter le thread principal, et après `run` son nettoyage, 439 pas en tout. Une fonction est appelée
avec son cadre aligné pour ses propres valeurs, et un appel par un pointeur compare le nombre de ses
arguments. Ce qui a changé dans la préparation d'une page : chaque appel direct est comparé avec la
fonction qu'il appelle, et 973 fonctions de bibliothèque traduites sont conservées au lieu de 924,
parce que les fonctions qui s'exécutent autour d'une page en font partie.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,254,856 octets |
| Comparé avec | `rusterpret` 0.1.2 tel qu'installé depuis crates.io, 1,213,952 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. `measure.py` lance une exécution quand la charge moyenne de la dernière minute ne dépasse pas 0.9. Les autres processus ont utilisé 0.02 à 0.05 processeur pendant les exécutions |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface` et `endurance`, sur le code qui est publié, sauf
l'unique comparaison des fonctions de bibliothèque conservées sous le premier tableau, qui dit
comment elle a été mesurée, et la première série à la fin. Chaque tableau donne la valeur la plus
basse et la plus haute de trois exécutions, en millisecondes sauf si une colonne indique autre
chose. Les bibliothèques préparées ont été retirées du cache de pages avant chaque exécution du
benchmark et de `endurance`. Les phases `written`, `pages` et `long` n'ont pas été exécutées pour
la 0.1.3 : l'état du cache de pages se trouve dans la section de la 0.1.1, la mémoire avec 24 pages
et au fil de 100,000 préparations dans la section de la 0.1.0.

### Requêtes dans la 0.1.3

| Mesure | Échantillons par exécution | Médiane 0.1.2 | p95 0.1.2 | Médiane 0.1.3 | p95 0.1.3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.599 à 6.740 | 7.265 à 7.744 | 6.589 à 6.656 | 7.124 à 10.048 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 33.520 à 34.345 | 49.916 à 50.994 | 34.589 à 34.883 | 51.127 à 51.900 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.144 à 0.161 | 0.185 à 0.212 | 0.155 à 0.177 | 0.187 à 0.228 |
| Requête après une modification, programme de 7 lignes | 300 | 9.681 à 9.886 | 10.325 à 17.139 | 9.975 à 10.071 | 10.898 à 11.370 |
| Requête après une modification, programme de 59 lignes | 300 | 11.317 à 11.620 | 12.517 à 19.381 | 11.708 à 11.991 | 12.633 à 13.255 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.249 à 10.332 | 14.295 à 17.875 | 10.288 à 10.387 | 11.726 à 15.085 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 40.398 à 40.799 | 45.177 à 47.377 | 41.153 à 41.209 | 46.390 à 47.120 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 28.528 à 28.762 | 30.205 à 30.719 | 29.049 à 29.600 | 30.460 à 31.862 |
| Requête `fib(27)`, interprétée | 30 | 33.358 à 33.444 | 34.673 à 48.406 | 33.186 à 33.834 | 35.062 à 41.851 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.524 à 0.565 | 0.544 à 0.578 | 0.501 à 0.571 | 0.512 à 0.578 |
| Requête arrêtée par la limite de pas | 10 | 511.849 à 515.973 | 520.269 à 532.361 | 519.938 à 525.301 | 525.236 à 539.782 |

Ce que disent les chiffres :

- **L'interpréteur est aussi rapide que dans la 0.1.2.** `fib(27)` prend 33.19 à 33.83 ms contre
  33.36 à 33.44 ms, et le benchmark indique 188.7 à 192.6 millions de pas par seconde pour la 0.1.3
  et 191.0 à 191.4 millions pour la 0.1.2.
- **Une requête après une modification prend 0.1 à 1.1 ms de plus :** 9.98 à 10.07 ms contre 9.68 à
  9.89 ms pour le programme de 7 lignes, 11.71 à 11.99 ms contre 11.32 à 11.62 ms pour 59 lignes,
  41.15 à 41.21 ms contre 40.40 à 40.80 ms pour 196 lignes, et 29.05 à 29.60 ms contre 28.53 à
  28.76 ms pour la page avec un module. Seule la réponse avec un diagnostic prend autant de temps
  qu'avant, 10.29 à 10.39 ms contre 10.25 à 10.33 ms.
- **La cause est le nombre de fonctions de bibliothèque conservées.** Une page préparée les
  transporte toutes du processus d'analyse au serveur, à chaque préparation, et la 0.1.3 en conserve
  973 dès le départ là où la 0.1.2 en conservait 924 : les fonctions qui s'exécutent autour d'une
  page en font 49 de plus. Le fichier qui les contient dans le dossier de cache fait 787,733 octets
  contre 716,455. Une comparaison directe après la série l'a confirmé : un petit client a modifié le
  programme de 7 lignes, seule page d'un serveur, 300 fois par valeur, trois valeurs à la suite,
  deux fois par version, les fichiers de la bibliothèque ayant été lus du début à la fin auparavant.
  Puis la page a été remplacée une fois par le programme de 196 lignes, ce qui fait conserver
  242 fonctions de plus au processus d'analyse, et le programme de 7 lignes a été modifié de
  nouveau. Dans la 0.1.2, une préparation prenait 8.8 à 9.2 ms avant et 9.8 à 10.0 ms après, dans la
  0.1.3 8.9 à 9.5 ms avant et 10.1 à 10.6 ms après. Cela fait 0.7 à 1.2 ms pour 242 fonctions dans
  les deux versions, environ 0.004 ms pour chacune, et 0.2 ms pour les 49 que la 0.1.3 ajoute. Cela
  explique ce que les petites pages prennent en plus. Le programme de 196 lignes et la page avec un
  module prennent 0.3 à 1.1 ms de plus, et pour ce qui dépasse 0.2 ms aucune cause n'a été isolée.
  Envoyer les fonctions conservées une seule fois au lieu de chaque fois est désormais le premier
  point des travaux ouverts.
- **La première requête d'un processus neuf prend 0.2 à 1.4 ms de plus,** 34.59 à 34.88 ms contre
  33.52 à 34.35 ms, pour la même raison.
- **Une requête que la limite de pas arrête prend 520 à 525 ms contre 512 à 516 ms.** Cela fait 1 à
  3 pour cent de plus pour les mêmes 100,000,000 pas, là où `fib(27)` ne montre aucune différence.
  La cause n'a pas été isolée.
- **Une requête inchangée au programme de 7 lignes** prend 0.155 à 0.177 ms contre 0.144 à
  0.161 ms. Les plages se recouvrent. Le tableau des quatre voies, plus bas, mesure la même chose
  avec moins de dispersion.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.2 | Plus basse et plus haute 0.1.2 | Médiane 0.1.3 | Plus basse et plus haute 0.1.3 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 33.8 | 33.0 à 943.7 | 34.6 | 33.6 à 46.6 |
| 0.2 seconde | 26.2 | 24.4 à 39.6 | 26.0 | 25.3 à 28.5 |
| 0.5 seconde | 26.6 | 25.6 à 40.7 | 27.8 | 26.0 à 43.0 |
| 1.0 seconde | 26.3 | 25.4 à 41.7 | 27.0 | 25.0 à 42.2 |

- **Après une pause, la première requête prend 26.0 à 27.8 ms contre 26.2 à 26.6 ms,** entre 0.2 ms
  de moins et 1.2 ms de plus.

### Pages ordinaires dans la 0.1.3

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.2 | Pas par requête, 0.1.3 | Médiane 0.1.2 | Médiane 0.1.3 | p95 0.1.3 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 8 | 447 | 0.136 à 0.140 | 0.149 à 0.191 | 0.185 à 0.228 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,980 | 0.222 à 0.245 | 0.213 à 0.223 | 0.317 à 0.329 | 0.32 à 0.34 |
| `examples/vorgaenge`, page et module | 101 | 9,518 | 9,957 | 0.308 à 0.322 | 0.303 à 0.322 | 0.354 à 0.458 | 0.50 à 0.52 |
| `abstractions.rs` | 196 | 25,233 | 25,672 | 0.359 à 0.408 | 0.372 à 0.377 | 0.612 à 0.621 | 1.31 à 1.38 |
| `shapes.rs` | 169 | 26,086 | 26,525 | 0.359 à 0.392 | 0.348 à 0.395 | 0.400 à 0.562 | 1.66 à 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,693 | 0.433 à 0.480 | 0.480 à 0.488 | 0.527 à 0.593 | 1.80 à 1.91 |
| `system.rs` | 101 | 39,225 à 39,332 | 39,743 à 39,862 | 0.466 à 0.483 | 0.479 à 0.481 | 0.514 à 0.522 | 1.24 à 1.30 |
| `details.rs` | 212 | 82,898 | 83,337 | 0.787 à 0.800 | 0.782 à 0.842 | 0.868 à 0.986 | 4.28 à 4.55 |
| `collections.rs` | 127 | 130,466 | 130,905 | 0.997 à 1.040 | 1.011 à 1.022 | 1.065 à 1.170 | 5.13 à 5.57 |
| `math.rs` | 189 | 392,109 | 392,548 | 3.243 à 3.263 | 3.241 à 3.255 | 3.440 à 4.281 | 25.80 à 26.07 |
| `integers.rs` | 214 | 1,148,522 | 1,148,961 | 8.464 à 8.515 | 8.463 à 8.587 | 9.511 à 9.966 | 77.69 à 88.63 |

Ce que disent les chiffres :

- **Chaque programme exécute 439 pas de plus,** les pas de la bibliothèque avant et après `run`.
  Pour la plus petite page, cela fait 447 pas au lieu de 8.
- **La plus petite page prend 0.149 à 0.191 ms contre 0.136 à 0.140 ms.** Ses trois exécutions ont
  donné 0.149, 0.191 et 0.178 ms. Le tableau suivant donne le prix des 439 pas avec moins de
  dispersion.
- **Dix des onze programmes répondent aussi vite que dans la 0.1.2.** Leurs plages se recouvrent, ou
  se touchent comme celles de `numbers.rs`.

### Le même appel par quatre voies

La phase `interface`, comme dans la section de la 0.1.2 : un serveur avec `--api` et un autre avec
`rusterpret mcp` sur un dossier de deux pages, `examples/calculator.rs` avec 8 lignes et
`abstractions.rs` avec 196 lignes, interrogés par quatre voies par un client en Python.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.298 à 0.350 | 0.365 à 0.402 | 0.649 à 0.915 |
| API HTTP : run | `/small` | 8 | 2000 | 0.377 à 0.378 | 0.392 à 0.395 | 0.646 à 0.746 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.403 à 0.404 | 0.425 à 0.436 | 0.575 à 0.658 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.090 à 0.109 | 0.096 à 0.228 | 0.133 à 0.274 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.546 à 0.548 | 0.591 à 0.596 | 0.945 à 1.152 |
| API HTTP : run | `/large` | 196 | 2000 | 0.574 à 0.576 | 0.596 à 0.598 | 1.173 à 1.217 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.603 à 0.606 | 0.628 à 0.634 | 1.066 à 1.457 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.279 à 0.293 | 0.300 à 0.547 | 0.374 à 0.639 |

La première requête après une modification :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 10.326 à 10.708 | 11.998 à 12.478 | 14.363 à 20.668 |
| API HTTP : write et run | `/small` | 8 | 200 | 10.659 à 10.783 | 12.026 à 13.408 | 23.635 à 26.055 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 10.654 à 10.708 | 11.752 à 12.791 | 14.751 à 16.103 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 9.691 à 10.052 | 11.706 à 12.649 | 24.510 à 40.040 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 41.703 à 41.979 | 48.130 à 50.249 | 55.241 à 59.428 |
| API HTTP : write et run | `/large` | 196 | 200 | 41.830 à 42.117 | 53.665 à 54.784 | 58.252 à 65.006 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 41.776 à 41.931 | 48.416 à 54.497 | 57.762 à 64.813 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 40.736 à 41.818 | 44.452 à 46.685 | 53.456 à 58.950 |

Ce que disent les chiffres :

- **Un appel inchangé prend 0.006 à 0.021 ms de plus que dans la 0.1.2, par chaque voie.** Par l'API
  HTTP, la petite page prend 0.377 à 0.378 ms contre 0.370 à 0.371 ms et la grande 0.574 à 0.576 ms
  contre 0.558 à 0.562 ms. Par MCP sur l'entrée standard, où aucune connexion n'est ouverte, la
  petite page prend 0.090 à 0.109 ms contre 0.084 à 0.102 ms. C'est le prix du début et de la fin du
  runtime autour de chaque page, 2 pour cent d'un appel sur HTTP et 7 pour cent d'un appel sur
  l'entrée standard.
- **Une modification prend jusqu'à 0.8 ms de plus par sept des huit voies,** comme dans le
  benchmark : 10.33 à 10.71 ms contre 10.19 à 10.25 ms pour la petite page telle qu'un navigateur la
  demande, et 41.70 à 41.98 ms contre 41.02 à 41.18 ms pour la grande. La huitième, la grande page
  par MCP sur l'entrée standard, est ressortie plus rapide de 0.5 à 0.6 ms, 40.74 à 41.82 ms contre
  41.32 à 42.32 ms.

### Le premier démarrage et la taille dans la 0.1.3

| Mesure | 0.1.2 | 0.1.3 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.54 à 14.78 s | 13.70 à 14.55 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 1,213,016 octets dans la copie de travail, 1,213,952 octets tel qu'installé | 1,254,856 octets |
| `cargo build --release` depuis un répertoire cible vide | 5.59 s | 5.84 s |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | 716,455 octets | 787,733 octets |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 35.0 à 36.7 MiB | 37.1 à 37.9 MiB |
| Mémoire résidente du serveur après celles-ci | 35.1 à 36.8 MiB | 36.8 à 37.9 MiB |

Le premier démarrage prend autant de temps qu'avant, et la bibliothèque préparée est la même. Le
binaire est 3 pour cent plus gros. Dans le benchmark, le serveur occupe 0.4 à 2.9 MiB de plus avant
les 2,000 préparations, et au fil de celles-ci il n'a pas grossi : de 0.00, -0.18 et -0.17 KiB par
préparation dans les trois exécutions, contre 0.05 à 0.06 KiB dans la 0.1.2. Le temps de compilation
de la 0.1.2 est celui mesuré pour sa propre section.

### Préparations avec quatre clients et sur une machine chargée

Le test ignoré `endurance`, comme dans la section de la 0.1.0 : il modifie encore et encore un
programme de 196 lignes (`abstractions.rs`) et le demande, chaque requête est donc une préparation.
Il a été exécuté trois fois, avec la bibliothèque retirée du cache de pages avant chaque exécution.
« Occupé » signifie qu'un processus par processeur, 32 en tout, exécutait une boucle sans fin
pendant la mesure.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 77.103 à 79.250 | 86.863 à 97.490 | 102.483 à 103.660 | 900.037 à 904.282 |
| Préparation, un client, machine au repos | 300 | 38.445 à 38.994 | 40.845 à 41.540 | 45.941 à 48.175 | 55.341 à 67.197 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 35.337 à 35.758 | 41.818 à 42.002 | 49.718 à 51.504 | 64.212 à 69.248 |
| Préparation, un client, tous les processeurs occupés | 300 | 67.838 à 78.571 | 114.367 à 116.118 | 136.716 à 141.756 | 146.430 à 157.942 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 56.908 à 66.795 | 114.034 à 115.048 | 139.234 à 140.377 | 153.844 à 160.994 |

Ce que disent les chiffres :

- **Les préparations prennent jusqu'à 2 pour cent de plus que dans la 0.1.2 :** 40.8 à 41.5 ms avec
  un client contre 40.8 à 41.2 ms, 41.8 à 42.0 ms avec quatre clients contre 41.3 à 41.6 ms, et 114 à
  116 ms sur une machine chargée contre 112 à 114 ms.
- **Un processus d'analyse neuf a besoin de 87 à 97 ms pour sa première préparation de ce
  programme,** contre 86 à 94 ms.
- **La préparation la plus lente sur une machine chargée a pris 161 ms, la plus lente de toutes
  0.90 seconde.** Celle-ci est la première d'une exécution, quand la bibliothèque n'est pas dans le
  cache de pages et est lue depuis le disque.

### Mémoire au fil de 25,005 préparations dans la 0.1.3

Les trois mêmes exécutions de `endurance` ont relevé la taille résidente de chaque processus, et sa
mémoire anonyme dans `/proc/<pid>/smaps_rollup` : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 | 1 | 30.4 à 30.5 | 58.1 à 58.2 | 12.7 |
| 1 | 1 | 31.6 à 31.7 | 1 | 98.9 | 130.6 | 37.5 à 37.7 |
| 1,001 | 1 | 35.6 à 35.7 | 1 | 123.2 à 124.1 | 158.8 à 159.7 | 65.5 à 66.4 |
| 3,001 | 1 | 36.0 | 1 | 123.0 à 124.2 | 159.0 à 160.2 | 65.6 à 66.8 |
| 5,001 | 1 | 36.0 | 1 | 120.7 à 124.2 | 156.7 à 160.2 | 63.3 à 66.9 |
| 4 | 4 | 42.2 à 42.3 | 4 | 98.6 à 99.1 | 437.1 à 437.7 | 138.6 à 138.9 |
| 4,004 | 4 | 53.4 à 57.1 | 4 | 132.4 à 155.2 | 621.4 à 647.3 | 321.7 à 347.4 |
| 12,004 | 4 | 52.7 à 54.5 | 4 | 132.4 à 155.9 | 623.1 à 648.8 | 323.4 à 348.8 |
| 20,004 | 4 | 55.0 à 56.4 | 4 | 132.4 à 155.9 | 635.4 à 672.3 | 335.3 à 372.3 |

Ce que disent les chiffres :

- **Avant la première requête, le serveur et son processus d'analyse occupent ensemble 58 MiB,**
  comme dans la 0.1.2.
- **Avec un client, le serveur est plus gros de 0.7 MiB,** 35.6 à 36.0 MiB contre 34.9 à 35.3 MiB,
  et le processus d'analyse a 120 à 124 MiB comme avant.
- **Avec quatre clients, le serveur occupe 51 à 57 MiB,** contre 45 à 56 MiB dans la 0.1.2, et tous
  les processus ensemble 616 à 674 MiB contre 574 à 653 MiB. Les deux plages recouvrent celles de la
  0.1.2 et montent 1 et 22 MiB plus haut. Une page préparée est plus grosse des 49 fonctions, et le
  serveur en garde une par page.
- **Pas mesuré pour la 0.1.3 :** la mémoire au fil de 100,000 préparations et avec 24 pages.

### Une première série, et ce qu'elle a montré

Le benchmark avait déjà été exécuté une fois, entre 16:52 et 17:04 le même jour, sur le code tel
qu'il était alors, avec les appels du runtime autour d'une page et sans les corrections ultérieures.
Il a montré tôt les deux coûts de cette version : le temps le plus bas de 5,000 requêtes inchangées
était de 0.132 à 0.135 ms contre 0.127 à 0.128 ms, et une requête après une modification du
programme de 7 lignes prenait 9.99 à 10.04 ms contre 9.76 à 9.78 ms. Après lui, le processus
d'analyse a été modifié pour chercher les fonctions autour d'une page une seule fois au lieu de le
faire à chaque préparation. La série ci-dessus montre que cela n'a pas supprimé le second coût, et
la comparaison sous le premier tableau montre où il se trouve.

## 0.1.2

Mesuré le 2026-11-29 entre 13:20 et 14:09 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.1. La 0.1.2 ajoute
l'interface pour les programmes, un serveur MCP et une API HTTP (voir
[`CHANGELOG.md`](CHANGELOG.md)). L'interpréteur et la préparation d'une page sont ceux de la 0.1.1.
Ce qui a changé sur le chemin d'une requête : le serveur conserve les 2,000 dernières lignes de son
journal, et il lit une requête en deux étapes, l'en-tête et, pour l'interface, le corps.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 1,213,016 octets |
| Comparé avec | `rusterpret` 0.1.1 tel qu'installé depuis crates.io, 934,376 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. `measure.py` lance une exécution quand la charge moyenne de la dernière minute ne dépasse pas 0.9. Relevée un instant plus tard, après le retrait des bibliothèques du cache de pages, elle était de 0.70 à 0.87 au début des six exécutions de la comparaison. Les autres processus ont utilisé 0.03 à 0.06 processeur pendant ces exécutions et 0.02 à 0.03 processeur pendant les autres exécutions |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `interface` et `endurance`, sur le code qui est publié. Chaque
tableau donne la valeur la plus basse et la plus haute de trois exécutions, en millisecondes sauf si
une colonne indique autre chose. Les bibliothèques préparées ont été retirées du cache de pages
avant chaque exécution du benchmark et de `endurance`. Les phases `written` et `pages` n'ont pas
été exécutées pour la 0.1.2, et `long` seulement sur 8,000 préparations, pour la comparaison à la
fin de cette section : l'état du cache de pages se trouve dans la section de la 0.1.1, la mémoire
avec 24 pages et au fil de 100,000 préparations dans la section de la 0.1.0.

### Requêtes dans la 0.1.2

| Mesure | Échantillons par exécution | Médiane 0.1.1 | p95 0.1.1 | Médiane 0.1.2 | p95 0.1.2 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.490 à 6.603 | 7.353 à 9.541 | 6.507 à 6.652 | 7.443 à 10.816 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 33.544 à 34.130 | 46.563 à 50.830 | 33.736 à 34.411 | 35.335 à 51.355 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.131 à 0.154 | 0.161 à 0.198 | 0.139 à 0.180 | 0.169 à 0.234 |
| Requête après une modification, programme de 7 lignes | 300 | 9.787 à 9.882 | 10.659 à 19.618 | 9.433 à 9.911 | 10.816 à 11.837 |
| Requête après une modification, programme de 59 lignes | 300 | 11.501 à 11.593 | 12.008 à 27.747 | 11.367 à 11.563 | 12.208 à 13.136 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.186 à 10.434 | 12.557 à 16.141 | 10.294 à 10.324 | 11.467 à 13.922 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 40.689 à 40.914 | 46.995 à 47.408 | 40.195 à 41.050 | 46.889 à 48.271 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 28.471 à 28.652 | 30.074 à 30.931 | 28.762 à 29.184 | 30.336 à 30.854 |
| Requête `fib(27)`, interprétée | 30 | 32.907 à 33.402 | 34.541 à 38.281 | 33.726 à 33.853 | 34.700 à 43.618 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.554 à 0.601 | 0.564 à 0.617 | 0.574 à 0.597 | 0.582 à 0.603 |
| Requête arrêtée par la limite de pas | 10 | 504.249 à 519.016 | 520.237 à 536.349 | 500.970 à 513.433 | 520.437 à 533.186 |

Ce que disent les chiffres :

- **Une requête prend autant de temps que dans la 0.1.1.** La première requête d'un processus neuf
  prend 33.7 à 34.4 ms contre 33.5 à 34.1 ms, une requête après une modification 9.4 à 9.9 ms pour
  le programme de 7 lignes contre 9.8 à 9.9 ms et 40.2 à 41.1 ms pour le programme de 196 lignes
  contre 40.7 à 40.9 ms. Une requête que la limite de pas arrête prend 501 à 513 ms contre 504 à
  519 ms. Toutes ces plages se recouvrent.
- **Deux lignes se situent au-dessus de la plage de la 0.1.1.** La page avec un module a pris 28.76 à
  29.18 ms contre 28.47 à 28.65 ms, soit 0.4 à 2.5 pour cent de plus, et `fib(27)` 33.73 à 33.85 ms
  contre 32.91 à 33.40 ms, soit 1 à 3 pour cent de plus. L'interpréteur a le même code source, et
  la cause n'a pas été isolée. Le programme est 30 pour cent plus gros, et deux builds d'un même
  code source ont déjà différé d'autant (voir la section de la 0.1.1). Dans la première série de
  cette version, décrite à la fin de cette section, `fib(27)` avait pris 33.3 à 33.8 ms contre 33.1
  à 33.5 ms.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne.

| Pause avant la première requête | Médiane 0.1.1 | Plus basse et plus haute 0.1.1 | Médiane 0.1.2 | Plus basse et plus haute 0.1.2 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 33.4 | 32.3 à 877.8 | 33.2 | 31.8 à 49.5 |
| 0.2 seconde | 25.5 | 24.6 à 39.9 | 25.2 | 24.8 à 41.7 |
| 0.5 seconde | 25.5 | 24.8 à 28.0 | 26.0 | 24.2 à 39.2 |
| 1.0 seconde | 26.0 | 24.9 à 26.8 | 25.8 | 24.8 à 27.4 |

- **Après une pause, la première requête prend autant de temps que dans la 0.1.1,** 25.2 à 26.0 ms
  contre 25.5 à 26.0 ms.

### Pages ordinaires dans la 0.1.2

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.1 | Pas par requête, 0.1.2 | Médiane 0.1.1 | Médiane 0.1.2 | p95 0.1.2 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 8 | 8 | 0.129 à 0.176 | 0.146 à 0.162 | 0.189 à 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.197 à 0.201 | 0.209 à 0.250 | 0.239 à 0.310 | 0.32 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,518 | 9,518 | 0.288 à 0.324 | 0.313 à 0.315 | 0.488 à 0.515 | 0.48 à 0.53 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.361 à 0.398 | 0.364 à 0.401 | 0.441 à 0.612 | 1.30 à 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.342 à 0.383 | 0.357 à 0.384 | 0.436 à 0.597 | 1.61 à 1.68 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 à 0.473 | 0.428 à 0.447 | 0.481 à 0.730 | 1.83 à 1.89 |
| `system.rs` | 101 | 39,225 à 39,488 | 39,338 à 39,488 | 0.452 à 0.500 | 0.464 à 0.508 | 0.537 à 0.542 | 1.28 à 1.34 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.762 à 0.812 | 0.772 à 0.822 | 0.901 à 0.943 | 4.40 à 4.66 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.992 à 1.021 | 0.994 à 1.038 | 1.082 à 1.129 | 5.22 à 5.45 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.119 à 3.141 | 3.168 à 3.317 | 3.971 à 4.345 | 24.29 à 25.00 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.396 à 8.831 | 8.402 à 8.758 | 9.503 à 9.885 | 77.20 à 85.13 |

Ce que disent les chiffres :

- **Chaque programme exécute les mêmes pas que dans la 0.1.1.** `system.rs` remplit une `HashMap`,
  dont les hachages partent d'octets aléatoires, son nombre de pas diffère donc d'une requête à
  l'autre dans les deux versions.
- **Neuf des onze programmes répondent aussi vite que dans la 0.1.1.** Leurs plages se recouvrent.
- **Deux se situent au-dessus :** `waiting.rs` avec 0.209 à 0.250 ms contre 0.197 à 0.201 ms, et
  `math.rs` avec 3.17 à 3.32 ms contre 3.12 à 3.14 ms. Dans la première série de cette version,
  quatre autres programmes s'étaient situés au-dessus, de 0.065 ms au plus, et pas ces deux-là, des
  écarts de cette taille ne sont donc pas une propriété de la version. Le chemin d'une requête
  s'est bien allongé, par la conservation de chaque ligne du journal et par la lecture d'une requête
  en deux étapes, mais pas d'une quantité que ces exécutions puissent montrer.

### Le même appel par quatre voies

La phase `interface` lance un serveur avec `--api` et un autre avec `rusterpret mcp` sur un dossier
de deux pages, `examples/calculator.rs` avec 8 lignes et `abstractions.rs` avec 196 lignes, et
demande chaque page par quatre voies : comme le fait un navigateur, par l'API HTTP, par MCP sur HTTP
et par MCP sur l'entrée standard. Le client est en Python, avec `http.client`. Sur HTTP, il ouvre
une nouvelle connexion pour chaque requête, parce que Rusterpret ferme la connexion après chaque
réponse. Sur l'entrée standard, il écrit une ligne et en lit une. Les temps de l'API et de MCP
comprennent l'écriture et la lecture du JSON dans le client.

Une page inchangée :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : GET | `/small` | 8 | 2000 | 0.289 à 0.343 | 0.357 à 0.379 | 0.671 à 0.803 |
| API HTTP : run | `/small` | 8 | 2000 | 0.370 à 0.371 | 0.385 à 0.387 | 0.558 à 0.617 |
| MCP sur HTTP : run | `/small` | 8 | 2000 | 0.397 à 0.398 | 0.417 à 0.425 | 0.569 à 0.749 |
| MCP sur l'entrée standard : run | `/small` | 8 | 2000 | 0.084 à 0.102 | 0.091 à 0.197 | 0.124 à 0.273 |
| Navigateur : GET | `/large` | 196 | 2000 | 0.535 | 0.558 à 0.569 | 0.962 à 1.131 |
| API HTTP : run | `/large` | 196 | 2000 | 0.558 à 0.562 | 0.583 à 0.587 | 1.075 à 1.157 |
| MCP sur HTTP : run | `/large` | 196 | 2000 | 0.590 à 0.592 | 0.620 à 0.623 | 1.126 à 1.304 |
| MCP sur l'entrée standard : run | `/large` | 196 | 2000 | 0.258 à 0.284 | 0.294 à 0.518 | 0.344 à 0.626 |

La première requête après une modification. À la main, c'est « enregistrer le fichier, puis
demander ». Par l'interface, ce sont deux appels, `write` et `run`, et le temps est celui des deux :

| Voie | Page | Lignes | Appels par exécution | Médiane | p95 | Plus haute |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navigateur : enregistrer et GET | `/small` | 8 | 200 | 10.192 à 10.245 | 11.966 à 12.975 | 14.444 à 38.070 |
| API HTTP : write et run | `/small` | 8 | 200 | 10.476 à 10.527 | 11.823 à 11.972 | 14.096 à 29.398 |
| MCP sur HTTP : write et run | `/small` | 8 | 200 | 10.446 à 10.665 | 11.491 à 13.163 | 14.253 à 157.888 |
| MCP sur l'entrée standard : write et run | `/small` | 8 | 200 | 9.320 à 9.489 | 11.538 à 11.967 | 13.064 à 50.224 |
| Navigateur : enregistrer et GET | `/large` | 196 | 200 | 41.021 à 41.177 | 46.993 à 47.501 | 56.339 à 59.198 |
| API HTTP : write et run | `/large` | 196 | 200 | 41.251 à 41.780 | 47.261 à 49.043 | 56.042 à 58.826 |
| MCP sur HTTP : write et run | `/large` | 196 | 200 | 41.282 à 41.826 | 48.879 à 52.078 | 55.709 à 62.469 |
| MCP sur l'entrée standard : write et run | `/large` | 196 | 200 | 41.323 à 42.323 | 45.237 à 46.222 | 55.628 à 63.575 |

Ce que disent les chiffres :

- **Par l'API HTTP, un appel prend 0.02 à 0.08 ms de plus que la requête d'un navigateur, par MCP
  sur HTTP 0.05 à 0.11 ms de plus.** La réponse est enveloppée dans du JSON, et deux fois pour MCP,
  comme contenu structuré et comme texte.
- **MCP sur l'entrée standard est la voie la plus rapide :** 0.08 à 0.10 ms pour la petite page et
  0.26 à 0.28 ms pour la grande, parce qu'aucune connexion n'est ouverte.
- **Une modification coûte à peu près la même chose par chaque voie.** Pour la grande page, les
  quatre voies prennent 41.0 à 42.3 ms. Pour la petite page, les trois voies sur HTTP prennent 10.2
  à 10.7 ms et l'entrée standard 9.3 à 9.5 ms, soit 0.7 à 1.3 ms de moins. C'est la préparation qui
  prend le temps, et c'est la même préparation.
- **Ces temps comprennent le client, qui est ici en Python.** Le client du benchmark, écrit en Rust,
  a besoin de 0.14 à 0.18 ms pour une requête à une petite page préparée (premier tableau), là où
  celui-ci a besoin de 0.29 à 0.34 ms.

### Le premier démarrage et la taille dans la 0.1.2

| Mesure | 0.1.1 | 0.1.2 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 13.96 à 14.81 s | 14.13 à 14.63 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Binaire release | 934,160 octets dans la copie de travail, 934,376 octets tel qu'installé | 1,213,016 octets |
| `cargo build --release` depuis un répertoire cible vide | 3.91 s | 5.59 s |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 34.3 à 34.5 MiB | 35.1 à 36.7 MiB |
| Mémoire résidente du serveur après celles-ci | 34.4 à 34.6 MiB | 35.2 à 36.8 MiB |

Le premier démarrage prend autant de temps qu'avant. Le binaire est 30 pour cent plus gros et sa
compilation prend 1.7 seconde de plus : l'interface représente environ 2,800 lignes du programme,
avec les descriptions et les schémas des opérations sous forme de texte. Dans le benchmark, le
serveur occupe 0.6 à 2.4 MiB de plus. Au fil des 2,000 préparations, il a grossi de 0.05 à 0.06 KiB
par préparation dans les deux versions. Le temps de compilation de la 0.1.1 est celui mesuré pour sa
propre section.

### Préparations avec quatre clients et sur une machine chargée

Le test ignoré `endurance`, comme dans la section de la 0.1.0 : il modifie encore et encore un
programme de 196 lignes (`abstractions.rs`) et le demande, chaque requête est donc une préparation.
Il a été exécuté trois fois, entre 13:39 et 14:09, avec la bibliothèque retirée du cache de pages
avant chaque exécution. « Occupé » signifie qu'un processus par processeur, 32 en tout, exécutait
une boucle sans fin pendant la mesure.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 76.802 à 78.192 | 85.659 à 93.947 | 99.675 à 104.302 | 882.123 à 904.586 |
| Préparation, un client, machine au repos | 300 | 38.533 à 39.358 | 40.820 à 41.156 | 46.663 à 47.932 | 58.672 à 63.471 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 34.539 à 35.541 | 41.341 à 41.625 | 50.103 à 51.128 | 61.651 à 67.826 |
| Préparation, un client, tous les processeurs occupés | 300 | 70.262 à 79.358 | 112.617 à 114.330 | 134.920 à 138.472 | 142.276 à 147.643 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 60.421 à 64.624 | 112.392 à 113.780 | 136.225 à 138.349 | 152.062 à 155.881 |

Ce que disent les chiffres :

- **Les préparations prennent autant de temps que dans la 0.1.1 :** 40.8 à 41.2 ms avec un client
  contre 40.8 à 41.6 ms, 41.3 à 41.6 ms avec quatre clients contre 41.6 à 41.8 ms, et 112 à 114 ms
  sur une machine chargée contre 113 à 116 ms.
- **Un processus d'analyse neuf a besoin de 86 à 94 ms pour sa première préparation de ce
  programme,** comme dans la 0.1.1.
- **La préparation la plus lente sur une machine chargée a pris 156 ms, la plus lente de toutes
  0.90 seconde.** Celle-ci est la première d'une exécution, quand la bibliothèque n'est pas dans le
  cache de pages et est lue depuis le disque. La limite d'une analyse, 30 secondes, représente
  33 fois cette durée.

### Mémoire au fil de 25,005 préparations dans la 0.1.2

Les trois mêmes exécutions de `endurance` ont relevé la taille résidente de chaque processus, et sa
mémoire anonyme dans `/proc/<pid>/smaps_rollup` : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 à 27.8 | 1 | 30.0 à 30.1 | 57.7 à 57.9 | 12.4 |
| 1 | 1 | 31.3 à 31.4 | 1 | 98.3 à 98.4 | 129.7 | 36.8 à 36.9 |
| 1,001 | 1 | 34.9 à 35.0 | 1 | 123.0 à 123.2 | 158.0 à 158.2 | 64.8 à 65.0 |
| 3,001 | 1 | 35.3 | 1 | 123.1 à 123.3 | 158.5 à 158.6 | 65.2 à 65.4 |
| 5,001 | 1 | 35.3 | 1 | 123.2 à 123.8 | 158.5 à 159.0 | 65.3 à 65.8 |
| 4 | 4 | 40.3 à 41.1 | 4 | 98.0 à 98.5 | 433.0 à 434.8 | 135.2 à 136.2 |
| 4,004 | 4 | 44.8 à 55.1 | 4 | 131.1 à 153.0 | 573.9 à 630.2 | 274.5 à 331.1 |
| 12,004 | 4 | 48.9 à 52.6 | 4 | 131.7 à 153.3 | 619.5 à 641.5 | 319.6 à 342.1 |
| 20,004 | 4 | 48.0 à 54.3 | 4 | 132.9 à 153.4 | 637.8 à 652.5 | 337.8 à 353.1 |

Ce que disent les chiffres :

- **La mémoire est celle de la 0.1.1.** Avant la première requête, le serveur et son processus
  d'analyse occupent ensemble 58 MiB. Avec quatre clients, tous les processus ensemble occupaient
  574 à 653 MiB, contre 592 à 644 MiB dans la 0.1.1, et le serveur 45 à 56 MiB contre 46 à 54 MiB.
  Ce sont la valeur la plus basse et la plus haute des cinq relevés de chaque exécution, dont le
  tableau montre trois.
- **Avec un client, le serveur est plus gros de 0.4 à 0.8 MiB dans `endurance` :** 34.9 à 35.3 MiB
  contre 34.5 MiB. Le tampon circulaire du journal, qui contient 512 KiB au plus, en est une partie.
- **Le processus d'analyse est resté à une seule taille dans ces exécutions,** 123.0 à 123.8 MiB à
  chaque relevé avec un client, là où les exécutions de la 0.1.1 avaient montré environ 122 ou
  environ 140 MiB. La 0.1.2 ne change rien à ce qu'un processus d'analyse conserve, cela en dit donc
  plus sur les exécutions que sur la version.
- **Pas mesuré pour la 0.1.2 :** la mémoire au fil de 100,000 préparations et avec 24 pages.

### Une première série, et ce qu'elle a trouvé

Les mêmes phases avaient déjà été exécutées une fois, entre 11:52 et 12:48 le même jour, sur le
code tel qu'il était alors. La mémoire du serveur avec quatre clients ne correspondait pas à celle
de la 0.1.1 :

| Mesure | 0.1.1 | 0.1.2, première série | 0.1.2 telle que publiée |
| --- | ---: | ---: | ---: |
| Serveur avec quatre clients, relevés de `endurance` à partir de 4,004 préparations, MiB | 46.1 à 53.9 | 75.2 à 79.6 | 44.8 à 56.0 |
| Serveur après 4,000 et 8,000 préparations avec quatre clients, une courte exécution de la phase `long`, MiB | 48.6 à 53.5 | 81.1 | 48.9 à 51.5 |
| La même chose avec la conservation des lignes du journal désactivée, MiB | | 47.0 | |

Le serveur de cette première forme conservait chaque ligne de son journal comme une allocation à
part, faite dans le thread de la requête. Une fois cette conservation désactivée, le serveur
occupait 47.0 MiB, soit ce qu'occupe la 0.1.1 dans `endurance`, ces lignes étaient donc la
cause. Le journal a été déplacé dans un tampon circulaire alloué une seule fois (voir
[`CHANGELOG.md`](CHANGELOG.md)), et chaque phase a été mesurée de nouveau. Chaque chiffre de cette
section qui n'est pas présenté comme un chiffre de la première série vient de la seconde.

## 0.1.1

Mesuré le 2026-11-29 entre 06:57 et 07:54 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.1.0. La 0.1.1 conserve
dans le dossier de cache les fonctions de bibliothèque d'une panique, qu'un processus d'analyse
traduisait à chaque démarrage (voir [`CHANGELOG.md`](CHANGELOG.md)). L'interpréteur est celui de la
0.1.0.

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 934,160 octets |
| Comparé avec | `rusterpret` 0.1.0 tel qu'installé depuis crates.io, 902,496 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. `measure.py` lance une exécution quand la charge moyenne de la dernière minute ne dépasse pas 0.9. Relevée un instant plus tard, après le retrait des bibliothèques du cache de pages, elle était de 0.13 à 0.92 au début des six exécutions de la comparaison. Les autres processus ont utilisé 0.03 à 0.05 processeur pendant ces exécutions et 0.03 à 0.08 processeur pendant les autres exécutions |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Tout ce que contient cette section a été mesuré avec `measure.py` du dépôt, avec les phases
`benchmarks`, `pause`, `starts`, `written` et `endurance`, sur le code qui est publié. Chaque
tableau donne la valeur la plus basse et la plus haute de trois exécutions, en millisecondes sauf si
une colonne indique autre chose. Les bibliothèques préparées ont été retirées du cache de pages
avant chaque exécution, sauf là où il est dit « écrite ». Les phases `pages` et `long` n'ont pas été
exécutées pour la 0.1.1 : ce qu'elles mesurent, la mémoire avec 24 pages et au fil de
100,000 préparations, se trouve dans la section de la 0.1.0.

### Requêtes dans la 0.1.1

| Mesure | Échantillons par exécution | Médiane 0.1.0 | p95 0.1.0 | Médiane 0.1.1 | p95 0.1.1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.455 à 6.709 | 6.928 à 8.810 | 6.381 à 6.622 | 7.479 à 9.788 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 114.529 à 115.512 | 129.948 à 135.918 | 33.469 à 33.782 | 47.513 à 50.722 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.143 à 0.170 | 0.181 à 0.215 | 0.132 à 0.154 | 0.168 à 0.199 |
| Requête après une modification, programme de 7 lignes | 300 | 9.833 à 9.926 | 10.827 à 11.892 | 9.772 à 9.865 | 10.387 à 11.252 |
| Requête après une modification, programme de 59 lignes | 300 | 11.505 à 11.734 | 12.579 à 13.219 | 11.507 à 11.618 | 12.291 à 15.305 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.223 à 10.459 | 10.954 à 14.203 | 10.215 à 10.305 | 15.347 à 15.651 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 40.803 à 41.783 | 46.902 à 50.051 | 40.798 à 41.252 | 47.137 à 48.004 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 29.801 à 29.963 | 31.607 à 32.523 | 28.690 à 29.092 | 30.421 à 31.277 |
| Requête `fib(27)`, interprétée | 30 | 32.979 à 33.423 | 34.077 à 34.785 | 33.349 à 33.490 | 34.596 à 36.365 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.568 à 0.628 | 0.573 à 0.632 | 0.566 à 0.628 | 0.576 à 0.634 |
| Requête arrêtée par la limite de pas | 10 | 509.149 à 521.256 | 520.632 à 530.378 | 513.234 à 517.875 | 526.030 à 528.806 |

Ce que disent les chiffres :

- **La première requête d'un processus neuf prend 33.5 à 33.8 ms au lieu de 114.5 à 115.5 ms.**
  C'est de nouveau le temps de la 0.0.3, qui était de 34.3 à 35.1 ms dans la comparaison de la
  0.1.0. Le processus d'analyse lit les fonctions de bibliothèque d'une panique dans le dossier de
  cache au lieu de les traduire.
- **Une requête après une modification prend autant de temps que dans la 0.1.0.** Les plages se
  recouvrent pour le programme de 7 lignes, le programme de 59 lignes, l'erreur de type et le
  programme de 196 lignes. La page avec un module est ressortie plus rapide de 0.7 à 1.3 ms. Rien de
  connu dans la 0.1.1 ne l'explique, et ce n'est pas revendiqué comme un gain. Le 95e centile de
  l'erreur de type est de 15.3 à 15.7 ms contre 11.0 à 14.2 ms. Pour la 0.1.0 seule, cette valeur
  était de 11.0 à 18.2 ms dans sa propre comparaison, cette ligne varie donc plus que les deux
  versions ne diffèrent.
- **`fib(27)` prend autant de temps que dans la 0.1.0,** 33.3 à 33.5 ms contre 33.0 à 33.4 ms, et il
  en va de même d'une requête que la limite de pas arrête.

La première requête, envoyée un moment après l'affichage de l'adresse, mesurée par la phase
`pause` : 15 démarrages du serveur avec `examples/calculator.rs` par ligne, les deux bibliothèques
dans l'état « retirée » de la section de la 0.1.0.

| Pause avant la première requête | Médiane 0.1.0 | Plus basse et plus haute 0.1.0 | Médiane 0.1.1 | Plus basse et plus haute 0.1.1 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 115.7 | 108.4 à 961.1 | 34.4 | 32.8 à 58.5 |
| 0.2 seconde | 22.1 | 20.0 à 29.1 | 25.9 | 24.5 à 27.3 |
| 0.5 seconde | 24.4 | 23.4 à 34.0 | 26.0 | 25.4 à 28.0 |
| 1.0 seconde | 24.1 | 21.8 à 35.8 | 26.7 | 25.4 à 29.1 |

- **Envoyée aussitôt, la première requête est plus rapide de 81 ms. Après une pause, elle est plus
  lente de 1.6 à 3.8 ms.** Dans la 0.1.0, la traduction au démarrage était aussi le premier travail
  du compilateur dans le processus d'analyse, et une requête qui arrivait plus tard trouvait le
  compilateur déjà chaud. Dans la 0.1.1, la première requête est le premier travail du compilateur.
  Seule la première préparation d'un processus d'analyse est concernée.

### Pages ordinaires dans la 0.1.1

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.1.0 | Pas par requête, 0.1.1 | Médiane 0.1.0 | Médiane 0.1.1 | p95 0.1.1 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 8 | 8 | 0.129 à 0.144 | 0.131 à 0.178 | 0.146 à 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.198 à 0.236 | 0.202 à 0.225 | 0.230 à 0.290 | 0.33 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,518 | 9,518 | 0.299 à 0.308 | 0.304 à 0.344 | 0.369 à 0.485 | 0.51 à 0.54 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.353 à 0.420 | 0.355 à 0.358 | 0.408 à 0.590 | 1.28 à 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.338 à 0.349 | 0.346 à 0.352 | 0.404 à 0.571 | 1.60 à 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 à 0.425 | 0.427 à 0.456 | 0.476 à 0.556 | 1.83 à 1.90 |
| `system.rs` | 101 | 39,379 à 39,486 | 39,462 à 39,488 | 0.451 à 0.458 | 0.450 à 0.461 | 0.512 à 0.540 | 1.24 à 1.32 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.769 à 0.802 | 0.775 à 0.795 | 0.912 à 0.946 | 4.31 à 4.54 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.978 à 0.982 | 0.983 à 0.989 | 1.025 à 1.078 | 4.93 à 5.27 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.100 à 3.170 | 3.181 à 3.466 | 4.109 à 4.555 | 24.40 à 26.72 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.348 à 8.431 | 8.508 à 9.162 | 9.842 à 10.406 | 79.42 à 83.74 |

Ce que disent les chiffres :

- **Chaque programme exécute les mêmes pas que dans la 0.1.0.** `system.rs` remplit une `HashMap`,
  dont les hachages partent d'octets aléatoires, son nombre de pas diffère donc d'une requête à
  l'autre dans les deux versions.
- **Neuf des onze programmes répondent aussi vite que dans la 0.1.0.** Leurs plages se recouvrent ou
  sont distantes d'au plus 0.002 ms.
- **Les deux programmes qui calculent le plus sont ressortis plus lents.** `integers.rs` a pris
  8.508 à 9.162 ms contre 8.348 à 8.431 ms, et `math.rs` 3.181 à 3.466 ms contre 3.100 à 3.170 ms.
  Dans deux des trois exécutions, chacun se situe 0.3 à 2.7 pour cent au-dessus de la 0.1.0, dans la
  troisième exécution 8.7 à 11.8 pour cent. L'interpréteur a le même code source dans les deux
  versions. Ce qui est comparé, ce sont deux builds de `rusterpret`, la 0.1.0 installée et le build
  de la 0.1.1 dans la copie de travail, et des builds du même code source ont déjà différé : dans
  la comparaison de la 0.1.0, le build de la 0.1.0 dans la copie de travail a pris 8.452 à 8.633 ms
  pour `integers.rs` et 3.200 à 3.235 ms pour `math.rs`. Les deux exécutions ordinaires de la 0.1.1
  ont pris autant ou moins. La troisième exécution, qui n'était pas la même pour `integers.rs` et
  pour `math.rs`, n'est pas expliquée.

### Le premier démarrage, la taille et une bibliothèque écrite

| Mesure | 0.1.0 | 0.1.1 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.23 à 14.73 s | 14.15 à 14.62 s |
| Bibliothèque standard préparée dans le dossier de cache | 104,683,038 octets | 104,683,038 octets |
| Fichier des fonctions de bibliothèque traduites dans le dossier de cache | aucun | 716,455 octets |
| Binaire release | 902,376 octets dans la copie de travail, 902,496 octets tel qu'installé | 934,160 octets |
| `cargo build --release` depuis un répertoire cible vide | 3.89 s | 3.91 s |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 34.3 à 35.4 MiB | 34.3 à 35.3 MiB |
| Mémoire résidente du serveur après celles-ci | 34.4 à 35.5 MiB | 34.4 à 35.4 MiB |

Le premier démarrage prend autant de temps qu'avant. Le binaire est 3.5 pour cent plus gros, et le
dossier de cache contient un fichier de plus, de 0.7 MB, que le premier processus d'analyse écrit
après l'affichage de l'adresse. Au fil des 2,000 préparations, le serveur a grossi de 0.05 à
0.06 KiB par préparation dans les deux versions. Le temps de compilation de la 0.1.0 est celui
mesuré pour sa propre section, et sa mémoire est celle des trois exécutions faites ici sur la 0.1.0
installée.

Le même benchmark avec la bibliothèque de la 0.1.1 écrite de nouveau avant chaque exécution, ce qui
est l'état « écrite » de la section de la 0.1.0, face à l'état « retirée » des tableaux ci-dessus :

| Mesure | Échantillons par exécution | Médiane, retirée | p95, retirée | Médiane, écrite | p95, écrite |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.381 à 6.622 | 7.479 à 9.788 | 6.404 à 6.472 | 9.443 à 9.975 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 33.469 à 33.782 | 47.513 à 50.722 | 31.763 à 32.523 | 45.922 à 46.644 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.132 à 0.154 | 0.168 à 0.199 | 0.129 à 0.174 | 0.163 à 0.207 |
| Requête après une modification, programme de 7 lignes | 300 | 9.772 à 9.865 | 10.387 à 11.252 | 8.596 à 9.122 | 10.712 à 11.056 |
| Requête après une modification, programme de 59 lignes | 300 | 11.507 à 11.618 | 12.291 à 15.305 | 10.602 à 10.885 | 11.336 à 11.806 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.215 à 10.305 | 15.347 à 15.651 | 8.627 à 8.754 | 9.521 à 10.345 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 40.798 à 41.252 | 47.137 à 48.004 | 37.975 à 38.299 | 43.230 à 44.674 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 28.690 à 29.092 | 30.421 à 31.277 | 26.425 à 26.561 | 28.447 à 30.083 |
| Requête `fib(27)`, interprétée | 30 | 33.349 à 33.490 | 34.596 à 36.365 | 32.963 à 33.426 | 34.529 à 43.845 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.566 à 0.628 | 0.576 à 0.634 | 0.575 à 0.605 | 0.586 à 0.613 |
| Requête arrêtée par la limite de pas | 10 | 513.234 à 517.875 | 526.030 à 528.806 | 505.621 à 515.513 | 528.263 à 538.261 |

- **Le cache de pages décide toujours de 0.6 à 3.3 ms d'une préparation,** comme l'a constaté la
  section de la 0.1.0. Avec une bibliothèque fraîchement écrite, une requête après une modification
  prend 8.6 à 9.1 ms pour le programme de 7 lignes au lieu de 9.8 à 9.9 ms, et 38.0 à 38.3 ms pour
  le programme de 196 lignes au lieu de 40.8 à 41.3 ms. Les tableaux ci-dessus montrent l'état le
  plus lent pour les deux versions.

### Préparations avec quatre clients et sur une machine chargée

Le test ignoré `endurance`, comme dans la section de la 0.1.0 : il modifie encore et encore un
programme de 196 lignes (`abstractions.rs`) et le demande, chaque requête est donc une préparation.
Il a été exécuté trois fois, entre 07:24 et 07:54, avec la bibliothèque retirée du cache de pages
avant chaque exécution. « Occupé » signifie qu'un processus par processeur, 32 en tout, exécutait
une boucle sans fin pendant la mesure.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 75.498 à 78.939 | 85.620 à 94.458 | 102.509 à 106.378 | 951.939 à 998.948 |
| Préparation, un client, machine au repos | 300 | 37.831 à 39.077 | 40.772 à 41.558 | 47.095 à 49.318 | 56.903 à 69.641 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 35.999 à 36.130 | 41.642 à 41.761 | 49.374 à 51.861 | 66.937 à 72.508 |
| Préparation, un client, tous les processeurs occupés | 300 | 66.355 à 81.839 | 113.171 à 115.549 | 136.839 à 139.486 | 142.882 à 159.965 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 52.444 à 76.778 | 113.504 à 114.451 | 132.790 à 137.693 | 154.865 à 157.531 |

Ce que disent les chiffres :

- **Un processus d'analyse neuf a besoin de 86 à 94 ms pour sa première préparation de ce programme,
  au lieu de 156 à 158 ms.** Il ne commence plus par traduire les fonctions de bibliothèque d'une
  panique. Chacune des préparations suivantes prend 41 à 42 ms, comme dans la 0.1.0.
- **Quatre clients ne se ralentissent pas mutuellement.** Chacun a son propre processus d'analyse, et
  la médiane est de 41.6 à 41.8 ms contre 40.8 à 41.6 ms avec un seul client.
- **Sur une machine chargée, une préparation prend 2.7 à 2.8 fois plus de temps,** 113 à 116 ms, et
  la plus lente des 4,500 a pris 160 ms.
- **La préparation la plus lente de toutes a pris 1.00 seconde.** C'est la première d'une exécution,
  quand la bibliothèque n'est pas dans le cache de pages et est lue depuis le disque. La limite
  d'une analyse, 30 secondes, représente 30 fois cette durée.

### Mémoire au fil de 25,005 préparations

Les trois mêmes exécutions de `endurance` ont relevé la taille résidente de chaque processus, et sa
mémoire anonyme dans `/proc/<pid>/smaps_rollup` : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.4 à 27.5 | 1 | 29.9 à 30.0 | 57.3 à 57.5 | 12.4 |
| 1 | 1 | 31.1 | 1 | 98.1 à 98.2 | 129.2 à 129.3 | 36.8 |
| 1,001 | 1 | 34.5 | 1 | 122.6 à 142.0 | 157.1 à 176.6 | 64.3 à 83.7 |
| 3,001 | 1 | 34.5 | 1 | 121.7 à 142.0 | 156.2 à 176.5 | 63.5 à 83.7 |
| 5,001 | 1 | 34.5 | 1 | 122.7 à 141.5 | 157.2 à 176.0 | 64.4 à 83.1 |
| 4 | 4 | 40.8 à 40.9 | 4 | 98.0 à 98.4 | 433.5 à 433.6 | 135.9 à 136.1 |
| 4,004 | 4 | 46.1 à 53.0 | 4 | 129.3 à 153.5 | 592.3 à 615.7 | 293.4 à 317.2 |
| 12,004 | 4 | 48.2 à 53.9 | 4 | 129.4 à 153.0 | 611.6 à 637.4 | 312.4 à 338.4 |
| 20,004 | 4 | 48.4 à 52.4 | 4 | 131.4 à 153.5 | 618.4 à 643.9 | 319.9 à 344.7 |

Ce que disent les chiffres :

- **Un processus d'analyse qui n'a encore préparé aucune page occupe 30 MiB au lieu de 123 à
  124 MiB.** Il a lu les fonctions de bibliothèque d'une panique dans un fichier et n'a pas encore
  fait tourner le compilateur. Le serveur et ce processus occupent ensemble 57 MiB avant la première
  requête, au lieu de 151 à 152 MiB.
- **Une page, modifiée 5,000 fois, ne coûte pas de mémoire.** Après les mille premières préparations,
  le serveur reste à 34.5 MiB. Son processus d'analyse ne grossit pas non plus, mais il ne reste
  plus à une seule taille : aux cinq relevés de chaque exécution, dont le tableau montre trois, il
  avait 121.4 à 142.0 MiB, soit environ 122 MiB, soit environ 140 MiB, et les deux dans l'une des
  exécutions. Dans la 0.1.0, il était resté à 126.3 à 126.5 MiB. Pourquoi il a désormais deux
  tailles n'a pas été recherché.
- **Avec quatre clients, tous les processus ensemble occupaient 592 à 644 MiB,** contre 587 à
  658 MiB dans la 0.1.0, et chaque processus d'analyse 129 à 154 MiB.
- **Pas mesuré pour la 0.1.1 :** la mémoire au fil de 100,000 préparations et avec 24 pages. La 0.1.1
  ne change pas ce que le serveur ou un processus d'analyse conserve entre les préparations.

## 0.1.0

Mesuré le 2026-11-29 entre 00:27 et 02:03 sur la machine Linux décrite sous 0.0.3, avec la même
toolchain et après le même démarrage de la machine que les mesures de la 0.0.3. La 0.1.0 déroule la
pile après une panique, conserve les fonctions de bibliothèque traduites entre les préparations et
limite la durée d'une analyse (voir [`CHANGELOG.md`](CHANGELOG.md)).

| Environnement | Valeur |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire |
| Système | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marche depuis le redémarrage du 2026-11-28 à 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilation | profil `release` avec les réglages par défaut de cargo, binaire de 902,376 octets |
| Comparé avec | `rusterpret` 0.0.3 tel qu'installé depuis crates.io, 758,008 octets |
| Limites | 100,000,000 pas, 1,000 appels imbriqués, une pile de 4 MiB et un tas de 64 MiB par requête |
| Charge | au repos. La charge moyenne de la dernière minute était de 0.83 à 0.88 au début des six exécutions de la comparaison et de 1.05 à 1.23 à leur fin, ce qui est le benchmark lui-même. Les autres processus ont utilisé 0.03 à 0.04 processeur pendant les exécutions |
| Fréquence du processeur | gouverneur `schedutil` avec `acpi-cpufreq` : le processeur abaisse sa fréquence quand il n'a rien à faire |

Chaque tableau donne la valeur la plus basse et la plus haute de trois exécutions, en millisecondes
sauf si une colonne indique autre chose.

### Comment la 0.1.0 a été comparée

Le même benchmark, celui de la copie de travail de la 0.1.0, a été exécuté en alternance sur la 0.0.3
installée et sur le nouveau build : 0.0.3, 0.1.0, 0.0.3, 0.1.0, 0.0.3, 0.1.0. Avec
`RUSTERPRET_BINARY=<program>`, les tests lancent ce programme au lieu de celui que cargo a compilé.
Un script lançait chaque exécution, et il faisait trois choses que les mesures antérieures ne
faisaient pas :

- Il attendait que la charge moyenne de la dernière minute soit inférieure à 0.9.
- Il retirait du cache de pages les bibliothèques standard préparées des deux versions avant chaque
  exécution, pour la raison que donne la section suivante.
- Il additionnait le temps processeur de chaque processus de la machine qui n'appartenait pas à
  l'exécution, et le divisait par la durée de l'exécution. Dans les six exécutions de la comparaison,
  les autres processus ont utilisé 0.03 à 0.04 processeur.

### Le cache de pages change chaque préparation

Le processus d'analyse mappe la bibliothèque standard préparée pour chaque préparation. La durée
d'une préparation dépend de la façon dont les fichiers de la bibliothèque sont arrivés dans le cache
de pages du système. Trois états ont été mesurés avec le même benchmark, trois exécutions par version
et par état, 15 exécutions en tout. La 0.0.3 n'a pas été mesurée dans le troisième état.

- **Retirée :** la bibliothèque est retirée du cache de pages avant l'exécution (`posix_fadvise` avec
  `POSIX_FADV_DONTNEED`), les processus d'analyse sont donc les premiers à y toucher, page par page.
- **Écrite :** le dossier de la bibliothèque est supprimé et le serveur lancé une fois avant
  l'exécution, la bibliothèque a donc été écrite quelques secondes plus tôt et jamais retirée.
- **Retirée et lue :** la bibliothèque est retirée puis lue une fois, chaque fichier du début à la
  fin, avant l'exécution.

« Retirée », ce sont les six exécutions de la comparaison, entre 00:27 et 00:42. « Écrite » a été
mesurée entre 00:42 et 00:49 pour la 0.1.0 et entre 01:26 et 01:34 pour la 0.0.3, « retirée et lue »
entre 01:34 et 01:41. Les premiers démarrages, la première requête après une pause et la mesure
`endurance` ont eu lieu entre-temps, les deux scripts pour la mémoire ensuite. Jamais deux mesures
n'ont tourné en même temps.

Les médianes :

| Mesure | 0.0.3, retirée | 0.0.3, écrite | 0.1.0, retirée | 0.1.0, écrite | 0.1.0, retirée et lue |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première requête d'un processus neuf | 34.345 à 35.123 | 31.823 à 32.057 | 112.112 à 116.265 | 106.361 à 107.288 | 107.240 à 109.969 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 0.151 à 0.160 | 0.141 à 0.171 | 0.152 à 0.165 | 0.139 à 0.152 | 0.131 à 0.180 |
| Requête après une modification, programme de 7 lignes | 19.050 à 19.446 | 16.686 à 16.842 | 9.760 à 9.955 | 9.123 à 9.255 | 8.935 à 9.399 |
| Requête après une modification, programme de 59 lignes | 20.713 à 21.106 | 18.317 à 18.573 | 11.534 à 11.820 | 10.800 à 11.021 | 10.726 à 11.107 |
| Requête après une modification, erreur de type | 10.234 à 10.311 | 8.424 à 8.598 | 10.222 à 10.521 | 8.567 à 8.689 | 8.705 à 9.109 |
| Requête après une modification, programme de 196 lignes | 56.634 à 56.786 | 53.418 à 53.534 | 40.838 à 41.671 | 37.972 à 38.359 | 38.160 à 39.260 |
| Requête après une modification d'un module, page et module de 101 lignes | 33.656 à 33.832 | 30.669 à 31.028 | 29.555 à 30.086 | 26.539 à 27.250 | 27.019 à 27.348 |
| Requête `fib(27)`, interprétée | 33.653 à 34.076 | 33.288 à 34.284 | 32.672 à 33.978 | 33.192 à 33.874 | 33.460 à 33.512 |

Ce que disent les chiffres :

- **Une préparation est 0.5 à 3.7 ms plus lente quand les processus d'analyse ont été les premiers à
  toucher à la bibliothèque.** Dans la 0.1.0, cela représente 0.5 à 0.8 ms pour la page de 7 lignes
  et 2.5 à 3.7 ms pour le programme de 196 lignes, dans la 0.0.3 2.2 à 2.8 ms et 3.1 à 3.4 ms. La
  première requête d'un processus neuf est 5 à 10 ms plus lente dans la 0.1.0. Une requête qui ne
  prépare rien ne change pas.
- **Lire la bibliothèque une fois rend le temps perdu.** L'état « retirée et lue » est aussi rapide
  que « écrite ». Ce n'est donc pas l'écriture qui aide, mais le fait que les fichiers soient arrivés
  en entier dans le cache de pages. Pourquoi les pages touchées pour la première fois à travers le
  mappage restent plus lentes n'a pas été recherché.
- **Les tableaux de la 0.1.0 ci-dessous montrent l'état le plus lent,** pour les deux versions, afin
  que les deux soient comparées dans le même état.
- **Dans l'état le plus rapide, le résultat est le même :** 9.1 à 9.3 ms au lieu de 16.7 à 16.8 ms
  pour la page de 7 lignes, 38.0 à 38.4 ms au lieu de 53.4 à 53.5 ms pour le programme de 196 lignes,
  et 26.5 à 27.3 ms au lieu de 30.7 à 31.0 ms pour la page avec un module.
- **Les chiffres de la section de la 0.0.3 se situent entre les deux états.** Elle donne 18.0 à
  18.3 ms pour la page de 7 lignes, et cette nuit la même version a pris 16.7 à 16.8 ms et 19.1 à
  19.4 ms. Sa bibliothèque avait été écrite 70 minutes avant le redémarrage de la machine et a été
  relue après le redémarrage, au cours d'une heure de tests. La vérification antérieure ci-dessous a
  trouvé une autre bibliothèque avec la même histoire dans l'état lent, avec 19.1 à 19.2 ms. Après
  un redémarrage de la machine, une bibliothèque se trouve donc quelque part entre les deux états,
  selon la façon dont ses fichiers sont lus en premier. Elle n'est ni meilleure que « écrite » ni
  pire que « retirée ».
- **Rusterpret ne lit pas encore lui-même la bibliothèque.** Le faire au démarrage du serveur
  mettrait chaque installation dans l'état rapide. Cela figure dans les travaux ouverts.

**Une vérification antérieure du même effet.** La session qui a durci la base a rencontré cet effet
la première, le soir du 2026-11-28, avant que les deux branches soient réunies. Son build était la
0.0.3 avec la limite d'une analyse et rien d'autre qui touche à une préparation, et il ressortait en
avance de deux millisecondes sur la 0.0.3. Un petit client a vérifié pourquoi, avec 200 modifications
de la page de 7 lignes par bloc et les programmes en alternance. Le tableau donne la médiane la plus
basse et la plus haute des blocs, en millisecondes.

| Programme et état de sa bibliothèque | Blocs | Médiane |
| --- | ---: | ---: |
| 0.0.3 telle qu'installée depuis crates.io, bibliothèque relue après le redémarrage | 3 | 19.07 à 19.22 |
| 0.0.3 compilée dans la copie de travail, la même bibliothèque | 3 | 19.02 à 19.28 |
| La branche de durcissement, bibliothèque écrite quelques minutes plus tôt | 3 | 16.87 à 17.36 |
| La branche de durcissement avec l'échange dans le thread de la requête au lieu d'un thread à part | 3 | 16.84 à 17.16 |
| 0.0.3 avec une copie fraîche de la bibliothèque de la branche | 2 | 16.78 à 16.86 |
| La branche de durcissement avec une copie fraîche de la bibliothèque de la 0.0.3 | 2 | 16.91 à 16.99 |
| La branche de durcissement après le retrait de sa bibliothèque du cache de pages | 2 | 19.20 à 19.51 |

Aucun des deux builds n'était la cause : dans le même état de la bibliothèque, les deux sont aussi
rapides l'un que l'autre. Et le thread qui attend une analyse, dont la limite a besoin, ne coûte rien
que cette vérification puisse voir.

Dans chacune des six exécutions avec une bibliothèque fraîchement écrite, une seule requête après
une modification a pris 326 à 467 ms, dans l'une des deux mesures qui s'exécutent en dernier. Dans
les neuf exécutions avec une bibliothèque retirée, la requête la plus lente après une modification a
pris 135 ms, dans une exécution de la 0.0.3. La cause n'a pas été recherchée.

### Requêtes dans la 0.1.0

| Mesure | Échantillons par exécution | Médiane 0.0.3 | p95 0.0.3 | Médiane 0.1.0 | p95 0.1.0 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Du démarrage du processus à l'ouverture du port | 20 | 6.373 à 6.915 | 8.896 à 9.536 | 6.033 à 6.191 | 6.758 à 7.456 |
| Première requête d'un processus neuf (première préparation comprise) | 20 | 34.345 à 35.123 | 48.223 à 51.887 | 112.112 à 116.265 | 124.707 à 132.380 |
| Requête sur une version réutilisée, programme de 7 lignes, `x=7` | 5000 | 0.151 à 0.160 | 0.191 à 0.209 | 0.152 à 0.165 | 0.180 à 0.204 |
| Requête après une modification, programme de 7 lignes | 300 | 19.050 à 19.446 | 20.402 à 21.199 | 9.760 à 9.955 | 10.521 à 11.061 |
| Requête après une modification, programme de 59 lignes | 300 | 20.713 à 21.106 | 21.882 à 22.813 | 11.534 à 11.820 | 12.646 à 13.742 |
| Requête après une modification, erreur de type (la réponse est le diagnostic) | 300 | 10.234 à 10.311 | 10.911 à 14.772 | 10.222 à 10.521 | 10.977 à 18.156 |
| Requête après une modification, programme de 196 lignes (`abstractions.rs`) | 300 | 56.634 à 56.786 | 61.743 à 62.459 | 40.838 à 41.671 | 46.684 à 50.298 |
| Requête après une modification d'un module, page et module de 101 lignes (`examples/vorgaenge`) | 300 | 33.656 à 33.832 | 38.195 à 39.180 | 29.555 à 30.086 | 31.222 à 36.703 |
| Requête `fib(27)`, interprétée | 30 | 33.653 à 34.076 | 34.855 à 35.668 | 32.672 à 33.978 | 34.963 à 35.855 |
| `fib(27)` en Rust natif, même fichier, dans le processus de test, après 300 ms de chauffe | 300 | 0.610 à 0.638 | 0.627 à 0.645 | 0.614 à 0.647 | 0.622 à 0.651 |
| Requête arrêtée par la limite de pas | 10 | 517.535 à 536.338 | 531.864 à 565.359 | 505.310 à 519.387 | 519.959 à 555.912 |

La requête isolée la plus lente après une modification a pris 23 à 26 ms pour le programme de
7 lignes, 24 à 55 ms pour le programme de 59 lignes, 43 ms pour la page avec son module et 58 à 63 ms
pour le programme de 196 lignes. Le premier des 20 processus neufs de chaque exécution a démarré avec
la bibliothèque retirée du cache de pages, et sa première requête a pris 0.83 à 0.92 seconde dans les
deux versions. Les médianes et les 95e centiles de cette ligne ne la contiennent pas.

Ce que disent les chiffres :

- **La première requête après une modification d'une petite page prend moitié moins de temps.** 9.8 à
  10.0 ms au lieu de 19.1 à 19.4 ms pour la page de 7 lignes, et 11.5 à 11.8 ms au lieu de 20.7 à
  21.1 ms pour 59 lignes. Les fonctions de bibliothèque que ces pages atteignent ne sont plus
  traduites de nouveau.
- **Le premier objectif de la feuille de route est atteint pour les petites pages et manqué pour les
  plus grandes.** L'objectif est un 95e centile d'au plus 15 ms pour la modification d'un petit
  programme en un seul fichier. Il est de 10.5 à 11.1 ms pour 7 lignes et de 12.6 à 13.7 ms pour
  59 lignes. Pour le programme de 196 lignes, il est de 46.7 à 50.3 ms et pour la page avec un module
  de 31.2 à 36.7 ms.
- **Une page plus grande gagne moins.** Le programme de 196 lignes prend 40.8 à 41.7 ms au lieu de
  56.6 à 56.8 ms, soit 26 à 28 pour cent de moins, et la page avec un module 11 à 13 pour cent de
  moins. Ce qui reste est l'analyse de la page par le compilateur lui-même et la traduction des
  fonctions qui portent un type de la page, qui ne peuvent pas être conservées d'une modification à
  l'autre. Le journal des modifications dit que la 0.0.3 passait 24 ms d'une telle préparation sur
  les fonctions de bibliothèque. La requête est devenue plus rapide de 15 à 16 ms, pas de 24 :
  trouver les fonctions conservées et les remettre au programme coûte une partie de ce qui est
  économisé. Cette partie n'a pas été mesurée séparément.
- **La première requête d'un processus neuf prend 77 à 82 ms de plus.** Avec le déroulement de la
  pile, chaque page a besoin d'environ 900 fonctions de bibliothèque pour une panique, et un
  processus d'analyse les traduit une fois, à son démarrage. Le benchmark envoie sa requête au moment
  où le port est ouvert, cette requête attend donc. Le tableau ci-dessous montre qu'une requête qui
  arrive 0.2 seconde plus tard n'attend pas, et reçoit alors sa réponse plus tôt que dans la 0.0.3.
  Chaque processus d'analyse supplémentaire, quatre au plus, paie la même chose une fois.
- **L'interprétation n'a pas changé.** `fib(27)` prend 32.7 à 34.0 ms contre 33.7 à 34.1 ms, soit
  187.9 à 195.5 millions de pas par seconde contre 187.4 à 189.7, et 50 à 55 fois la fonction native
  contre 53 à 55 fois. Les plages se recouvrent. Le déroulement de la pile n'a ajouté aucune sorte
  d'instruction. La section de la 0.0.3 donne 57 à 66 fois pour la même 0.0.3. Là, la fonction native
  prenait 0.54 à 0.60 ms et la fonction interprétée 34.1 à 35.9 ms, ici 0.61 à 0.64 ms et 33.7 à
  34.1 ms. Le facteur bouge avec les deux.
- **Une page préparée, une erreur de type et le démarrage du processus prennent autant de temps
  qu'avant.**

La première requête, envoyée un moment après l'affichage de l'adresse. Chaque ligne représente
15 démarrages du serveur avec `examples/calculator.rs`, mesurés entre 00:52 et 00:54. La bibliothèque
de la 0.1.0 était dans l'état « écrite » et celle de la 0.0.3 dans l'état « retirée », les deux
versions ne sont donc pas ici dans le même état. Le tableau est là pour la différence entre les
lignes d'une même version :

| Pause avant la première requête | Médiane 0.0.3 | Plus basse et plus haute 0.0.3 | Médiane 0.1.0 | Plus basse et plus haute 0.1.0 |
| --- | ---: | ---: | ---: | ---: |
| aucune | 34.6 | 33.2 à 789.4 | 107.5 | 103.7 à 110.7 |
| 0.2 seconde | 30.7 | 29.3 à 32.6 | 21.6 | 19.8 à 23.4 |
| 0.5 seconde | 30.7 | 28.5 à 31.1 | 22.5 | 20.1 à 31.6 |
| 1.0 seconde | 30.3 | 29.3 à 32.3 | 23.1 | 20.6 à 35.4 |

### Pages ordinaires dans la 0.1.0

Les programmes de test du projet et l'exemple de recette, chacun comme page préparée avec `x=39` et
comme la même fonction compilée nativement dans le processus de test, chronométrés 2,000 fois par
exécution après 300 ms de chauffe. Les temps natifs sont en microsecondes.

| Programme | Lignes | Pas par requête, 0.0.3 | Pas par requête, 0.1.0 | Médiane 0.0.3 | Médiane 0.1.0 | p95 0.1.0 | Médiane native, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la plus petite page | 7 | 8 | 8 | 0.127 à 0.174 | 0.131 à 0.156 | 0.145 à 0.196 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 4,541 | 0.192 à 0.206 | 0.211 à 0.215 | 0.230 à 0.304 | 0.32 à 0.35 |
| `examples/vorgaenge`, page et module | 101 | 9,354 | 9,518 | 0.291 à 0.330 | 0.285 à 0.312 | 0.310 à 0.468 | 0.49 à 0.53 |
| `abstractions.rs` | 196 | 24,777 | 25,233 | 0.347 à 0.353 | 0.353 à 0.356 | 0.392 à 0.584 | 1.27 à 1.33 |
| `shapes.rs` | 169 | 25,689 | 26,086 | 0.338 à 0.339 | 0.342 à 0.353 | 0.542 à 0.570 | 1.64 à 1.72 |
| `numbers.rs` | 72 | 34,769 | 35,254 | 0.422 à 0.432 | 0.425 à 0.441 | 0.467 à 0.495 | 1.82 à 1.93 |
| `system.rs` | 101 | 38,685 à 38,691 | 39,225 à 39,413 | 0.449 à 0.500 | 0.458 à 0.485 | 0.519 à 0.540 | 1.26 à 1.31 |
| `details.rs` | 212 | 81,428 | 82,898 | 0.775 à 0.791 | 0.785 à 0.800 | 0.913 à 0.952 | 4.27 à 4.56 |
| `collections.rs` | 127 | 128,270 | 130,466 | 0.999 à 1.038 | 0.980 à 1.030 | 1.022 à 1.152 | 5.07 à 5.25 |
| `math.rs` | 189 | 387,589 | 392,109 | 3.170 à 3.236 | 3.200 à 3.235 | 4.091 à 4.375 | 23.94 à 25.52 |
| `integers.rs` | 214 | 1,128,705 | 1,148,522 | 8.534 à 8.668 | 8.452 à 8.633 | 9.606 à 9.875 | 81.23 à 85.45 |

Ce que disent les chiffres :

- **Une page préparée répond aussi vite que dans la 0.0.3.** Pour chaque programme, les deux plages
  se recouvrent ou sont à moins de 0.01 ms l'une de l'autre.
- **Chaque programme sauf le plus petit exécute 1.2 à 1.9 pour cent de pas en plus.** Un appel qui a
  quelque chose à nettoyer au passage d'une panique est suivi d'un pas de plus, le saut par-dessus
  son point d'atterrissage. La limite de pas le compte. `fib(27)` et la plus petite page n'ont aucun
  appel de ce genre et exécutent 6,356,207 et 8 pas comme avant.
- **Face au Rust natif, rien n'a changé.** Une fois retirée la plus petite page de la même exécution,
  huit des programmes sont 99 à 263 fois plus lents que leurs fonctions natives. La 0.0.3 était 96 à
  267 fois plus lente dans les mêmes exécutions. Pour les deux plus petits programmes, la différence
  entre deux requêtes est de 0.06 à 0.18 ms et trop petite pour être bien mesurée.

### Le premier démarrage et la taille

| Mesure | 0.0.3 | 0.1.0 |
| --- | ---: | ---: |
| Premier démarrage avec un dossier de cache vide jusqu'à l'affichage de l'adresse, trois démarrages chacun, en alternance | 14.30 à 14.47 s | 14.26 à 14.48 s |
| Bibliothèque standard préparée dans le dossier de cache | 101,631,104 octets, 98 MB tels que `du` les compte | 104,683,038 octets, 100 MB tels que `du` les compte |
| Binaire release | 757,920 octets dans la copie de travail, 758,008 octets tel qu'installé | 902,376 octets |
| `cargo build --release` depuis un répertoire cible vide | 3.41 s | 3.89 s |
| `cargo test` avec la bibliothèque standard déjà préparée | 38 tests, environ 26 s | 45 tests, environ 26 s |
| Mémoire résidente du serveur avant 2,000 préparations supplémentaires | 30.8 à 31.0 MiB | 34.3 à 36.2 MiB |
| Mémoire résidente du serveur après celles-ci | 28.8 à 28.9 MiB | 34.4 à 36.3 MiB |

Le premier démarrage prend autant de temps qu'avant, bien que la bibliothèque contienne désormais la
crate `test`. Le binaire est 19 pour cent plus gros. La mémoire résidente du serveur est plus élevée
de 3 à 8 MiB. Un programme préparé est plus gros qu'avant, parce qu'il porte les fonctions de
bibliothèque d'une panique, environ 900. La part de la différence que cela explique n'a pas été
mesurée. Au fil des 2,000 préparations, le serveur a grossi de 0.05 KiB par préparation dans chacune
des trois exécutions, soit 0.1 MiB en tout. Le temps de compilation et le temps de test de la 0.0.3
sont ceux mesurés pour sa propre section.

### Préparations avec quatre clients et sur une machine chargée

```console
$ cargo test --release --test acceptance endurance -- --ignored --nocapture
```

Le test ignoré `endurance` modifie encore et encore un programme de 196 lignes (`abstractions.rs`) et
le demande, chaque requête est donc une préparation. Il a été exécuté trois fois, entre 00:54 et
01:25, avec la bibliothèque retirée du cache de pages avant chaque exécution. « Occupé » signifie
qu'un processus par processeur, 32 en tout, exécutait une boucle sans fin pendant la mesure.

| Mesure | Échantillons par exécution | Plus basse | Médiane | p95 | Plus haute |
| --- | ---: | ---: | ---: | ---: | ---: |
| Première préparation d'un processus d'analyse neuf | 20 | 149.653 à 151.417 | 155.689 à 158.294 | 167.526 à 175.560 | 984.345 à 1041.829 |
| Préparation, un client, machine au repos | 300 | 38.540 à 39.454 | 41.735 à 41.832 | 48.052 à 48.460 | 61.470 à 63.125 |
| Préparation, quatre clients sur quatre pages, machine au repos | 1200 | 35.846 à 36.514 | 42.156 à 42.624 | 50.879 à 52.665 | 62.538 à 70.219 |
| Préparation, un client, tous les processeurs occupés | 300 | 63.875 à 86.790 | 113.953 à 114.878 | 138.090 à 139.015 | 151.893 à 157.964 |
| Préparation, quatre clients sur quatre pages, tous les processeurs occupés | 1200 | 57.642 à 69.433 | 114.128 à 115.124 | 136.979 à 138.857 | 153.679 à 158.295 |

Ce que disent les chiffres :

- **Quatre clients ne se ralentissent pas mutuellement.** Chacun a son propre processus d'analyse, et
  la médiane est de 42.2 à 42.6 ms contre 41.7 à 41.8 ms avec un seul client.
- **Sur une machine chargée, une préparation prend 2.7 à 2.8 fois plus de temps,** 114 à 115 ms, et
  la plus lente des 4,500 a pris 158 ms.
- **La préparation la plus lente de toutes a pris 1.04 seconde.** C'est la première de chaque
  exécution, quand la bibliothèque n'est pas dans le cache de pages et est lue depuis le disque.
- **C'est à cela que se mesure la limite d'une analyse.** La valeur par défaut de 30 secondes
  représente plus de 28 fois la préparation la plus lente de cette mesure et plus de 180 fois la plus
  lente sur une machine chargée.
- **Un processus d'analyse neuf a besoin de 156 à 158 ms pour sa première préparation de ce
  programme,** contre 42 ms pour chacune des suivantes. Il traduit d'abord les fonctions de
  bibliothèque d'une panique puis, pour la première fois, celles que le programme atteint.

### Mémoire au fil de nombreuses préparations

La feuille de route demandait la mémoire du serveur et de tous les processus d'analyse au fil de
nombreuses modifications. Trois mesures y répondent. Toutes relèvent la taille résidente de chaque
processus, et sa mémoire anonyme dans `/proc/<pid>/smaps_rollup`, c'est-à-dire la mémoire qu'un
processus ne partage ni avec des fichiers ni avec d'autres processus.

**La mesure `endurance`,** trois exécutions : 5,001 préparations d'une page avec un client, puis
20,004 préparations de quatre pages avec quatre clients. En MiB :

| Préparations | Clients | Serveur | Processus d'analyse | Chaque processus d'analyse | Tous les processus ensemble | Mémoire anonyme de tous les processus |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.5 à 27.6 | 1 | 122.9 à 124.1 | 150.5 à 151.6 | 26.9 à 27.2 |
| 1 | 1 | 31.1 | 1 | 117.2 à 117.4 | 148.2 à 148.5 | 55.4 à 55.8 |
| 1,001 | 1 | 34.5 | 1 | 126.3 à 126.4 | 160.8 à 160.9 | 67.8 à 67.9 |
| 3,001 | 1 | 34.5 | 1 | 126.4 à 126.5 | 160.9 à 161.0 | 67.9 à 68.0 |
| 5,001 | 1 | 34.5 | 1 | 126.5 | 161.0 | 67.9 à 68.0 |
| 4 | 4 | 40.8 à 40.9 | 4 | 106.1 à 117.4 | 477.0 à 487.9 | 178.2 à 189.5 |
| 4,004 | 4 | 46.2 à 49.5 | 4 | 120.3 à 156.9 | 586.7 à 618.3 | 286.9 à 318.8 |
| 12,004 | 4 | 49.2 à 50.5 | 4 | 132.4 à 157.1 | 617.3 à 641.3 | 317.4 à 341.8 |
| 20,004 | 4 | 45.3 à 52.7 | 4 | 131.5 à 157.1 | 613.2 à 658.3 | 313.2 à 358.3 |

**Une exécution plus longue,** parce que la troisième exécution de `endurance` montait de bloc en
bloc (587, 611, 630, 644 et 658 MiB) et que 20,004 préparations ne pouvaient pas montrer où cela
s'arrête. Un script a fait les mêmes modifications avec quatre clients sur quatre pages pendant
100,000 préparations, en 1,010 secondes, et a relevé la mémoire toutes les 4,000. La 0.0.3 a exécuté
la même chose pendant 20,000 préparations. En MiB :

| Préparations | 0.0.3, tous les processus ensemble | 0.1.0, serveur | 0.1.0, chaque processus d'analyse | 0.1.0, tous les processus ensemble | 0.1.0, mémoire anonyme |
| ---: | ---: | ---: | --- | ---: | ---: |
| 4,000 | 526.7 | 50.1 | 132.3 à 151.7 | 612.6 | 312.7 |
| 20,000 | 610.3 | 52.6 | 132.6 à 152.0 | 637.7 | 337.8 |
| 40,000 | non exécuté | 53.9 | 135.9 à 152.8 | 645.2 | 345.1 |
| 60,000 | non exécuté | 52.4 | 132.6 à 153.5 | 623.1 | 323.1 |
| 80,000 | non exécuté | 50.1 | 149.9 à 153.6 | 658.1 | 358.0 |
| 100,000 | non exécuté | 51.6 | 144.4 à 151.9 | 644.4 | 344.3 |
| Le plus bas et le plus haut des 25 relevés | | 47.5 à 53.9 | 132.3 à 153.7 | 612.6 à 660.1 | 312.7 à 360.0 |

**De nombreuses pages,** parce qu'un processus d'analyse conserve des fonctions de bibliothèque
traduites pour chacune des seize pages qu'il a préparées en dernier, et que le serveur conserve le
programme préparé de chaque page. Un script a servi un dossier de 24 pages, construit à partir de
neuf des programmes de test, a demandé chaque page une fois, puis a modifié et demandé chaque page
deux fois de plus, le tout avec un seul client et donc avec un seul processus d'analyse. Mémoire
anonyme en MiB :

| Pages préparées | 0.0.3, processus d'analyse | 0.0.3, serveur | 0.1.0, processus d'analyse | 0.1.0, serveur |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 20.8 | 5.4 | 45.1 | 6.9 |
| 4 | 35.4 | 8.8 | 62.3 | 15.2 |
| 8 | 40.5 | 13.9 | 74.3 | 26.1 |
| 16 | 71.4 | 24.2 | 99.3 | 49.2 |
| 24 | 74.6 | 33.6 | 108.0 | 71.3 |
| 24, après que chaque page a été modifiée une fois | 74.6 | 37.7 | 127.9 | 78.5 |
| 24, après que chaque page a été modifiée deux fois | 70.9 | 38.0 | 130.4 | 79.3 |

Ce que disent les chiffres :

- **Une page, modifiée 5,000 fois, ne coûte pas de mémoire.** Après les mille premières préparations,
  le serveur reste à 34.5 MiB et le processus d'analyse à 126.3 à 126.5 MiB.
- **Avec quatre clients, la mémoire évolue dans une bande et n'en sort pas.** Au fil de
  100,000 préparations, tous les processus ensemble avaient entre 613 et 660 MiB, et le dernier
  relevé, 644 MiB, est inférieur à celui d'après 36,000. Chaque processus d'analyse évolue entre 132
  et 154 MiB, et jusqu'à 157 MiB dans les trois exécutions de `endurance`. La montée dans la
  troisième exécution de `endurance` était l'entrée dans cette bande.
- **La majeure partie de cette mémoire est celle du compilateur, pas celle de Rusterpret.** La 0.0.3,
  qui ne conserve rien entre les préparations, avait 527 à 610 MiB dans la même exécution et montait
  encore après 20,000 préparations. La 0.1.0 a besoin de 27 à 86 MiB de plus.
- **Un processus d'analyse de la 0.1.0 détient environ 25 à 60 MiB de plus qui lui sont propres
  qu'un processus de la 0.0.3,** selon le nombre de pages : 45 MiB contre 21 MiB avec une page,
  130 MiB contre 71 MiB avec 24 pages toutes modifiées deux fois. Avec 24 pages, il a atteint 128 MiB
  après une modification de chaque page et 130 MiB après la seconde, il se stabilise donc : il
  conserve les fonctions de bibliothèque de seize pages au plus.
- **Le serveur a besoin de 2.8 MiB pour chaque page préparée, contre 1.2 MiB dans la 0.0.3.** Avec
  24 pages, cela fait 71 MiB au lieu de 34 MiB. Un programme préparé porte désormais les fonctions de
  bibliothèque d'une panique, environ 900, et chaque page a son propre programme. Un site de cent
  pages toutes ouvertes aurait besoin d'environ 280 MiB dans le serveur. Cela a été calculé, pas
  mesuré.
- **Pas mesuré :** plus de quatre clients, plus de 24 pages, et une exécution de plusieurs heures.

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
