# Journal des modifications

[English](../../CHANGELOG.md) · [Deutsch](../de/CHANGELOG.md) · [Español](../es/CHANGELOG.md) · **Français** · [Türkçe](../tr/CHANGELOG.md) · [العربية](../ar/CHANGELOG.md)

La mémoire du développement de Rusterpret. Elle consigne ce que contient chaque version, mais aussi
pourquoi elle est construite ainsi : les décisions et leurs raisons, les mesures de sécurité, les
erreurs commises en chemin et les leçons qui en ont été tirées. La version la plus récente d'abord.
Les dates sont au format `YYYY-MM-DD`.

Les mesures ont leur place dans [`BENCHMARKS.md`](BENCHMARKS.md).

---

## 0.1.30 (@DATE@)

La 0.1.30 commence la fin du durcissement de la 0.1.x. Un inventaire de tout ce que la 0.1.x laisse encore ouvert se trouve dans `CONTRIBUTING.md`, 82 points par genre, et cette version ferme les deux résultats faux silencieux qui pouvaient l'être : une charge lancée avec `panic_any` dans un crate a désormais son lieu, et un élément dans `.ctors` ou `.dtors` est refusé au lieu de ne pas être exécuté en silence. Une page qui répondait avec la 0.1.29 répond de même, sauf dans ces deux cas.

### Exactitude : le lieu d'une charge lancée dans un crate

`std::panic::panic_any(7u8)` dans un crate ou dans la bibliothèque standard : Rust natif affiche `panicked at <file>:<line>:<column>:` et `Box<dyn Any>` en dessous. Depuis la 0.1.23, Rusterpret répondait `a panic without a message left the page`, et les données de l'erreur n'avaient pas de `location`, parce que le lieu était pris dans la chaîne d'appels, qui n'a de lignes que pour une page et une bibliothèque locale. Désormais le lieu est celui que la bibliothèque passe à son hook : l'interpréteur lit la `Location` avec laquelle la fonction `std::panicking::panic_with_hook` a été appelée et laisse la bibliothèque l'écrire. Le corps est `panicked at <cargo-home>/vendor/…/src/lib.rs:14:5:` avec `Box<dyn Any>` en dessous, `error.location` nomme ce lieu, et la ligne et la colonne sont celles de `cargo run`. Une charge transmise avec `resume_unwind` n'a pas de lieu en natif et n'en a pas ici. Une panique avec un texte et une charge lancée dans une page répondent comme avant, octet pour octet.

### Un comportement changé exprès : un élément dans `.ctors` ou `.dtors` est refusé

Une fonction placée dans la section `.ctors` ou `.dtors` s'exécute avant ou après `main` avec les éditeurs de liens qui reprennent ces anciennes sections dans `.init_array` et `.fini_array`, comme GNU ld, et ne s'exécute pas avec l'éditeur de liens de la toolchain. Mesuré en natif avec la toolchain épinglée (`research/2026-12-22-0.1.30/linkers/`) : un programme qui compte dans une fonction de `.ctors` affiche `0` avec l'éditeur de liens de la toolchain et `1` avec `-Clink-arg=-fuse-ld=bfd`. Rusterpret ne lie rien et écarte `linker`, `linker-flavor` et `link-arg`, si bien que jusqu'à la 0.1.29 une page avec un tel élément répondait comme avec l'éditeur de liens de la toolchain, aussi pour un projet qui nomme un autre éditeur de liens, sans un mot. Désormais un tel élément est refusé avec 501, comme un élément dans `.init_array` l'est depuis la 0.1.17, dans une page, une bibliothèque locale et un crate. Le prix : une page dont l'élément dans `.ctors` ne fait rien en natif avec l'éditeur de liens de la toolchain répondait 200 et répond maintenant 501.

### L'inventaire de ce que la 0.1.x laisse ouvert

`CONTRIBUTING.md` commence son travail ouvert par « What 0.1.x still leaves open (inventory of 2026-12-22) » : 82 points tirés de chaque « Left open by », de chaque « stays open », de chaque « not checked » d'une vérification et des limites connues, chacun avec son origine, son genre (10 résultats faux, 6 fuites derrière l'interface, 6 blocages, 27 preuves manquantes, 22 de confort, 11 lacunes de mesure), le test qui tient son état ouvert ou la mention qu'aucun ne le fait, et une proposition. Une seconde lecture l'a vérifié contre ses sources. La feuille de route nomme l'ordre qui en découle.

### Mesuré et laissé de côté

- **Une table de hachage comme dans le programme natif.** La bibliothèque standard est préparée avec `--cfg miri`, sous lequel `hashbrown` prend son groupe de 8 octets au lieu du groupe SSE2 de 16 ; c'est pourquoi un ensemble de 1 à 7 éléments a une capacité de 7 là où l'ensemble natif en a 14, et pourquoi le parcours d'une map avec un hacheur fixe diffère à partir de 100 entrées. Une variante qui prépare `hashbrown` sans cette marque donne la table native et rend une page qui remplit des tables de hachage plus lente de 42 à 45 pour cent (12.3 à 12.6 ms à côté de 17.9 ms pour la page de la variante avec x = 1,000). Non retenue : Rust promet `capacity()` comme une borne inférieure et l'ordre d'une `HashMap` comme arbitraire.
- **La quatrième arène de l'allocateur,** voir les benchmarks de la 0.1.29 : un processus d'analyse qui attend les threads de sa dernière analyse ne prend pas de quatrième arène et tient toujours plus que la 0.1.26 ; non retenue.

### Le prix, et ce qui reste ouvert

- Une page avec un élément dans `.ctors` ou `.dtors` reçoit 501 là où elle répondait avant.
- **`module_path!` et `type_name` nomment la crate d'une page `rusterpret_source`,** aussi pour une page d'un projet, dont le manifeste nomme sa crate. Cela aura sa propre version après la 0.1.32 : avec un autre nom, la première préparation d'une page traduit 67 fonctions de la bibliothèque au lieu de 30, parce que les instances génériques créées dans la page portent ce nom dans la clé sous laquelle elles sont gardées.
- Ce que liste l'inventaire.

### Pas encore pris en charge dans la 0.1.30

- Un élément dans la section `.ctors` ou `.dtors`.
- Ce que liste la 0.1.29.

### Tests

- La suite compte 420 tests là où la 0.1.29 en avait 418 : 413 tournent dans `quick`, et sept y sont ignorés comme avant. Nouveaux : un lien qui ne mène nulle part, comme module et comme texte inclus, avec et sans l'interface, donne le diagnostic du compilateur et répond une fois son fichier présent ; sans l'interface, un crate qui lit un tube nommé reçoit 503 à `--cargo-limit`, et le même serveur répond une fois que le tube n'est plus lu. Modifiés : le test d'une charge lancée dans un crate attend le lieu de `cargo run` dans le corps et dans les données, là où il tenait le lieu manquant ; le test des sections que le chargeur exécute attend 501 pour `.ctors` et `.dtors`, là où il tenait que `.ctors` reste permis.
- Mutations (`research/2026-12-22-0.1.30/mutations.txt`) : un lien compté comme un fichier spécial reste vert aussi avec le nouveau test ; elle est équivalente à une course près, parce qu'un lien est résolu avant que son type soit demandé.

### Mesuré

Sur la machine Linux, chaque phase de `measure.py` sauf `install` contre la 0.1.29 telle qu'installée depuis crates.io, le 2026-12-22 de 02:44 à 04:26 (`BENCHMARKS.md`, `research/2026-12-22-0.1.30/measurement/`) ; les 35 attentes d'une machine au repos ont toutes atteint leur seuil, et une exécution qui a vu 0.65 processeur utilisé par d'autres a été répétée.

- **Aucune requête n'est plus lente qu'avec la 0.1.29 :** la requête après une modification de 7 lignes 6.151 à 6.162 ms en médiane à côté de 6.187 à 6.284 ms, de 196 lignes 35.295 à 36.017 ms à côté de 35.294 à 35.997 ms, une requête inchangée 0.147 à 0.171 ms à côté de 0.145 à 0.171 ms. Dix des onze programmes d'exemple prennent le même nombre de pas, et le nombre de `system.rs` varie d'une exécution à l'autre avec les deux.
- **Mémoire :** après 100,000 préparations de quatre clients sur quatre pages, les processus d'analyse tiennent 361.6 MiB de mémoire anonyme (la 0.1.29 dans sa propre mesure : 379.1 MiB) ; après 20,000 ils tiennent 339.5 MiB là où la 0.1.29 tient 308.3 MiB dans la même exécution et tenait 335.9 MiB dans la sienne. Ce qu'ils tiennent en plus depuis la 0.1.27 est inchangé.
- **La compilation mesurée** est celle du commit `9a0ad0c`, 2,687,080 octets à côté de 2,682,048 octets pour la 0.1.29 ; le programme publié en diffère d'une phrase de la description du schéma de sortie.

### Vérification de la 0.1.30

@VERIFICATION@

### Erreurs de la 0.1.30 et leurs enseignements

- **Un test qui tenait une différence silencieuse pour permise.** Depuis la 0.1.17, un test disait que `.ctors` « reste permis » et comparait avec le programme natif sous un seul éditeur de liens. Le programme natif sous un autre éditeur de liens exécutait la fonction. La règle : une comparaison avec le programme natif nomme le réglage dans lequel elle a été faite, et là où un réglage du projet change le résultat natif et est écarté ici, le cas est refusé.

## 0.1.29 (2026-12-21)

La 0.1.29 nomme la bibliothèque standard par un substitut derrière l'interface pour les programmes. La bibliothèque que l'analyse y utilise est préparée de sorte que le compilateur écrit lui-même `<toolchain>/…` pour ses fichiers, et plus aucun texte d'un diagnostic n'est remplacé pour cela ; une page atteint ses sources par ce seul substitut. Sans l'interface rien ne change : le serveur utilise une bibliothèque préparée comme dans la 0.1.28, les mêmes octets, et chaque réponse est celle de la 0.1.28.

### Derrière l'interface, la bibliothèque standard est nommée par son substitut

Jusqu'à la 0.1.28, la bibliothèque standard préparée portait le vrai chemin de la toolchain dans les noms de ses fichiers, et derrière l'interface le texte d'un diagnostic était remplacé après coup : chaque écriture de ce chemin devenait `<toolchain>`. Cela donnait deux façons de confirmer un chemin deviné de la toolchain, toutes deux trouvées dans la 0.1.26 : une page qui mettait une supposition dans un `compile_error!` recevait en retour le substitut là où elle était juste, et `include!` ou `#[path]` avec un chemin deviné vers les sources de la bibliothèque ne compilait que si la supposition était juste, parce que le compilateur lisait ces sources par ce chemin.

- **Deux bibliothèques préparées.** Sans l'interface, la bibliothèque est préparée comme dans la 0.1.28, avec les mêmes flags et la même recette ; un dossier neuf de la 0.1.29 contient les mêmes 50 fichiers, octet pour octet, que le dossier de la 0.1.28 tel qu'installé. Derrière l'interface, avec `--api`, `rusterpret mcp` et dans chaque session du playground, un second dossier est préparé avec `--remap-path-prefix` pour chaque écriture du chemin de la toolchain, de sorte que le compilateur nomme les fichiers de la bibliothèque `<toolchain>/…` dans les diagnostics, dans les emplacements d'une panique et dans `file!()` de la bibliothèque. Aucun fichier de ce dossier ne contient le vrai chemin.
- **Aucun texte n'est remplacé pour la toolchain.** Derrière l'interface, le texte d'un diagnostic et les emplacements dans les valeurs viennent du compilateur tels quels. Une page qui écrit `<toolchain>/…` dans son propre texte, dans une constante, dans un fichier qu'elle inclut, dans une panique ou dans un `compile_error!` le reçoit en retour tel qu'elle l'a écrit, avec et sans l'interface.
- **Les sources de la bibliothèque sont atteintes par le substitut.** Le chargeur mène `<toolchain>/…` aux sources de la bibliothèque de la toolchain et nulle part ailleurs, donc le compilateur montre toujours les lignes de la bibliothèque qu'il cite, pour une page, une bibliothèque locale et un crate derrière l'interface. Une page qui nomme ces sources par le substitut les lit comme le fait le compilateur. Le vrai chemin de la toolchain est refusé comme tout chemin absolu, avec `include!`, `#[path]`, `include_str!` et `include_bytes!`, donc une supposition juste reçoit la même réponse qu'une fausse.
- **Les marques de la bibliothèque pour Miri sont lues à travers le substitut.** Rusterpret garde `#[track_caller]` là où la bibliothèque le marque comme réservé à Miri ; il trouvait ces marques par le chemin du fichier, qu'une bibliothèque nommée par son substitut ne donne plus, et mène désormais le substitut au fichier.
- **Le prix :** une machine qui utilise les deux voies garde deux bibliothèques préparées d'environ 101 MB chacune, et le premier démarrage dans la seconde voie prépare la seconde : 14.6 à 15.0 secondes une fois, là où la 0.1.28 prenait 0.01 seconde, et 211 MB dans le dossier de cache là où la 0.1.28 en tenait 106 MB. Le premier démarrage après une mise à jour depuis la 0.1.28 prépare de nouveau la bibliothèque de la 0.1.29 dans chaque voie utilisée : 14.2 à 14.8 secondes sans l'interface et 14.3 à 14.9 secondes avec elle.

### Les tests sur le Mac sans liste tenue à la main

Le passage de la 0.1.28 publiée sur le Mac a laissé de côté 66 tests par sa propre sélection ; 55 d'entre eux portaient déjà un genre. Les 11 autres en portent un désormais : 10 le genre `isolation-probe`, et un, dont la page fait un appel réseau dans l'invité, le nouveau genre `guest-network`. Le prochain passage sur le Mac désactive des genres avec `RUSTERPRET_TEST_SKIP` seul.

### Le prix, et ce qui reste ouvert

- **Deux bibliothèques préparées** quand les deux voies sont utilisées, voir plus haut. Les dossiers des versions antérieures restent dans le dossier du cache : après une mise à jour, un ou deux d'environ 101 MB chacun par version. Rusterpret n'en supprime aucun ; lesquels il peut supprimer de lui-même reste ouvert.
- **Le cargo home et le dossier du cache** sont toujours nommés par des substituts au moyen d'un remplacement de texte derrière l'interface, et un chemin deviné de ceux-ci peut être confirmé par le texte d'un diagnostic.
- Ce que liste la 0.1.28.

### Pas encore pris en charge dans la 0.1.29

- Ce que liste la 0.1.28.

### Tests

- La suite compte 418 tests là où la 0.1.28 en avait 411 : 411 tournent dans `quick`, et sept y sont ignorés comme avant. Nouveaux : une page qui écrit un texte ressemblant à un emplacement de la bibliothèque, dans une constante, un fichier inclus, une panique et un `compile_error!`, à côté d'une panique dans `alloc` et d'une erreur de type à `unwrap_or`, avec et sans l'interface, les emplacements comparés avec le programme natif ; la bibliothèque préparée derrière l'interface ne contient aucune écriture du chemin de la toolchain ; une bibliothèque locale et un crate nomment la bibliothèque comme la page, avec et sans l'interface ; chaque voie avec l'interface, MCP par l'entrée standard, `run` et `evaluate` par l'interface, une page d'un tel serveur et une session du playground, nomme la bibliothèque par son substitut, et un serveur sans elle par le vrai chemin ; un vrai chemin deviné de la toolchain dans `include!`, `#[path]`, `include_str!` et `include_bytes!` reçoit la même réponse qu'un faux, ce qui échoue avec la 0.1.28 ; un dossier du dossier servi nommé `<toolchain>` reste celui de la page, avec et sans l'interface, et un dossier de ce nom hors du dossier servi ne change aucune réponse ; le playground, ses sessions et `rusterpret mcp` préparent et prennent la bibliothèque avec le seul substitut. Modifiés : un chemin deviné de la toolchain dans un `compile_error!` reçoit la même réponse qu'un faux, là où le test tenait l'état ouvert de la 0.1.26 ; une page atteint les sources de la bibliothèque par le substitut ; un module nommé par le vrai chemin d'un fichier de la bibliothèque est refusé.
- Mutations (`research/2026-12-21-0.1.29/mutations.txt`) : l'analyse derrière l'interface avec le dossier sans le substitut, le chargeur sans le chemin du substitut vers les sources, et le vrai chemin de la toolchain laissé passer pour un texte relu : chacune fait passer un test au rouge. Le serveur qui prépare derrière l'interface le dossier sans le substitut ne se voit qu'avec un dossier du cache neuf, où chaque page répond qu'elle ne trouve pas `std`. Deux mutations du relecteur, `rusterpret mcp` et le playground sans le substitut, sont restées vertes sur le candidat, parce que les valeurs étaient encore voilées ensuite ; le voile ne couvre plus la toolchain, et les deux sont rouges maintenant.

### Mesuré

Chaque phase de `measure.py` sauf `install` a tourné contre la 0.1.28 telle qu'installée depuis crates.io, sur un AMD Ryzen 9 3950X, et chaque attente d'une machine au repos a atteint son seuil ; avant cela, les coûts de la seconde bibliothèque et les requêtes derrière l'interface ont été mesurés à tour de rôle. Les tables sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **La requête après une modification est aussi rapide qu'avec la 0.1.28,** sans l'interface 6.245 à 6.309 ms en médiane pour 7 lignes à côté de 6.200 à 6.276 ms, et derrière elle 6.079 ms à côté de 6.070 ms pour 8 lignes, 1,800 requêtes à tour de rôle ; une erreur de type qui cite une ligne de la bibliothèque 12.25 à 12.43 ms à côté de 12.26 à 12.76 ms.
- **La seconde voie coûte une préparation :** 14.6 à 15.0 secondes une fois et environ 105 MB de plus dans le dossier de cache.
- **Deux requêtes qui ne font qu'interpréter ont été plus lentes dans cette exécution,** fib(27) d'environ 1 ms et la requête arrêtée par la limite de pas d'environ 10 ms, sans changement de l'interpréteur ; dans la mesure de la 0.1.28, la requête arrêtée par la limite de pas était plus lente pour la 0.1.28 à côté de la 0.1.27 de la même façon, et fib(27) se chevauchait.
- **Le programme est plus grand de 4,928 octets :** 2,679,920 octets à côté de 2,674,992 pour la 0.1.28 telle qu'installée.

### Ce que la revue a trouvé dans les candidats de la 0.1.29

Un agent de l'équipe qui n'a pas écrit le code a vérifié `ff1499e` et ses différences `01534a7`, `7ed0198` et `5640826` (branche `review-0.1.29`) :

- **F5, un dossier du dossier servi nommé `<toolchain>` était hors d'atteinte derrière l'interface :** le chargeur menait le substitut à la toolchain avant toute autre chose, et `include_str!("<toolchain>/own.txt")` ou un module à cet endroit répondait 500 là où, en natif et sans l'interface, ils répondent. Fermé dans `01534a7` : un chemin qui nomme quelque chose du dossier servi reste celui de la page.
- **L'objection du coordinateur à cette correction :** elle interrogeait le système de fichiers pour chaque chemin, aussi pour un chemin absolu et pour un chemin qui quitte le dossier servi avec `..`, si bien que la réponse pouvait dépendre de ce qui se trouve à l'extérieur. Corrigé dans `01534a7` : seul un chemin relatif qui reste à l'intérieur par sa forme est interrogé.
- **F6, un lien hors du dossier servi :** la question suivait encore un lien du propriétaire hors du dossier, et `la/<toolchain>/…` répondait autrement selon que la cible du lien contenait un dossier de ce nom ou non. Fermé dans `7ed0198` : la question passe par le parcours borné, qui ne suit aucun lien vers l'extérieur.
- **F7, le parcours borné tournait pour chaque lecture relative :** dans `7ed0198`, chaque lecture derrière l'interface parcourait le chemin deux fois et était annoncée deux fois à la porte des tests, et le test d'un dossier échangé contre un lien est passé au rouge. Fermé dans `5640826` : le parcours ne tourne que pour un chemin qui contient le substitut ; une lecture relative est aussi rapide qu'avant, quatre tours de 300 en alternance.
- **Deux mutations sont restées vertes sur le candidat,** `rusterpret mcp` et le playground sans le substitut, parce que le voile des valeurs changeait encore le vrai chemin en substitut. Le voile ne couvre plus la toolchain, et un test tient le playground et `rusterpret mcp` à leur dossier ; les deux mutations sont rouges maintenant.
- Lu dans le code et laissé : un fichier du dossier servi nommé `<toolchain>/lib/rustlib/src/rust/library/…` serait cité par le compilateur comme une ligne de la bibliothèque ; cela change la ligne citée, jamais une valeur.

### Vérification de la 0.1.29

`testctl.py full` est passé sur `5640826`, sur une copie isolée. Exécutés : le format et le lint du programme, du paquet de fuzzing et de l'invité, les 411 tests avec 7 ignorés, la page du playground, le client de référence avec le TypeScript SDK 1.32.2 sur les deux transports, les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme avant, l'exécution aléatoire profonde avec la graine 1797887994 sur 20,000 tours, 181 s de fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget, le démarrage à froid et le paquet. Repris d'une exécution antérieure : rien. Sautés : deux parties de deux tests du genre `case-folding` dans les tests et dans ceux avec la bibliothèque standard de macOS, parce que le système de fichiers de cette machine distingue les majuscules des minuscules ; et Miri et Loom, qui n'ont rien à vérifier. Incomplet : rien. Une exécution de `full` sur `01534a7` a échoué dans les tests avec la bibliothèque standard de macOS, parce que le test de la bibliothèque préparée a trouvé le dossier pour cette cible à côté de celui de l'hôte ; depuis, le test regarde dans chaque dossier avec le substitut. Les commandes du README n'ont pas été relancées pour cette version.

Le relecteur a dit de publier `5640826` ; ses constats figurent plus haut. Il y a exécuté la suite avec 411 réussis et 7 ignorés, le test d'un dossier échangé contre un lien trois fois sur trois, les cas de F6 identiques dans les quatre états, et a fait passer au rouge la mutation qui parcourt pour chaque lecture relative ; 80 modules relatifs derrière l'interface ont pris 21 ms là où `01534a7` prenait 22 ms, et 24 ms avec cette mutation, si bien que F6 a coûté 2 à 3 ms pour chaque enregistrement avec beaucoup de modules jusqu'à ce que F7 soit fermé. Un membre d'un workspace, les crates derrière l'interface et les messages de cargo n'ont été vérifiés par le relecteur qu'à travers les tests.

Sur un Mac avec Apple M5 Max (macOS 27.3), l'agent « Rusterpret Debugger » a exécuté le candidat quatre fois (`research/2026-12-21-0.1.29/mac-ff1499e/`, `mac-01534a7/`, `mac-7ed0198/`, `mac-5640826/`). Sur `ff1499e` : sans l'interface, dix réponses étaient les mêmes octets que celles de la 0.1.28 installée, une page, une bibliothèque locale et un crate ont répondu comme cargo après un changement dans le même processus, et un texte `<toolchain>/…` d'une page est revenu tel qu'il était écrit ; derrière l'interface, un diagnostic avec une ligne de la bibliothèque et un panic dans `core` et `alloc` ont nommé `<toolchain>/…`, aussi avec le cache sous `/tmp` face à `/private/tmp` et avec un second nom de la toolchain, et aucun des 60 fichiers du dossier avec le substitut n'a nommé la vraie toolchain. Sur `5640826`, pour la première fois sans aucun test laissé de côté à la main, avec `RUSTERPRET_TEST_SKIP` seul : sur 418 tests, 303 sont passés en entier, 9 avec une partie laissée de côté, 78 ont été laissés de côté par leurs genres, 28 ignorés, aucun n'a échoué ; les 807 ports d'écoute sont tous restés dans la plage attribuée à cette machine. Non vérifié sous macOS : un lien hors du dossier servi derrière lequel se trouve ou ne se trouve pas un dossier nommé `<toolchain>` (F6) ; sous Linux, le relecteur et un test le vérifient. Une toolchain derrière un lien n'a pas été exécutée sous Linux ; le Mac en a vérifié un second nom.

### Publication de la 0.1.29

Publié le 2026-12-21 : le commit `04e5c9d` avec le tag `v0.1.29` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.29 sur crates.io. Tout a été poussé et publié depuis la machine Linux, chaque étape de la procédure comme une commande à part : `main` et le tag ont été poussés et relus depuis le serveur avant que le crate soit publié. L'inscription au MCP Registry est l'étape du coordinateur.

Ensuite l'installation a été lancée comme un utilisateur la lance, hors du checkout, sous Linux (`research/2026-12-21-0.1.29/publication/`). Des exécutions isolées, non une mesure :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.29 depuis crates.io dans un répertoire vide (`--root`) en 18.2 secondes, la compilation 16.4 secondes. Le premier démarrage de la commande installée a pris 16.5 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après une modification.
- Une mise à jour : la même ligne, lancée pour un répertoire qui contenait `rusterpret` 0.1.28, l'a remplacé par la 0.1.29 en 15.6 secondes. Avant, la 0.1.28 servait `hello.rs` avec `42` ; après, le premier démarrage a préparé la bibliothèque standard de la 0.1.29 et a affiché son adresse après 14.8 secondes, et la 0.1.29 a servi `42`. Le dossier de la 0.1.28 est resté dans le dossier de cache à côté du nouveau, avec 101 MB chacun.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, la toolchain avec les sources de la bibliothèque standard (1.5 GB) et `rusterpret` 0.1.29 en 38.4 secondes, la compilation 15.1 secondes. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 17.4 secondes ; la commande a servi `42`, et `48` après une modification.
- Un clone neuf du dépôt, à `04e5c9d` avec le tag `v0.1.29` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 411 réussis et 7 ignorés, en 179.2 secondes.
- Ce qui est nouveau dans cette version, avec la commande installée : une page qui panique dans `alloc` a nommé sans l'interface le vrai chemin de la toolchain et avec elle `<toolchain>/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:29:5`. Le premier démarrage avec l'interface a préparé la seconde bibliothèque en 14.4 secondes, à côté de celle sans l'interface dans le même dossier de cache.

En dehors du magasin propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

- Ajouté après la publication : sur un Mac avec Apple M5 Max (macOS 27.3), l'agent « Rusterpret Debugger » a vérifié la 0.1.29 publiée, installée depuis crates.io avec `--locked`, dont le paquet est l'étiquette `04e5c9d` (`research/2026-12-21-0.1.29/mac-published/`). La première page et son changement ont répondu `41` et `42` dans le même processus. Dans un dossier de cache vide, un démarrage sans l'interface a préparé `0.1.29-2-nightly-2026-11-14-aarch64-apple-darwin`, et un démarrage avec elle le même nom avec `-placed` à côté ; ce démarrage a servi sa première page après 7.6 secondes, un seul démarrage. Une page qui panique dans `alloc` a nommé le chemin réel de la toolchain sans l'interface et `<toolchain>/…` avec elle. Sans liste de tests tenue à la main et avec `RUSTERPRET_TEST_SKIP` seul : sur les 418 tests de l'étiquette, 303 sont passés entièrement, 9 avec une partie laissée de côté, 78 ont été laissés de côté par leurs genres, 28 étaient ignorés, et aucun n'a échoué ; les 807 listeners sont tous restés dans la plage attribuée à cette machine.

### Erreurs de la 0.1.29 et leurs enseignements

- **Un texte remplacé d'après son apparence.** La première forme de la 0.1.29 remettait sans l'interface le vrai chemin dans chaque ligne d'un diagnostic qui commençait comme un emplacement de la bibliothèque. Un `compile_error!` avec une telle ligne dans son message recevait aussi le vrai chemin. La règle : un texte n'est modifié que là où son origine est connue, jamais d'après son apparence ; là où l'origine n'est pas connue, ne rien changer et préparer à la place ce qui est nécessaire.
- **Le texte de cargo n'a pas d'origine.** La deuxième forme remettait le chemin d'après les spans d'un diagnostic. Un crate que le vrai compilateur compile par cargo sans l'interface rend compte par cargo, sous forme de texte fini sans spans, donc la forme ne pouvait pas tenir là ; les deux dossiers de la bibliothèque l'ont remplacée.
- **Une partie prise pour le tout.** Après la publication, le travail sur la mémoire a lu la quatrième arène de l'allocateur comme la mémoire que les processus d'analyse tiennent en plus depuis la 0.1.27. Attendre les threads de la dernière analyse a supprimé la quatrième arène et 20 à 24 MiB, sur une différence d'environ 50 à 80 MiB avec la 0.1.26. La règle : une cause est nommée pour la partie qu'elle explique d'après la mesure, et le reste reste ouvert avec sa taille.

## 0.1.28 (2026-12-21)

La 0.1.28 est la stabilisation après la version de la vitesse et de la mémoire. Elle corrige un ancien défaut qui faisait répondre une page avec l'ancien code d'un crate, ferme ce que la revue de la 0.1.26 a trouvé, et donne aux tests des interrupteurs par genre à la place d'une liste de noms que le passage sur le Mac tenait à la main. Une page qui répondait avec la 0.1.27 répond de même.

### Exactitude : un crate compilé de nouveau n'était pas le crate avec lequel la page répondait, dans les versions telles que publiées

De la 0.1.15, la première version avec des crates, à la 0.1.27. Un processus d'analyse garde les fonctions traduites des crates entre les préparations d'une page, sous le nom de symbole de chaque fonction. Ce nom porte le nom du crate et ce que cargo fait de son paquet, de sa source, de ses features et de son profil, et rien de son contenu. Quand cargo compilait de nouveau un crate sous le même paquet, les mêmes features et le même profil, la page continuait de répondre avec les fonctions traduites avant, jusqu'à ce que le serveur redémarre, et rien ne le disait : une fonction au corps changé, une fonction générique instanciée dans la page, une fonction `#[inline]`, une valeur lue avec `env!`, et un crate derrière un autre crate qui dépend de lui.

Montré avec la 0.1.15, la 0.1.16, la 0.1.17 et la 0.1.27 construites depuis leurs commits, chaque réponse comparée avec `cargo run` du même projet, avec et sans l'interface pareillement (`research/2026-12-21-0.1.28/recompiled/`) :

- **Ancien code :** un crate d'une source de répertoire changé sur place et compilé de nouveau par cargo. cargo ne compile de nouveau un tel crate que lorsque quelque chose qu'il suit a changé, comme une variable que le crate lit avec `env!` (la `description` de son manifeste) ; un changement du seul texte source n'est remarqué par cargo ni nativement ni ici.
- **Nouveau code, non concerné :** une autre version d'un crate par `Cargo.toml` et `Cargo.lock` ; une feature d'un crate activée ; `overflow-checks` et `debug-assertions` du profil désactivés. Pour `opt-level` la page n'a montré de différence dans aucun sens.
- **Pas atteignable :** une dépendance git, `[patch]` et `paths` sont refusés avec 501 avant que rien ne soit préparé.
- **Une bibliothèque locale** était juste depuis la 0.1.17, où elle est arrivée : ses fonctions ne sont pas gardées entre les préparations.

Désormais un processus d'analyse retient pour chaque crate le hachage que le compilateur donne à son contenu, et quand un crate qu'il connaît a un autre hachage, il abandonne ce qu'il gardait pour cette page et traduit de nouveau, comme il le faisait déjà à la limite de sa taille. La graine porte les hachages des crates de la bibliothèque standard de la même façon.

### Ce que la revue de la 0.1.26 a trouvé, fermé

- **Un tube nommé, un socket ou un périphérique qu'une page inclut est refusé aussitôt avec 501,** avec le nom du fichier, là où la préparation attendait jusqu'à sa limite et retenait avec elle toute autre page. Cela vaut pour `include_str!` et `include_bytes!`, pour un fichier de module et pour un fichier de module qui est un lien vers un tel fichier, dans une page, dans une bibliothèque locale et dans un membre du workspace, avec et sans l'interface, et pour un crate derrière l'interface. Le type est lu sur le descripteur ouvert, si bien qu'un fichier échangé contre un tube après la vérification de son chemin est refusé aussi ; un fichier est ouvert sans attendre (`O_NONBLOCK`), ce qui ne change rien pour un fichier ordinaire, parce qu'une lecture d'un tel fichier n'attend jamais un écrivain. Quand un fichier ne s'ouvre pas, son type vient de ses métadonnées. Un tube qui se trouve seulement à côté des sources ne change rien, un dossier à la place d'un fichier garde le diagnostic du compilateur, et un fichier ordinaire qui ne peut pas être lu garde aussi son diagnostic.
- **Un crate avec `#![feature(…)]`** est nommé comme le crate qui demande une fonctionnalité instable du compilateur, là où le message parlait d'un manifeste et d'une fonctionnalité instable de cargo.
- **Les avertissements d'une page à qui l'on redemande tout une fois** sont imprimés une fois.

### Les tests : des interrupteurs par genre

Le passage sur le Mac avait laissé de côté 90 tests par une liste de noms, certains pour la plateforme et beaucoup par le choix de celui qui l'a lancé. Les tests qui ont besoin de plus que des pages ordinaires, HTTP et MCP portent maintenant leurs genres, 17 genres sur 73 tests, et `RUSTERPRET_TEST_SKIP` désactive des genres. Seuls les tests la lisent, jamais le programme. Un test qui est désactivé, ou dont le terrain manque, écrit une ligne avec son genre ; `testctl.py` les rapporte comme sautés, par genre et au total, ne reprend aucun résultat antérieur dans un passage avec d'autres interrupteurs, et ne démarre rien quand la variable nomme un genre qui n'existe pas.

`measure.py` dépose une marque de sa mesure dans le dossier que nomme `RUSTERPRET_MEASURE_MARKS` et attend tant que la marque d'une autre mesure nomme un processus qui tourne encore ; demandé par un autre projet qui mesure sur la même machine.

### Le prix, et ce qui reste ouvert

- **Une page après qu'un crate a été compilé de nouveau est traduite à neuf,** avec la graine, une fois : 93 à 120 ms pour la préparation de la page après le changement là où la 0.1.27 prenait 18 à 23 ms avec l'ancien code, cinq démarrages chacune, et le temps que prend cargo pour le crate s'y ajoute avec les deux..
- **Sans l'interface cargo compile lui-même un crate,** et un crate qui inclut un tube nommé y attend, comme nativement, jusqu'à `--cargo-limit`, et reçoit un 503 pour réponse.
- **Quatre clients sur quatre pages tiennent plus de mémoire dans leurs processus d'analyse qu'avec la 0.1.26, et pas seulement plus tôt :** sur 100,000 préparations chacun, à tour de rôle, 348.2 à 359.2 MiB de mémoire anonyme en médiane des 50,000 dernières là où la 0.1.26 tient 287.9 à 301.4 MiB, 19 à 21 pour cent de plus. Dans deux ou trois des quatre processus d'analyse de la 0.1.27, l'allocateur de glibc garde une quatrième arène de threads, qu'aucun processus de la 0.1.26 n'a. La 0.1.27 disait que la cause n'avait pas été trouvée et nommait les 15 pour cent après 20,000 préparations ; le plateau est plus haut. Une limite de deux arènes pour le processus d'analyse (`MALLOC_ARENA_MAX=2`) a été mesurée à tour de rôle contre le candidat : 182.1 et 194.1 MiB là où le candidat tenait 320.5 et 295.7 MiB et la 0.1.26 308.4 et 264.9 MiB, sur 50,000 préparations chacun, et la requête après un enregistrement plus lente de 0.14 à 0.20 ms en médiane sans pause, dans chaque tour ; elle n'est pas retenue (`research/2026-12-21-0.1.28/arena/`). Sans l'interface un processus d'analyse a l'environnement du serveur, de sorte qu'un opérateur qui démarre le serveur avec `MALLOC_ARENA_MAX=2` y obtient cette limite ; derrière l'interface le processus d'analyse démarre avec un environnement vidé et ne l'obtient pas.
- Un lien qui ne mène nulle part reçoit derrière l'interface le diagnostic du compilateur (500), et aucun test ne le demande.

### Pas encore pris en charge dans la 0.1.28

- Ce que liste la 0.1.27.

### Tests

- La suite compte 411 tests là où la 0.1.27 en comptait 402 : 404 tournent dans `quick`, et sept y sont ignorés comme avant. Nouveaux : un crate compilé de nouveau, comparé avec `cargo run` sans l'interface, avec elle et avec un membre du workspace, qui répond avec l'ancien code avec la 0.1.27 ; une page, un module, un lien vers un module, une bibliothèque locale et un membre qui incluent un tube nommé, un socket, `/dev/full`, `/dev/zero` ou un tube sans droit de lecture, avec et sans l'interface, chacun en moins de 5 secondes ; un fichier échangé contre un tube après la vérification de son chemin ; un crate derrière l'interface qui inclut un tube, et un autre qui l'a seulement à côté de lui ; le nom d'un crate avec `#![feature]` ; les avertissements d'une page à qui l'on redemande une fois ; et le gardien des interrupteurs par genre.
- Mutations : sans la remise à zéro du stock, le test d'un crate compilé de nouveau passe au rouge ; sans la vérification du type sur le descripteur, le test de l'échange passe au rouge ; sans la vérification des genres dans `testctl.py`, le test gardien passe au rouge. Les mutations du relecteur sur l'ouverture bloquante, sur `told` et sur `#![feature]` sont rouges aussi ; une du relecteur, un lien compté comme fichier spécial, reste verte, parce qu'aucun test ne demande un lien qui ne mène nulle part derrière l'interface.

### Mesuré

Chaque phase de `measure.py` a tourné contre la 0.1.27 telle qu'installée depuis crates.io, sur le programme de `d3e909d`, sur un AMD Ryzen 9 3950X, et chaque attente d'une machine au repos a atteint son seuil. Les tables sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **La requête après une modification est aussi rapide qu'avec la 0.1.27 :** 6.110 à 6.256 ms en médiane pour 7 lignes à côté de 6.109 à 6.205 ms, 35.573 à 35.818 ms pour 196 lignes à côté de 35.719 à 35.914 ms, trois exécutions chacune ; pour un module de 101 lignes plus haute de 0.1 à 0.2 ms.
- **Une page après qu'un crate a été compilé de nouveau** est préparée en 93 à 120 ms là où la 0.1.27 prenait 18 à 23 ms et répondait avec l'ancien code.
- **La mémoire de quatre clients sur quatre pages sur 100,000 préparations,** mesurée à tour de rôle pour la 0.1.26 et la 0.1.27, est plus haute de 19 à 21 pour cent avec la 0.1.27 ; la 0.1.28 en tient à peu près autant que la 0.1.27.
- **Une limite de deux arènes** tiendrait environ 40 pour cent de moins et a rendu la requête après un enregistrement plus lente de 0.1 à 0.2 ms en médiane ; elle a été laissée de côté.
- **Le programme est plus grand de 22,280 octets :** 2,674,800 octets à côté de 2,652,520 pour la 0.1.27 telle qu'installée.

### Ce que la revue a trouvé dans les candidats de la 0.1.28

Un agent de l'équipe qui n'a pas écrit le code a vérifié `8cb73fa` et sa différence `d3e909d` (branche `review-0.1.28`, `research/2026-12-21-0.1.28-review/` sur celle-ci) :

- **F4, un fichier de module qui est un tube nommé ou un périphérique attendait sans l'interface** jusqu'à la limite, 503 après 8 et 11.7 secondes, avec `#[path = "pipe"] mod inner;`, `mod link;` avec un lien vers un tube, et un lien vers `/dev/full`, que le compilateur lisait sans fin. Le chargeur donnait au compilateur une erreur pour un tel fichier, et l'analyseur syntaxique du compilateur lisait alors le fichier lui-même avec `std::fs::read` pour formuler son diagnostic. Ainsi depuis la 0.1.27, et pas nouveau ; derrière l'interface le chargeur donnait déjà un texte avec `compile_error!`. Fermé dans `d3e909d` : le chargeur donne ce texte aussi sans l'interface.
- **Un fichier qui ne s'ouvrait pas était jugé sur son numéro d'erreur.** Sous Linux un socket échoue avec `ENXIO`, ce qui était connu ; sous macOS avec `EOPNOTSUPP` (102), et un socket à la place d'un module y répondait 500, trouvé par le passage sur le Mac. Un périphérique ou un tube sans droit de lecture répondait 500 sous Linux. Fermé dans `d3e909d` : le type vient des métadonnées du même chemin.
- Lu dans le code et laissé : la course entre une ouverture échouée et la lecture des métadonnées, pendant laquelle un autre fichier pourrait prendre la place, ne peut changer que la formulation du refus.

### Vérification de la 0.1.28

`testctl.py full` est passé sur `3f7c208`, sur une copie isolée ; son programme est celui de `d3e909d` avec le numéro 0.1.28. Exécutés : le format et le lint du programme, du paquet de fuzzing et de l'invité, les 404 tests avec 7 ignorés, la page du playground, le client de référence avec le TypeScript SDK 1.32.2 sur les deux transports, les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme avant, l'exécution aléatoire profonde avec la graine 1797861943 sur 20,000 tours, 181 s de fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget, le démarrage à froid et le paquet. Repris d'une exécution antérieure : rien. Sautés : deux parties de deux tests du genre `case-folding` dans les tests et dans ceux avec la bibliothèque standard de macOS, parce que le système de fichiers de cette machine distingue les majuscules des minuscules ; et Miri et Loom, qui n'ont rien à vérifier. Incomplet : rien. `quick` est passé sur `ad49497` et sur `d3e909d`. Les commandes du README n'ont pas été relancées pour cette version.

Un agent de l'équipe qui n'a pas écrit le code a vérifié `8cb73fa` et le delta `d3e909d` (branche `review-0.1.28`) et a dit de publier `d3e909d` ; ses constats figurent plus haut. Il a exécuté la suite sur `d3e909d` avec 404 réussis et 7 ignorés, a montré l'ancien code de la 0.1.27 dans 12 cas sur 12 d'un crate compilé de nouveau et le candidat juste avec et sans l'interface, et a fait passer au rouge les mutations qu'il a demandées : la remise à zéro du stock retirée, une ouverture bloquante, la vérification du type, `told` et le message de `#![feature]`. Une mutation reste verte : un lien compté comme fichier spécial, parce qu'aucun test ne demande un lien qui ne mène nulle part derrière l'interface ; un tel lien y reçoit un 500 pour réponse. Sa mutation qui laisse les hashes des crates hors de la graine est équivalente. Ouvert selon son rapport : la course entre l'ouverture et stat n'est lue que dans le code ; le nom d'un fichier refusé est écrit une fois `pipe` et une fois `sub/../pipe`.

Sur un Mac avec Apple M5 Max (macOS 27.3), l'agent « Rusterpret Debugger » a exécuté le candidat deux fois (`research/2026-12-21-0.1.28/mac-8cb73fa/`, `mac-d3e909d/`), pour la première fois sans liste de tests laissés de côté à la main et sans `RUSTERPRET_TEST_SKIP`. Sur `8cb73fa` : un crate compilé de nouveau a répondu comme cargo par les deux voies et dans le workspace, 340 sur 410 listés sont passés en entier, 7 sur 8 tests avec un tube nommé que son lanceur avait laissés de côté auparavant sont passés, et un a échoué : un socket à la place d'un module a répondu 500, ce que corrige `d3e909d`. Sur `d3e909d` : ce socket a répondu 501 en 3.76 ms sans et en 3.72 ms avec l'interface, et 200 avec la nouvelle valeur après le retour du module, dans le même serveur ; sur 411 listés, 313 sont passés en entier, 2 avec une partie sur `/proc` laissée de côté, aucun n'a échoué, 28 ignorés, 68 laissés non vérifiés avec une raison par sa sélection, parmi eux le test des modules qui sont des tubes, des sockets ou des périphériques ; les 815 ports d'écoute sont tous restés dans la plage attribuée à cette machine. Un fichier de module qui est un tube nommé sans l'interface n'a pas été essayé sur un Mac.

### Publication de la 0.1.28

Publié le 2026-12-21 : le commit `bbc9418` avec le tag `v0.1.28` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.28 sur crates.io. Tout a été poussé et publié depuis la machine Linux, chaque étape de la procédure comme une commande à part : `main` et le tag ont été poussés et relus depuis le serveur avant que le crate soit publié. L'inscription au MCP Registry est l'étape du coordinateur.

Ensuite l'installation a été lancée comme un utilisateur la lance, hors du checkout, sous Linux (`research/2026-12-21-0.1.28/publication/`). Des exécutions isolées, non une mesure :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.28 depuis crates.io dans un répertoire vide (`--root`) en 19.4 secondes, la compilation 17.2 secondes. Le premier démarrage de la commande installée a pris 15.0 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après une modification.
- Une mise à jour : la même ligne, lancée pour un répertoire qui contenait `rusterpret` 0.1.27, l'a remplacé par la 0.1.28 en 15.0 secondes. Avant, la 0.1.27 servait `hello.rs` avec `42` ; après, le premier démarrage a préparé de nouveau la bibliothèque standard et a affiché son adresse après 16.0 secondes, et la 0.1.28 a servi `42`. Le dossier de la 0.1.27 est resté dans le dossier de cache à côté du nouveau, avec 101 MB chacun.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, la toolchain avec les sources de la bibliothèque standard (1.5 GB) et `rusterpret` 0.1.28 en 36.9 secondes, la compilation 15.0 secondes. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 17.6 secondes ; la commande a servi `42`, et `48` après une modification.
- Un clone neuf du dépôt, à `bbc9418` avec le tag `v0.1.28` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 404 réussis et 7 ignorés, en 164.1 secondes.
- Ce qui est nouveau dans cette version, avec la commande installée : une page qui inclut un tube nommé avec `include_str!` a reçu sans l'interface 501 et le nom du fichier après 0.024 secondes.

En dehors du magasin propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

- Ajouté après la publication : sur un Mac avec Apple M5 Max (macOS 27.3), l'agent « Rusterpret Debugger » a vérifié la 0.1.28 publiée, installée depuis crates.io avec `--locked`, dont le paquet est l'étiquette `bbc9418` (`research/2026-12-21-0.1.28/mac-published/`). Avec et sans l'interface, la première page, son changement et un changement d'un crate local ont répondu `41`, `42` et `43` dans le même processus, comme le fait cargo. Le test d'un crate compilé de nouveau, le test des documents et le test de l'installeur sont passés. Sans `RUSTERPRET_TEST_SKIP` et sans liste de tests tenue à la main : sur les 411 tests de l'étiquette, 315 sont passés entièrement, 2 sont passés avec une partie sur `/proc` laissée de côté, 28 étaient ignorés, 66 ont été laissés de côté par la sélection de la machine de vérification après une lecture de leur source, et aucun n'a échoué ; les 841 listeners sont tous restés dans la plage attribuée à cette machine. Non vérifié sous macOS : le test des modules qui sont des tubes, des sockets ou des périphériques, et un fichier de module qui est un tube nommé sans l'interface. Les 66 laissés de côté sont l'objet de la prochaine exécution : 55 d'entre eux portent déjà un genre, et la 0.1.29 en donne un aux 11 autres.

### Erreurs de la 0.1.28 et leurs enseignements

- **Une supposition sur la mémoire écrite comme un constat.** Après un passage de 20,000 préparations, le travail sur la 0.1.28 disait que la 0.1.27 atteint le même plateau plus tôt. 100,000 préparations à tour de rôle montrent un plateau plus haut, avec une quatrième arène de l'allocateur. La règle : une affirmation sur l'endroit où la mémoire s'arrête demande un passage assez long pour que les deux versions se stabilisent, à tour de rôle.
- **Le numéro d'erreur d'une plateforme comme test d'un genre de fichier.** `ENXIO` est ce que Linux donne pour un socket ; Darwin donne un autre numéro. La règle : le genre d'un fichier se lit dans le fichier, pas dans la façon dont une opération sur lui a échoué.

## 0.1.27 (2026-12-21)

La 0.1.27 est la version de la vitesse et de la mémoire sur la feuille de route. Chaque changement qu'elle contient a été mesuré à tour de rôle contre la version d'avant lui avant d'être retenu, et deux pistes que la mesure ne portait pas ont été laissées de côté. Trois changements y sont : un processus d'analyse répond avant que le compilateur démonte sa session, le serveur garde les fonctions de bibliothèque de la graine une fois par processus d'analyse au lieu d'une fois par page, et l'attente du démontage de la dernière analyse est bornée. Avec eux vient la correction d'une ancienne faiblesse : une configuration de cargo pouvait transmettre des réglages de Rusterpret aux processus qu'il démarre. Une page répond comme avec la 0.1.26, et la sortie du serveur garde son texte et son ordre.

### Un processus d'analyse répond avant que le compilateur démonte sa session

Après une analyse propre, le worker envoie le programme préparé depuis `after_analysis`, avant que le compilateur abandonne son contexte global, termine ses diagnostics et achève son thread, ce qui prenait 0.6 à 0.9 ms de chaque préparation. Il ne répond en avance que si la page n'a demandé aucune variable de l'environnement, si la traduction a réussi et si le compilateur ne tient aucun diagnostic mis de côté ni aucune erreur ou bug différé ; sinon il répond comme avant. Il imprime les diagnostics avec leur décompte final (`warning: 1 warning emitted`) avant d'envoyer la réponse, si bien que la sortie du serveur a le texte et l'ordre de la 0.1.26 ; ce que le compilateur écrit pendant le démontage ne peut être, d'après son source, que ce décompte une fois de plus, et n'est pas imprimé. Après le démontage le worker envoie une réponse de clôture. Le serveur rend le worker aussitôt et lit cette réponse de clôture avant de donner au worker sa page suivante, qui attend aussi longtemps que la page aurait attendu dans le tube.

- **Un worker qui se termine pendant le démontage ne coûte d'erreur à aucune autre page.** Si la réponse de clôture ne vient pas, ou dit que le worker a abandonné, le serveur le termine, écrit `the analysis process ended after its last answer (<status>)` dans sa sortie et en prend ou en démarre un autre ; la page suivante est servie comme d'habitude.
- **L'attente du démontage dure au plus une seconde** (`Worker::TEARDOWN`). Un démontage qui ne se termine pas ne coûte plus à la page suivante toute sa limite avec un message disant qu'aucun processus d'analyse ne s'est libéré ; le processus est arrêté, la sortie nomme le démontage, et la page reçoit un nouveau processus d'analyse. Avec `--analysis-limit 1` la page peut encore atteindre le 503 de la limite après cette attente. Trouvé par la revue du premier candidat.

### Le serveur garde la graine une fois par processus d'analyse

Un processus d'analyse démarre chaque page depuis sa graine, environ 973 fonctions de la bibliothèque standard. Jusqu'à la 0.1.26 il les envoyait toutes avec chaque page nouvelle pour lui, et le serveur les gardait pour chaque page comme des fonctions à elle, copiées en profondeur, environ 2.2 MiB par page ; quand une page grandissait d'une fonction de la bibliothèque, le serveur les copiait toutes de nouveau. Un processus d'analyse garde le stock de 16 pages, si bien qu'avec plus de pages à tour de rôle chaque préparation envoyait de nouveau la graine. Désormais le serveur garde la graine de chaque processus d'analyse une seule fois, liée à ce processus par son numéro et par un sceau de sa longueur et un hachage sur les noms, cadres, paramètres, résultats et longueurs de code de ses fonctions, que le serveur recalcule lui-même quand il prend la graine. Une page n'envoie que ce qui va au-delà de la graine, aussi quand elle est nouvelle pour le processus ou a été poussée hors de son stock, et la façon dont un appel trouve sa fonction n'a pas changé. Un programme qui ne correspond pas à ce que tient le serveur n'est pas pris : le serveur l'oublie, écrit `did not fit those the server holds` et demande une fois de plus tout au même processus ; si cela ne correspond pas non plus, la page reçoit un 503 et le processus est terminé. Des hooks pour les tests décident, sur le modèle de la porte, quelle graine prend un nouveau processus et jusqu'où un stock peut grandir ; ils ne fonctionnent que si le serveur lui-même est démarré avec eux.

### Sécurité et exactitude : des réglages de Rusterpret venant de la configuration d'un projet, dans les versions telles que publiées

Trouvé pendant que les hooks de cette version étaient testés, et montré avec la 0.1.26 telle qu'installée ; d'après le code depuis la 0.1.20, où l'environnement que cargo donne à une page est transmis au processus d'analyse. Sans l'interface, une configuration de cargo qui vaut pour le projet, comme `.cargo/config.toml` dans le dossier servi ou au-dessus, pouvait définir des réglages de Rusterpret sous `[env]` : l'adresse de la porte des tests avec l'un de ses interrupteurs, et le processus d'analyse et le compilateur d'un crate se connectaient à cette adresse et attendaient à chaque analyse jusqu'à la limite (503 après 30 s) ; `RUSTERPRET_TARGET`, et la page était analysée pour une autre cible ; les interrupteurs du wrapper qu'appelle cargo, et il travaillait comme derrière l'interface ou avec d'autres dossiers à lui. Un projet cloné d'ailleurs apporte sa configuration avec lui. Derrière l'interface `[env]` était déjà refusé. Désormais une configuration de cargo qui définit sous `[env]` un nom commençant par `RUSTERPRET_`, avec ou sans `force = true`, est refusée avec 501 et le nom, `a name reserved for Rusterpret`, avec et sans l'interface, avant que cargo vérifie le projet. En dessous, chaque réglage de Rusterpret ne compte que s'il n'est pas vide, le serveur les définit lui-même pour cargo, avec sa propre valeur ou une valeur vide, et le processus d'analyse ne les prend que du serveur.

### Le prix, et ce qui reste ouvert

- **Le processus d'analyse d'une page garde de temps en temps un thread à une fréquence plus basse.** Sur le Ryzen 9 3950X des mesures, avec le gouverneur `schedutil`, le nouveau thread que le compilateur démarre pour une analyse atterrit parfois sur un cœur à 2.2 à 2.4 GHz au lieu de 4.3 GHz et y reste, environ 4.5 ms de plus pour une page de 190 lignes. Cela arrive plus souvent depuis que la réponse part avant le démontage ; pourquoi n'a pas été trouvé.
- **Le premier démarrage avec un crate de nombreux fichiers** prend 12 à 15 ms de plus qu'avec la 0.1.25 pour `base64` (21 fichiers), le prix de sa compilation dans un processus propre à Rusterpret depuis la 0.1.26. Un autre allocateur en comble la moitié et rend plus lente la requête après un enregistrement ; il reste.
- **Un démontage qui ne se termine pas coûte à la page suivante environ une seconde** et un nouveau processus d'analyse.
- **Quatre clients sur quatre pages tiennent plus de mémoire dans leurs processus d'analyse,** environ 15 pour cent après 20,000 préparations, par paliers d'environ 19 MiB qui redescendent en partie ; la cause n'a pas été trouvée.
- **Sur la voie qui demande une fois de plus tout,** qu'aucun processus d'analyse sans défaut n'atteint, les avertissements d'une page sont imprimés deux fois.
- Ce que la 0.1.26 laissait ouvert reste ouvert : le tube nommé, la `description` périmée d'un crate, le message sur `#![feature]`.

### Laissé de côté après mesure

- **Un chemin canonique par analyse, et aucune marque dans le chargeur d'un crate :** aucun gain mesurable à tour de rôle avec la 0.1.26.
- **Un autre allocateur (jemalloc), mesuré dans une copie de laboratoire :** le compilateur d'un crate aussi rapide que le vrai pour `strsim` et à mi-chemin pour `base64`, le processus d'analyse avec 47 pour cent de mémoire en moins, et la requête après un enregistrement plus lente de 1.5 à 1.8 ms.
- **Un nouveau processus d'analyse après un certain nombre d'analyses ou à partir d'une taille :** le processus d'analyse ne grandit pas sur 3,000 préparations, si bien qu'il rendrait environ 11 MiB et ferait de la requête suivante une requête à froid.
- **Les réglages de l'allocateur de glibc :** chacun de ceux qui économisent de la mémoire a rendu plus lente la requête après un enregistrement, de 1 à 6 ms avec 24 pages.

### Ce que la revue a trouvé dans les candidats de la 0.1.27

Un agent de l'équipe qui n'a pas écrit le code a vérifié `8301d98`, sa différence `6480c9c`, puis `6992aa6` et sa différence `3da49fa` (branche `review-0.1.27`, `research/2026-12-21-0.1.27-review/`) :

- **F1, un démontage qui ne se terminait pas coûtait à une autre page toute sa limite,** dans le premier candidat : la requête suivante attendait la réponse de clôture avec tout le temps dont elle disposait et recevait ensuite `no analysis process became free`. Fermé dans `6480c9c` avec la limite d'une seconde et une ligne qui nomme le démontage.
- **Un mutant équivalent :** la vérification dans `Frontend::answer` de ce qu'une page avait demandé une variable de l'environnement ne pouvait jamais se déclencher, parce que la compilation s'arrête avant. Elle a été retirée.
- **F2, la graine d'un processus d'analyse vivant était poussée dehors,** dans le deuxième candidat : un processus trouvé mort était terminé sans abandonner sa graine, les entrées mortes restaient, et la plus ancienne, celle d'un processus encore vivant, était abandonnée à leur place. Sa page suivante se voyait demander tout, avec une ligne dans la sortie, bien que rien de faux n'ait été envoyé ; la réponse était juste. Fermé dans `3da49fa` : la graine part partout où un processus est terminé.
- **F3, une page à qui l'on redemandait recevait un 503 quand le démontage de sa première réponse échouait,** dans le deuxième candidat. Fermé dans `3da49fa` : cette voie attend comme toute requête, au plus une seconde, puis prend un nouveau processus.
- Lu dans le code et laissé : sur cette voie qui redemande, les avertissements de la page sont imprimés deux fois. Sans défaut dans un processus d'analyse elle n'est pas atteinte.

### Pas encore pris en charge dans la 0.1.27

- Une configuration de cargo qui définit sous `[env]` un nom commençant par `RUSTERPRET_` est refusée ; ces noms sont réservés.
- Avec `--analysis-limit 1` une page qui suit un démontage qui ne se termine pas peut atteindre le 503 de la limite.
- Ce que liste la 0.1.26.

### Tests

- La suite compte 402 tests là où la 0.1.26 en comptait 389 : 395 tournent dans `quick`, et sept y sont ignorés comme avant. Nouveaux, pour la réponse avant le démontage : la sortie entière du serveur, sortie standard et erreur standard dans un seul tube, pour une page avec un avertissement et une sans, deux requêtes l'une après l'autre, un enregistrement et deux de plus, ligne pour ligne celle de la 0.1.26, ce qui réussit avec la 0.1.26 telle que publiée ; un processus d'analyse que la porte termine après sa réponse, par `abort` et par une panique, après quoi la requête suivante est servie par un nouveau ; et un démontage que la porte ne laisse jamais se terminer, après quoi une autre page répond en environ une seconde et la sortie nomme le démontage.
- Nouveaux, pour la graine : 20 pages en trois tours, plus qu'un processus d'analyse n'en garde, sans et avec l'interface, chaque réponse comparée avec le même fichier exécuté nativement, et la graine envoyée une fois ; deux processus d'analyse avec des graines différentes, chacune envoyée une fois et jamais mélangées ; un processus qui envoie par rapport à une graine que le serveur ne tient pas pour lui, à qui l'on redemande tout une fois ; un processus qui change sa graine et le dit, à qui l'on ne redemande jamais ; une graine dont le sceau ne correspond pas à ses fonctions, qui n'est jamais prise ; un stock qui recommence sans la graine ; la graine d'un processus vivant pendant que cinq autres sont tués de l'extérieur ; et une page à qui l'on redemande et dont le premier démontage avorte ou reste bloqué. Le test de la 0.1.3 qui tenait « une page nouvelle pour un processus d'analyse reçoit chaque fonction conservée » tient le nouveau contrat sous un nouveau nom.
- Nouveaux, pour les réglages : un projet dont la configuration définit sous `[env]` l'adresse de la porte et l'un de neuf réglages de Rusterpret, avec et sans `force = true`, avec et sans l'interface : 501 avec les deux noms, les dépendances non préparées, aucun contact avec la porte ; un nom qui commence seulement comme les noms réservés reste celui du projet. Avec la 0.1.26 telle que publiée le premier cas attend 30 s un 503.
- Un test demandait à `rustc` le chemin de la toolchain dans le dossier de travail et dépendait ainsi de l'endroit d'où il était lancé ; il demande maintenant dans le dossier du dépôt.
- Mutations du nouveau code (`research/2026-12-21-0.1.27/seed/mutate-seed.py`, et celles du relecteur dans `research/2026-12-21-0.1.27-review/`) : sur les six du développeur, cinq font passer un test au rouge. La sixième, et deux du relecteur, sont vertes : elles retirent la deuxième couche derrière le refus des noms réservés, qu'aucun test n'atteint depuis que ce refus existe. La couche reste comme précaution et n'est couverte par aucun test.

### Mesuré

Chaque phase de `measure.py` a tourné contre la 0.1.26 telle qu'installée depuis crates.io, sur le programme de `3da49fa`, sur un AMD Ryzen 9 3950X ; chaque changement a été mesuré à tour de rôle avant d'être retenu. Les tables sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **La requête après une modification est plus rapide de 0.4 à 1.3 ms en médiane :** 6.123 à 6.320 ms pour 7 lignes là où la 0.1.26 prend 6.515 à 6.869 ms, et 35.560 à 35.962 ms pour 196 lignes à côté de 36.825 à 37.214 ms, trois exécutions chacune. Mesuré à tour de rôle avec une pause avant chaque enregistrement, comme pendant qu'un développeur lit, le p95 de 190 lignes est passé d'environ 19.1 à 12.7 ms.
- **Une page nouvelle pour un processus d'analyse** reçoit sa réponse en 15.1 ms en médiane là où il fallait 19.0 ms, et avec 24 pages enregistrées à tour de rôle une préparation prend 13.3 à 15.3 ms à côté de 16.9 à 17.9 ms ; avec une seule page rien ne change.
- **Le serveur tient un huitième de la mémoire avec de nombreuses pages :** 9.8 à 13.0 MiB de mémoire anonyme avec 24 pages enregistrées à tour de rôle, là où la 0.1.26 tenait 60.4 à 110.0 MiB ; 43.4 MiB à côté de 82.7 MiB après 24 pages modifiées deux fois chacune.
- **Quatre clients sur quatre pages tiennent plus de mémoire dans les processus d'analyse :** 322.1 MiB de mémoire anonyme après 20,000 préparations là où la 0.1.26 tient 279.0 MiB dans la même exécution, par paliers d'environ 19 MiB dans un processus à la fois ; sur 100,000 entre 277.4 et 387.8 MiB. La cause n'a pas été trouvée.
- **Une page après un démontage qui ne se termine pas** répond après 1,039 à 1,056 ms.
- Sur un Mac avec Apple M5 Max la médiane est plus basse dans chaque ligne de la mesure à tour de rôle, la première requête d'une nouvelle page 8.06 → 6.68 ms et 24 pages à tour de rôle 8.54 → 7.07 ms, et le serveur tient 34.8 à 34.9 MiB là où la 0.1.26 tenait 86.0 à 87.2 MiB. Le p95 de 190 lignes sans pause y est plus haut, 5.23 → 5.59 ms.
- **Vu une fois et pas de nouveau :** une requête de 315 ms parmi 1,800, non répétée dans 3,600 de plus.
- **Le programme est plus grand de 41,688 octets :** 2,652,456 octets à côté de 2,610,768 pour la 0.1.26 telle qu'installée.

### Vérification de la 0.1.27

`testctl.py full` est passé sur `18eaea5`, sur une copie isolée. Exécutés : le format et le lint du programme, du paquet de fuzzing et de l'invité, les 395 tests avec 7 ignorés, la page du playground, les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme avant, l'exécution aléatoire profonde avec la graine 1797830907 sur 20,000 tours, 181 s de fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget, le démarrage à froid et le paquet. Repris d'une exécution antérieure : rien. Sautés : la vérification avec le client de référence, qui n'est pas installé sur la machine, alors que l'interface pour les programmes n'a pas changé ; et Miri et Loom, qui n'ont rien à vérifier. Incomplet : rien. Une exécution antérieure sur `dd65886`, avant le refus des noms réservés, est passée aussi. Les commits après `18eaea5` modifient des documents et des relevés ; le programme est celui de `3da49fa`. Les commandes du README ont tourné sur la compilation release de `786a9b9` (`research/2026-12-21-0.1.27/readme/`).

Un agent de l'équipe qui n'a pas écrit le code a vérifié les candidats en deux tours (branche `review-0.1.27`, `research/2026-12-21-0.1.27-review/`) et a dit de publier `6480c9c` puis `3da49fa` ; ses constats sont plus haut. Ce qui a tenu : les réponses de la 0.1.26 et du candidat par HTTP et par l'interface dans les onze cas du développeur et dans les siens, les mêmes au numéro d'un thread près dans le texte d'une panique ; la sortie du serveur en texte et en ordre ; des signaux à un processus d'analyse entre sa réponse et la fin de son démontage, et une tempête de 360 requêtes avec un abandon après chaque réponse ; au tour 2, 485 réponses dans six variantes, parmi elles des stocks limités à 0, 150,000, 300,000 et 500,000 octets, sans différence avec la 0.1.26 ; et le refus des noms réservés dans chaque variante qu'il a essayée. Il a lancé la suite sur `3da49fa` avec 395 réussis et 7 ignorés. Ouvert selon son rapport, dans ses termes : « Aucune mesure de temps ni de mémoire. cargo config get en échec ou lent n'a pas été essayé. La deuxième couche derrière le 501 (M5, O5, O6) n'a pas de test. Dans la voie mixte les avertissements d'une page sont imprimés deux fois (lu, non exécuté ; le développeur le nomme dans le journal des modifications). Le Mac est l'affaire du débogueur. » Après ce rapport le développeur a essayé `cargo config get` en échec (`research/2026-12-21-0.1.27/seed/config/`) : Rusterpret démarre le cargo de la toolchain épinglée par son chemin, si bien qu'un substitut dans le `PATH` ne tourne jamais, et un fichier de configuration que cargo ne peut pas lire aboutit à un 500 sans rien de préparé ; un cargo qui reste bloqué là n'a pas été lancé. La deuxième couche derrière le refus des noms réservés n'est couverte par aucun test.

Une observation du relecteur a été expliquée ensuite : un test échouait dans chacune de ses compilations de mutants, aussi là où la mutation ne pouvait pas le toucher. Le test demandait à `rustc` la toolchain dans le dossier de travail, et les mutants étaient lancés hors du dépôt, où `rustc` est une autre toolchain ; la compilation inchangée échoue de la même façon depuis là. La clé du fichier dans lequel un processus d'analyse garde sa graine est un hachage sur les octets du programme, si bien que deux programmes d'un même numéro de version ne partagent jamais ce fichier : trois programmes qui s'appellent tous 0.1.26 ont écrit trois fichiers dans un même cache (`research/2026-12-21-0.1.27/seed/key.txt`).

Sur un Mac avec Apple M5 Max (macOS 27.3) l'agent « Rusterpret Debugger » a fait trois vérifications (`research/2026-12-21-0.1.27/mac-6480c9c/`, `mac-6992aa6/`, `mac-3da49fa/`). Sur `6480c9c` : les deux tests de la réponse en avance, 56 réponses telles que cargo et la 0.1.26 les ont données, un fichier de module qui manquait puis a été créé a répondu 500 puis 200 dans le même processus, et la suite avec 271 réussis en entier sur 392 listés. Sur `6992aa6` : 40 réponses comme cargo, les neuf nouveaux tests un par un, et la mesure à tour de rôle contre la 0.1.26 telle qu'installée depuis crates.io, qui est dans les benchmarks ; son exécution de la suite ne compte pas comme une recette, parce que le lanceur qui garde les ports des tests dans la plage attribuée à cette machine s'est perdu en passant par `/bin/bash`, et deux auxiliaires écoutaient hors de la plage. Sur `3da49fa` : la suite de nouveau, avec chacun des 780 sockets d'écoute dans la plage : 402 listés, 281 réussis en entier, 1 réussi avec une partie laissée de côté, 2 ont annoncé ok avec leur corps laissé de côté parce que `mkfifo` était remplacé, 28 ignorés, 90 laissés de côté par les règles de la machine de la vérification, aucun n'a échoué ; et les deux tests de la différence ont réussi. L'état final change un oracle d'un test après `3da49fa` et n'a pas tourné sur un Mac.

### Publication de la 0.1.27

Publié le 2026-12-21 : le commit `355c065` avec le tag `v0.1.27` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.27 sur crates.io. Tout a été poussé et publié depuis la machine Linux, chaque étape de la procédure comme une commande à part : `main` et le tag ont été poussés et relus depuis le serveur avant que le crate soit publié. L'arbre du commit de la release est celui de `c20f006`, sur lequel `quick` a tourné en entier avant le tag, avec 395 tests réussis et 7 ignorés ; `full` a tourné sur `18eaea5`, qui n'en diffère que par des documents.

Ensuite l'installation a été lancée comme un utilisateur la lance, hors du checkout, sous Linux (`research/2026-12-21-0.1.27/publication/`). La vérification quotidienne d'AIDE a lu le disque pendant tout ce temps, si bien que les durées sont des exécutions isolées et non une mesure :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.27 depuis crates.io dans un répertoire vide (`--root`) en 17.1 secondes, la compilation 15.4 secondes, à une charge de 5.6 au début. Le premier démarrage de la commande installée a pris 15.2 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le changement de `6 * 7` en `6 * 8`. La commande installée fait 2,652,520 octets, 64 de plus que la compilation dans le checkout ; cela n'a pas été examiné.
- Une mise à jour : la même ligne, lancée pour un répertoire qui contenait `rusterpret` 0.1.26, l'a remplacé par la 0.1.27 en 15.8 secondes, la compilation 15.0 secondes. Avant, la 0.1.26 servait `hello.rs` avec `42` ; après, le premier démarrage a préparé de nouveau la bibliothèque standard et a affiché son adresse après 15.6 secondes, et la 0.1.27 a servi `42`. Le dossier de la 0.1.26 est resté dans le dossier de cache à côté du nouveau, avec 101 MB chacun.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), puis `rusterpret` 0.1.27, en 76.3 secondes au total, la compilation 28.5 secondes. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 52.2 secondes, là où la même étape avait pris 18.0 secondes pour la 0.1.26 ; la toolchain venait d'être écrite sur le disque qu'AIDE lisait, et la cause n'a pas été examinée. `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,656,616 octets.
- Un clone neuf du dépôt, à `355c065` avec le tag `v0.1.27` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 395 réussis et 7 ignorés, en 189.0 secondes.
- Ce qui est nouveau dans cette version, avec la commande installée : un projet dont la configuration de cargo définit `RUSTERPRET_TARGET` sous `[env]`, et un autre qui définit `RUSTERPRET_GATE_STOCK` avec `force = true`, ont reçu sans l'interface 501 et le nom réservé ; un projet qui définit un nom à lui a reçu 200. Avec `--api`, les trois ont reçu le 501 pour `[env]` qui y vaut depuis avant. Vingt pages nouvelles pour le processus d'analyse ont été préparées l'une après l'autre, et seule la première a envoyé les fonctions de bibliothèque de la graine : 1,002 fonctions, et 29 pour chacune des autres.
- Ajouté après la publication : la zone `mcp-client`, que `full` a sautée parce que `RUSTERPRET_REFERENCE` n'était pas définie pour cette exécution, a tourné le 2026-12-21 à 07:28 contre la 0.1.27 publiée avec le TypeScript SDK 1.32.2 : 36 vérifications sur chacun des deux transports, toutes réussies (`research/2026-12-21-0.1.27/publication/mcp-client.txt`). Le SDK n'avait pas disparu : les exécutions précédentes nommaient dans cette variable un dossier d'un autre fil, et cette exécution ne l'a pas définie.
- Ajouté après la publication : l'installation sur une machine sans Rust a tourné de nouveau le 2026-12-21 à 09:12, après la fin d'AIDE, sans autre processus au-dessus de 16 pour cent d'un processeur et sous une charge de 4.0 qui baissait depuis l'exécution précédente (`publication/bare-quiet.txt`). Elle a pris 40.6 secondes, la compilation 15.9 secondes et le premier démarrage 18.2 secondes, comme pour la 0.1.26 (18.0 secondes) ; les 52.2 secondes ci-dessus tiennent au disque que lisait AIDE. La commande installée là a 2,656,792 octets.
- Ajouté après la publication : sur un Mac avec Apple M5 Max (macOS 27.3), l'agent « Rusterpret Debugger » a vérifié la 0.1.27 publiée, installée depuis crates.io avec `--locked`, dont le paquet est l'étiquette `355c065` (`research/2026-12-21-0.1.27/mac-published/`). Avec chaque listener des tests dans la plage attribuée à cette machine : sur les 402 tests de l'étiquette, 281 sont passés entièrement, dont les 13 nouveaux un par un et le test des documents, 1 est passé avec une partie laissée de côté, 2 ont signalé ok avec leur corps laissé de côté parce que `mkfifo` était remplacé, 28 étaient ignorés et 90 laissés de côté par les règles de la machine de vérification, aucun n'a échoué. 36 réponses ont concordé avec cargo, avec et sans l'interface, une page a répondu `20` puis `31` après un changement dans le même processus, un fichier de module manquant a donné E0583 et la requête suivant sa création a répondu, et les avertissements sont arrivés complets et dans leur ordre.
- Le MCP Registry est l'étape du coordinateur : le 2026-12-21 à 07:30, la 0.1.27 n'y était pas inscrite, et ce sera noté quand elle le sera.

En dehors du magasin propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

### Erreurs de la 0.1.27 et leurs enseignements

- **Dix démarrages ne portent aucun énoncé sur les valeurs aberrantes.** Les benchmarks de la 0.1.26 disaient de trois préparations lentes après une modification de `Cargo.toml` que la 0.1.25 « n'a aucun démarrage de ce genre parmi ses dix ». Mesurées à tour de rôle, les deux versions en ont ; c'est la machine. La règle : une différence entre deux versions ne s'énonce qu'à partir d'une mesure à tour de rôle.
- **Un test qui n'a jamais déclenché ce qu'il teste.** La première forme du test pour F3 marquait l'échec comme fait au premier événement de la porte, si bien que l'abandon n'était jamais envoyé, et le test réussissait sur le code avec le défaut. L'exécution contre le programme d'avant la correction l'a montré. La règle : un nouveau test pour un défaut tourne une fois contre le programme qui a le défaut, et doit y échouer avec le message propre au défaut.
- **Une couche que personne ne pouvait voir a été gardée jusqu'à ce qu'un test la montre.** Deux vérifications de la graine restaient vertes sous mutation parce qu'une autre vérification se tenait derrière chacune. Chacune a reçu un hook qui désactive l'autre couche et un test à elle.

## 0.1.26 (2026-12-20)

La 0.1.26 ferme ce que la 0.1.24 et la 0.1.25 nommaient comme leur premier point ouvert : derrière l'interface, un crate était compilé par le vrai compilateur, qui lit tout fichier que l'utilisateur peut lire. Désormais Rusterpret y compile lui-même un crate, dans un processus à lui, à partir des seuls fichiers du dossier de ce crate. Avec cela viennent trois choses plus petites derrière l'interface : un crate n'est plus compilé de nouveau à chaque préparation, le texte qu'un programme écrit à l'exécution n'est plus remplacé, et une page n'inclut aucun fichier par un chemin absolu. Sans l'interface rien n'a changé : là, une page répond octet pour octet comme avec la 0.1.25, et un crate est compilé par le vrai compilateur comme cargo le fait.

### Derrière l'interface un crate est compilé à l'intérieur de Rusterpret

- **Le wrapper ne devient plus le compilateur.** Pour un crate, une unité qui n'est pas membre du projet, le wrapper qu'appelle cargo démarre Rusterpret lui-même une fois de plus, avec l'environnement vidé de la 0.1.24 et aucune variable de plus, et ce processus fait tourner le compilateur qu'il contient avec les arguments de cargo et un chargeur lié au dossier du crate. Le chargeur donne les fichiers sous ce dossier, par un parcours qui ne suit aucun lien hors de lui, et les sources de la bibliothèque standard ; pour tout autre fichier le compilateur reçoit le refus de la 0.1.25. Ce que le compilateur écrit, les métadonnées et les notes pour cargo, il l'écrit là où cargo le lui a dit, comme avant.
- **Un crate qui inclut un fichier par le chemin de son manifeste compile de nouveau :** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))`. Le crate porte un substitut pour ce chemin depuis la 0.1.24, et le chargeur trouve maintenant le fichier derrière lui, aussi là où le compilateur a placé le dossier du fichier qui inclut devant le substitut. Pour une page et une bibliothèque locale cela lève la limite que nommait la 0.1.24 : un fichier sous le dossier servi atteint un crate derrière son substitut comme y parvient un fichier qui s'y trouve.
- **Un crate qui demande une variable qu'il ne reçoit jamais n'est pas compilé de nouveau.** Avec `option_env!("HOME")`, `PATH`, `TMPDIR` ou `CARGO_HOME` dans un crate, la 0.1.24 et la 0.1.25 compilaient ce crate et chaque crate au-dessus de lui à chaque préparation derrière l'interface, parce que le compilateur notait pour cargo que la variable n'était pas définie, et cargo l'a. Le compilateur à l'intérieur de Rusterpret retire une telle note quand la variable n'est aucune de celles qu'il reçoit (`CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` et les deux chemins du manifeste) ; une note avec une valeur, et une note pour l'un de ces noms, reste, si bien qu'un crate dont la `description` a changé est compilé de nouveau quand il demande `CARGO_PKG_DESCRIPTION`. La page répond avec l'ancienne valeur jusqu'à ce que le serveur redémarre, avec et sans l'interface et dans la 0.1.25 de même ; c'est un travail ouvert.

### Sécurité et exactitude : ce qu'un crate lisait derrière l'interface, dans les versions telles que publiées

Trouvé par la revue indépendante de la 0.1.24 et montré là avec la 0.1.23 et la 0.1.24 telles qu'installées ; donc depuis la 0.1.15, et montré de nouveau avec la 0.1.25 telle qu'installée par les tests de cette version. Derrière l'interface un crate du cargo home ou d'une source configurée incluait, avec `include_str!` ou `include_bytes!` et un chemin absolu ou `..`, la ligne de commande du compilateur avec les vrais chemins, l'environnement du serveur par `/proc` avec ses secrets et le jeton de l'interface, un fichier d'identifiants dans le cargo home et `/etc/hostname`, et la page donnait la valeur à quiconque la demandait. Il fallait un crate écrit pour cela ; on ne connaissait aucune voie par laquelle un programme derrière l'interface en amène un dans la source. Désormais chacun d'eux ne compile pas, la page répond 500, et aucun octet du fichier n'est dans une réponse ou dans le journal ; la réponse est la même que le fichier soit là ou non.

### Derrière l'interface le texte d'un programme à l'exécution n'est plus remplacé

Depuis la 0.1.23 le remplacement des chemins passait sur ce qu'une page imprimait et sur le texte d'une erreur d'exécution, et une page qui imprimait un chemin deviné du cargo home, de la toolchain ou du dossier du cache recevait en retour le substitut là où la supposition était juste. Depuis la 0.1.24 aucune valeur d'un programme ne porte un tel chemin, si bien que ce remplacement ne cachait rien et ne faisait que confirmer une supposition. Désormais ce qu'une page imprime, le texte d'une erreur d'exécution et son `error.message` reviennent tels que le programme les a écrits, aussi pour un accès refusé à un fichier, où le message nomme le chemin : une supposition juste et une fausse donnent les mêmes octets par `run`, un `GET` et le journal. Les 60 cas de l'inventaire de la 0.1.24 ne portent toujours aucun vrai chemin derrière l'interface, et leurs 64 lignes sont octet pour octet celles de la 0.1.25.

### Derrière l'interface une page n'inclut aucun fichier par un chemin absolu

Un changement de comportement voulu, pour une page et une bibliothèque locale tant que l'interface est active. Chacun de ces cas tournait de la 0.1.18 à la 0.1.25 et est refusé maintenant, avec un texte qui nomme l'issue ; le test de chacun est retourné :

- **Un module ou un `include!` par le chemin absolu d'un fichier du dossier servi,** `#[path = "/…/site/helper/part.rs"]`. Nommez-le par un chemin relatif. Cela ferme le point que la 0.1.25 laissait ouvert : le compilateur cherche un module non déclaré à côté d'un fichier sous le nom que porte le fichier, et à côté d'un fichier nommé de façon absolue il suivait un lien du propriétaire hors du dossier servi, par un lien vers un dossier et `..` jusqu'à n'importe quel nom deux dossiers au-dessus de sa cible. Un fichier nommé de façon relative, il le cherche depuis le dossier vide de la 0.1.25 et ne trouve rien.
- **Un fichier d'un crate par son vrai chemin,** avec `include!`, `#[path]`, `include_str!` ou `include_bytes!`, aussi dans une bibliothèque locale. Nommez-le par son substitut, `<cargo-home>/…` ou `<outside>/…`, qui atteint les crates que le projet utilise. Une page qui essayait un vrai chemin du cargo home apprenait par la réponse si la supposition était juste ; maintenant un chemin juste et un faux reçoivent le même refus.
- **Un fichier hors du dossier servi par un chemin absolu,** et `include_str!` ou `include_bytes!` d'une source de la bibliothèque standard par son vrai chemin, reçoivent aussi ce refus, le même pour un fichier qui existe et pour un qui n'existe pas.
- `include_str!` et `include_bytes!` par le chemin absolu d'un fichier du dossier servi tournent comme avant.

Le refus est décidé d'après le chemin tel qu'il est écrit, avant tout coup d'œil au système de fichiers.

### Le prix, et ce qui reste ouvert

- **Le texte d'un diagnostic est toujours remplacé, donc un chemin deviné qui s'y trouve est confirmé.** Une page qui met un chemin deviné de la toolchain, du cargo home ou du dossier du cache dans un `compile_error!`, ou sur une ligne que le compilateur cite à côté d'une erreur, reçoit en retour le substitut là où la supposition était juste. Le texte doit être remplacé, parce que la bibliothèque standard préparée porte le vrai chemin de la toolchain comme noms de ses fichiers et que le compilateur les affiche. Un test tient l'état ouvert.
- **Le chemin de la toolchain peut être confirmé avec `include!` ou `#[path]`** par un chemin absolu deviné vers les sources de la bibliothèque standard, que le compilateur lit lui-même par ce chemin quand un diagnostic les cite. Les deux points ont une seule racine, et une seule façon de les fermer : une bibliothèque standard préparée dont les fichiers sont nommés par le substitut, avec le vrai chemin remis là où l'interface est désactivée. Cela reconstruit la façon dont la bibliothèque est préparée et demande une mesure à part ; c'est sur la feuille de route après la vitesse et la mémoire.
- **Le numéro du processus du serveur est connu d'un programme,** comme nativement : `std::process::id()` le donne, et le texte d'une panique que personne n'a attrapée nomme le thread. Il n'est pas changé. Puisqu'un crate ne lit plus `/proc`, on ne connaît rien derrière l'interface qui lise un fichier par ce numéro.
- **Le message de cargo sur un crate qui ne compile pas reste sur la machine du serveur,** comme avant ; il nomme le vrai chemin d'un fichier que le crate a demandé.
- **Un crate d'une source qui n'est pas un dossier de fichiers tels qu'écrits,** venant de git, ainsi qu'un script de build ou une macro procédurale, restent refusés comme avant.
- Le chemin du dossier servi n'est pas caché, comme le disait la 0.1.24.

### Ce que la revue a trouvé dans les candidats de la 0.1.26

Un agent de l'équipe qui n'a pas écrit le code a vérifié `881fac0` puis la différence jusqu'à `5d5ea17` (branche `review-0.1.26`, `research/2026-12-20-0.1.26-review/`), et a dit de publier le second et non le premier :

- **Le message d'une erreur confirmait encore un chemin deviné,** dans le premier candidat : une page qui lisait `<guess>/q.txt` à l'exécution, avec le vrai cargo home comme supposition, recevait son propre texte dans le corps et `<cargo-home>/q.txt` dans `error.message`, dans une seule réponse. La première forme reconnaissait une erreur d'exécution à sa classe, et un accès refusé à un fichier a une autre classe. Fermé dans `5d5ea17`, où l'origine décide ; le relecteur a ensuite lancé 96 paires d'une supposition juste et d'une fausse sur 12 opérations et a trouvé les mêmes octets, la supposition mise à part.
- **Un crate lisait `RUSTC_ICE`,** que le premier candidat donnait à son compilateur, et était compilé de nouveau pour cela à chaque préparation. La variable a disparu ; le fichier qu'elle devait empêcher est écrit par un hook que cette voie vers le compilateur n'installe pas.
- **Une mutation est restée verte dans les 53 tests de l'interface :** un chemin absolu avec un substitut à l'intérieur, comme `/etc/<cargo-home>/vendor/…`, atteint le fichier du crate, et aucun test ne le disait. Un le dit maintenant.
- Pas de cette version, et donc dans la 0.1.25 : un tube nommé dans le dossier d'un crate ou dans le dossier servi arrête pour de bon la préparation des dépendances ; après que la `description` d'un crate a changé, la page répond avec l'ancienne jusqu'à ce que le serveur redémarre ; un crate avec `#![feature]` est signalé comme un manifeste qui demande une fonctionnalité instable de cargo. Ce sont des travaux ouverts.

### Pas encore pris en charge dans la 0.1.26

- Derrière l'interface une page et une bibliothèque locale incluent un fichier par un chemin relatif ou par le substitut d'un crate, non par un chemin absolu.
- Derrière l'interface un chemin deviné de la toolchain, du cargo home ou du dossier du cache est confirmé par le texte d'un diagnostic, et le chemin de la toolchain par `include!` ou `#[path]`.
- Ce que liste la 0.1.25, sans son premier point.

### Tests

- La suite compte 389 tests là où la 0.1.25 en comptait 385 : 382 tournent dans `quick`, et sept y sont ignorés comme avant. Nouveaux : un crate derrière l'interface qui inclut ce qui se trouve hors de son dossier, dix cas (la ligne de commande et l'environnement du compilateur par `/proc`, sous deux écritures, un fichier du cargo home avec `..` et derrière le substitut, `/etc/hostname`, un crate qui n'est pas une dépendance par son chemin et derrière le substitut, un lien dans le crate qui mène dehors, et un fichier qui n'est pas du texte pour l'analyseur syntaxique), chacun avec le fichier présent et absent, avec la réponse entière d'un `GET`, de `describe` et de `run` et le journal comparés ; un crate qui inclut un fichier de son propre dossier de trois façons, avec et sans l'interface, à côté de `cargo run` ; un crate qui demande `HOME`, `PATH` et `TMPDIR` sous un crate qui dépend de lui, non compilé de nouveau sur deux changements du manifeste de la page, avec ce que le compilateur note pour cargo lu ; et une supposition juste et une fausse du cargo home, de la toolchain et du dossier du cache dans ce qu'une page imprime, dans une panique, dans sa réponse et dans le chemin d'un fichier qu'elle lit, sur lequel elle s'informe ou qu'elle crée, et du chemin d'un crate dans `include_str!`, `include_bytes!` et `include!`.
- Retournés, parce que le comportement a changé exprès : le crate qui inclut un fichier par le chemin de son manifeste, qui compile maintenant ; le module nommé par le chemin absolu du dossier servi, la bibliothèque locale qui inclut un fichier d'un crate par son chemin absolu, la page qui en inclut un ainsi, et `include_bytes!` d'une source de la bibliothèque standard, qui sont refusés maintenant ; et dans le test de la 0.1.25 le module nommé par un chemin absolu à côté d'un lien, qui tenait l'état ouvert et tient l'état fermé, avec le cas par un lien vers un dossier et `..` ajouté.
- Le test de la frontière d'un crate est ignoré hors de Linux, comme les deux de la 0.1.25.
- Le test qui a échoué une fois sous charge dans la 0.1.25 attend les dépendances avant de demander ; avec une porte tenue 3 s l'ancienne forme a échoué comme elle l'avait fait, la nouvelle réussit.
- Mutations du nouveau code, chacune construite et lancée contre onze tests (`research/2026-12-20-0.1.26/mutations.txt`) : dix, neuf rouges. La verte, le compilateur d'un crate déplacé ou non dans le dossier vide, ne change rien qu'un cas puisse atteindre, et son code a été retiré.
- L'inventaire de la 0.1.24 a tourné de nouveau (`research/2026-12-20-0.1.26/inventory.txt`) : derrière l'interface aucune ligne ne porte le cargo home, la toolchain ou le dossier du cache, et les 64 lignes sont les mêmes octets qu'avec la 0.1.25, bien que le texte d'une exécution ne soit plus remplacé ; sans l'interface 61 lignes sur 62 sont les mêmes, et celle qui diffère porte le numéro d'un processus. Une sonde de 13 valeurs de plus à l'exécution, parmi elles le dossier du manifeste et `file!()` d'une page, d'une bibliothèque locale et d'un crate, trois paniques à l'intérieur de la bibliothèque standard, `current_dir`, `current_exe` et `temp_dir`, n'en porte aucun non plus (`research/2026-12-20-0.1.26/probes/`).

### Mesuré

Mesuré avec `measure.py` dans les deux phases qui atteignent l'analyse derrière l'interface et avec deux scripts pour un projet avec un crate, sur un AMD Ryzen 9 3950X ; les tables sont dans [`BENCHMARKS.md`](BENCHMARKS.md). Le benchmark et les autres phases n'ont pas tourné.

- **Un crate compilé par Rusterpret lui-même coûte à peu près ce que coûtait le vrai compilateur :** autant, dans la dispersion, pour un crate, 12 à 15 ms de plus aux deux bouts pour un plus grand. Derrière l'interface, sans rien du projet compilé, la préparation des dépendances d'un projet avec `strsim` 0.11.1 prend 246 à 257 ms là où la 0.1.25 telle qu'installée prend 237 à 266 ms, et avec `base64` 0.22.1, 6,967 lignes, 264 à 288 ms à côté de 252 à 273 ms ; cinq démarrages par programme à tour de rôle. Après une modification de `Cargo.toml` elle prend 98 à 105 ms dans douze cas sur quinze dans chaque projet, comme avec la 0.1.25 (98 à 107 ms) ; trois de suite dans un démarrage de chaque projet ont pris 135, 432 et 172 ms et 130, 163 et 133 ms, et ce qui les a perturbés n'a pas été trouvé.
- **Un crate qui demande `HOME` ne coûte plus sa vérification à chaque démarrage :** 99 à 114 ms aux sept démarrages après le premier derrière l'interface, là où la 0.1.25 prend 195 à 416 ms ; sans l'interface 101 à 102 ms à côté de 99 à 103 ms. Une seule passe.
- **Par l'interface** la 0.1.26 a été mesurée seule, trois exécutions, comme la 0.1.25, trois heures et demie après elle ; pas de comparaison à tour de rôle. La requête après un enregistrement par l'API HTTP prend 7.237 à 7.622 ms pour une page de 8 lignes là où la passe de la 0.1.25 avait 7.078 à 7.168 ms, et 37.044 à 37.541 ms pour 196 lignes là où elle avait 36.717 à 37.361 ms ; la médiane la plus basse de chaque voie est plus haute de 0.16 à 0.65 ms. Si c'est le programme n'a pas été mesuré ; c'est un sujet de la 0.1.27.
- **Mémoire avec 24 pages, à tour de rôle avec la 0.1.25 :** le serveur garde 82.7 MiB avec les deux après la deuxième édition de chaque page, le processus d'analyse 133.8 MiB à côté de 137.4 MiB.
- **Le programme est plus grand de 14,944 octets** que la 0.1.25 telle qu'installée : 2,610,600 octets à côté de 2,595,656.
- Rien de la 0.1.26 n'a été mesuré sur un Mac.

### Vérification de la 0.1.26

`testctl.py full` a réussi sur `f12c34e`, sur une copie isolée, avec le client de référence (`research/2026-12-20-0.1.26/full-f12c34e.txt`). Exécutés, les dix-sept domaines : format et lint du programme, du paquet de fuzzing et de l'invité, les 382 tests dont 7 ignorés, la page du playground, la vérification avec le SDK TypeScript 1.32.2, les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme avant, l'exécution aléatoire profonde avec la graine 1797802453 sur 20,000 tours, 181 s de fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget pour aucune, le démarrage à froid avec 4 tests en 530 s, et le paquet. Repris d'une exécution antérieure : rien. Sautés : Miri et Loom, qui n'ont rien à vérifier. Incomplet : rien. Aucune planification n'est en place. Une première exécution sur `c1611cb` a échoué dans un seul test, celui des documents, dans deux domaines, parce que la deuxième série des traductions est venue après ce commit (`full-c1611cb.txt`) ; l'exécution ci-dessus est celle sur l'état qui les contient. Les commandes du README ont tourné sur la compilation release de `611725d` (`research/2026-12-20-0.1.26/readme/`). Le programme est dans tout cela celui de `5d5ea17` : les commits suivants changent des tests, des documents et des relevés.

Un agent de l'équipe qui n'a pas écrit le code a vérifié `881fac0` puis la différence jusqu'à `5d5ea17` (branche `review-0.1.26`, `research/2026-12-20-0.1.26-review/`) et a dit de publier `5d5ea17` ; ses constats sont plus haut. Ce qui a tenu, derrière l'interface : 172 cas de ce que lit un crate, huit façons fois sept écritures fois quatre états de la cible, sans contenu et avec les mêmes octets dans chaque état, et les cibles fixes, parmi elles `/proc/self/environ`, `/proc/<server>/environ`, `/etc/hostname`, `credentials.toml` et un autre crate, refusées, alors que la 0.1.25 donnait le contenu dans 30 des cas ; chaque programme que le serveur et ses enfants démarrent, enregistré avec `strace`, avec le secret et le jeton dans l'environnement du serveur seul ; 90 groupes de ce qu'une page et une bibliothèque locale incluent, avec les mêmes octets dans chaque état ; 30 paniques et emplacements et 25 variables à l'exécution sans vrai chemin ; aucun crate compilé de nouveau pour une variable sur trois démarrages et deux changements ; 76 cas d'un crate à côté de `cargo run` dans trois profils ; sans l'interface, 106 réponses sur 107 octet pour octet celles de la 0.1.25, l'autre différant par le numéro de version dans le chemin du cache. Sur ses 13 mutations sur `5d5ea17`, douze ont fait passer un test au rouge ; la treizième a maintenant un test. Il a lancé toute la suite sur `cba37fd`, avec 382 réussis et 7 ignorés. Non vérifié par cet agent : macOS et toute toolchain autre que celle épinglée ; la 0.1.25 telle qu'installée depuis crates.io, parce qu'il a comparé avec une compilation du tag ; un cargo home avec la disposition d'un registre, et des sources depuis git, puisque toutes ses sondes utilisent des sources de dossier ; une toolchain derrière un lien ; une vraie erreur interne du compilateur à l'intérieur de Rusterpret, lue seulement dans le source ; un fichier échangé pendant que le compilateur tourne, les liens physiques, les chemins qui ne sont pas en UTF-8 ; `rusterpret mcp` sur l'entrée standard, le playground et les mesures.

Sur un Mac avec Apple Silicon (macOS 27.3), l'agent « Rusterpret Debugger » a lancé le premier candidat `38c378e` (`research/2026-12-20-0.1.26/mac/`), de façon défensive : un crate d'une source de dossier qui inclut un fichier par le chemin de son manifeste a répondu `42` comme cargo, d'abord compilé depuis un cache vide puis réutilisé ; une panique à l'intérieur a été nommée `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` par HTTP et par l'interface, avec le texte de Rust natif ; une page, un module, un module désigné par un `#[path]` relatif et une bibliothèque locale ont répondu `42` et `43` après une modification dans le même processus, avec et sans l'interface ; et un module désigné par un chemin absolu a été refusé derrière l'interface et a tourné sans elle, comme voulu. Sur les 389 tests, 278 ont réussi entièrement, 1 a réussi sans le pic de mémoire, 2 ont annoncé ok avec leur corps laissé de côté, 28 étaient ignorés et 79 laissés de côté par les règles de la machine de la vérification ; un a échoué, le test des documents, parce que les traductions n'étaient pas encore sur ce commit. Non lancés sur un Mac : la différence de `5d5ea17`, un fichier à l'extérieur du dossier servi ou un crate dans ses états, et les tests de la frontière, qui y sont ignorés.

Ajouté après la publication : le même agent a ensuite vérifié la 0.1.26 publiée sur ce Mac, installée depuis crates.io avec `--locked`, dont le paquet est le tag `7470c3c` et contient donc la différence de `5d5ea17` (`research/2026-12-20-0.1.26/mac-published/`). Neuf paires d'une réponse avant et après une modification ont concordé avec `cargo run`, avec l'interface `42` et `43` dans le même processus. Un crate d'une source de dossier qui inclut un fichier par le chemin de son manifeste a répondu comme cargo, et une panique à l'intérieur a été nommée `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` comme nativement, avec le statut 500 pour un `GET` et dans la réponse de l'interface. Une page, un module, un module désigné par un `#[path]` relatif et une bibliothèque locale ont réussi avec et sans l'interface, et un module désigné par un chemin absolu a été refusé avec elle et a tourné sans elle. Sur les 389 tests du tag, 279 ont réussi en entier, 1 a réussi sans la partie qui lit `/proc`, 2 ont annoncé ok avec leur corps laissé de côté parce que `mkfifo` était remplacé, aucun n'a échoué, 28 ont été ignorés et 79 laissés de côté par les règles de la machine de la vérification ; le test des documents a réussi. Toujours pas vérifié sur un Mac : ce qu'un crate ou une page lit au-delà de ce périmètre défensif.

### Publication de la 0.1.26

Publié le 2026-12-20 : le commit `7470c3c` avec le tag `v0.1.26` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.26 sur crates.io. Tout a été poussé et publié depuis la machine Linux, chaque étape de la procédure comme une commande à part : le tag et `main` ont été poussés et relus depuis le serveur avant que le crate soit publié.

Avant le tag, `quick` a tourné sur l'état final sans rien reprendre : le format et le lint ont réussi et les 382 tests ont réussi avec 7 ignorés, en 285 s à une charge de 12 pendant que d'autres agents compilaient, ce qui laissait 6 s du budget de 300 s pour la page du playground, et ce domaine a été interrompu. Une deuxième exécution a repris les domaines réussis et a lancé seule la page du playground ; elle a réussi en 7.8 s.

Ensuite l'installation a été lancée comme un utilisateur la lance, hors du checkout, sous Linux (`research/2026-12-20-0.1.26/publication/`), pendant que d'autres agents compilaient sur la machine :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.26 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution entière a pris 16.4 secondes, la compilation 14.8 secondes, à une charge de 1.8 au début. Le premier démarrage de la commande installée a pris 15.1 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le changement de `6 * 7` en `6 * 8`. La commande installée fait 2,610,768 octets, 168 de plus que la compilation dans le checkout ; cela n'a pas été examiné.
- Ce qui est nouveau dans cette version, avec la commande installée, dans un projet avec un crate d'une source de dossier. Avec `--api` : un crate qui inclut un fichier par le chemin de son manifeste a répondu 200 avec le fichier ; un crate qui inclut `credentials.toml` du cargo home avec `..`, et un autre qui inclut `/proc/self/environ`, ont répondu 500, et ni la ligne de ce fichier ni un secret de l'environnement du serveur n'étaient dans la réponse ou dans la sortie du serveur. Les trois mêmes sans `--api` : 200 chacun, avec le fichier du crate, avec la ligne du cargo home et avec le secret du serveur, comme le vrai compilateur les compile. Et avec `--api`, une page qui affichait et renvoyait le bon chemin du cargo home l'a récupéré tel qu'elle l'avait écrit, comme elle a récupéré un chemin faux.
- Une mise à jour : la même ligne, lancée pour un répertoire qui contenait `rusterpret` 0.1.25, l'a remplacé par la 0.1.26 en 15.5 secondes, la compilation 14.2 secondes, à une charge de 22.8. Le premier démarrage suivant a préparé de nouveau la bibliothèque standard et a affiché son adresse après 15.0 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.25 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande qu'elle a installée fait 2,610,768 octets.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), que rustup a rendue par défaut, puis `rusterpret` 0.1.26. 38.2 secondes au total, 14.9 secondes pour la compilation, à une charge de 12.3. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 18.0 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,614,896 octets, 4,128 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné.
- Un clone neuf du dépôt, à `7470c3c` avec le tag `v0.1.26` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 382 réussis et 7 ignorés, en 166.2 secondes. Il a tourné une fois.
- Le coordinateur a lu l'état publié : le tag est la pointe de `main`, le crate est en 0.1.26, `server.json` nomme la 0.1.26 en tête et dans le paquet, et le README contient `mcp-name: io.github.LEVOGNE/rusterpret`. Le MCP Registry n'est pas à jour : le 2026-12-20 à 23:30, il listait la 0.1.16 et la 0.1.21, et la 0.1.22 à la 0.1.26 n'y sont pas inscrites. L'inscription est l'étape du coordinateur et sera notée quand elle y sera.
- Au moment où ceci a été écrit, rien de la 0.1.26 publiée n'avait tourné sur un Mac ; la vérification qui a suivi se trouve à la fin de « Vérification de la 0.1.26 ».

En dehors du magasin propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

### Erreurs de la 0.1.26 et leurs enseignements

- **Un refus avait deux formulations, et la formulation disait l'état.** La première forme de la règle pour les chemins absolus répondait à un chemin vers le dossier d'un crate par un texte et à tout autre chemin à l'extérieur par un autre, si bien que le texte distinguait une supposition juste d'une fausse. Le test qui compare une supposition juste et une fausse l'a trouvé dès sa première exécution. La règle : un refus qui dépend de l'endroit où mène un chemin est décidé d'après le chemin tel qu'il est écrit, et a un seul texte pour chaque chemin de son genre.
- **Un changement que rien ne peut observer a été construit puis retiré.** Le compilateur d'un crate a d'abord été déplacé dans le dossier vide de la 0.1.25, comme l'est l'analyse d'une page. cargo nomme chaque fichier d'un crate par son chemin absolu, donc là le compilateur ne cherche rien depuis son dossier de travail, et la mutation sans le déplacement est restée verte. Le déplacement a été supprimé.
- **Une page qui gardait sa réponse a été lue comme un crate qui n'était pas compilé de nouveau.** Le test du crate qui n'est pas compilé de nouveau devait tenir aussi qu'une variable changée que le crate reçoit le fait compiler de nouveau. Le développeur a changé la `description` d'un crate, a vu la page répondre avec l'ancienne, avec et sans l'interface, et a écrit que cargo ne compile pas de nouveau un tel crate. Le relecteur a regardé les fichiers : le crate est compilé de nouveau, et la page garde le crate qu'elle avait jusqu'à ce que le serveur redémarre. Le test tient ce que le compilateur note pour cargo ; la réponse périmée est un travail ouvert. La règle : ce qu'un test n'a pas regardé ne se conclut pas de ce qu'il a vu.

## 0.1.25 (2026-12-20)

La 0.1.25 ferme une voie qu'une page derrière l'interface ouvre d'elle-même, sans crate : quand le chargeur refusait un fichier qu'une page nomme avec `include!` ou `#[path]`, l'analyseur syntaxique du compilateur relisait ce fichier de lui-même et en citait une ligne dans le diagnostic. Elle a été trouvée dans la source du compilateur au début du travail sur les crates, qui étaient prévus pour ce numéro ; les crates, enclos dans un compilateur à l'intérieur de Rusterpret, passent à la 0.1.26, la vitesse et la mémoire à la 0.1.27. Sans l'interface rien n'a changé : là, une page répond octet pour octet comme avec la 0.1.24.

### Sécurité et exactitude : ce que le compilateur lisait de lui-même derrière l'interface, dans les versions telles que publiées

Montré avec la 0.1.16, la 0.1.20 et la 0.1.24 telles qu'installées (`research/2026-12-20-0.1.25/probes/`) ; d'après le code ainsi depuis la 0.1.2, quand est venu le chargeur qui refuse un fichier, sans exécution avec des versions plus anciennes.

- **Une ligne d'un fichier hors du dossier servi.** Une page qui nomme un fichier extérieur par son chemin absolu, `include!("/…/file")` ou `#[path = "/…/file"] mod x;`, recevait le refus du chargeur, puis l'analyseur syntaxique lisait le fichier lui-même (`std::fs::read` après chaque erreur du chargeur) et, quand le fichier n'était pas en UTF-8, citait sa ligne jusqu'au premier octet qui ne l'est pas, avec le numéro de la ligne et la colonne, dans le corps, dans `describe`, dans `run` et dans `evaluate`. Une ligne pour chaque fichier de ce genre, et avec elle le fait qu'un tel fichier existe. Pas dans le journal.
- **Le dossier dans lequel le serveur avait été démarré.** L'analyseur syntaxique et une indication du compilateur résolvent un chemin relatif depuis le dossier dans lequel travaille le processus d'analyse, et c'était le dossier dans lequel le serveur avait été démarré. Un serveur démarré avec `rusterpret serve site --api` depuis le dossier au-dessus montrait, pour `include!("outside/bad.rs")`, la ligne de ce fichier du dossier au-dessus, et pour `include!("outside/names/statemenx.rs")` l'indication « you might have meant to open `outside/names/statement.rs` », les noms des fichiers d'un dossier qui n'était pas servi. Qui démarrait le serveur dans le dossier servi lui-même rencontrait cela pour ce seul dossier.
- **Un lien que le propriétaire a posé dans le dossier servi.** Un module utilisé et non déclaré reçoit l'indication « use `mod x` » quand le compilateur trouve `x.rs` à côté du fichier. Depuis le dossier servi, cela trouvait un lien qui mène dehors, et l'indication disait donc si sa cible existe. Montré avec la 0.1.24, démarrée dans le dossier servi.
- **Le lieu d'un diagnostic dans les données.** Depuis la 0.1.16, `diagnostics` et `error.location` nomment le fichier d'un diagnostic, et il était résolu avec `canonicalize`, qui suit un lien. Un fichier à l'intérieur du dossier servi nommé à travers un lien vers un dossier extérieur, comme dans `#[path = "a/dl/../../present.rs"]`, était placé comme `present.rs` ou comme `<outside>`, selon ce qui se trouvait dehors. Trouvé par la revue indépendante, montré avec la 0.1.24.

Désormais, derrière l'interface :

- le chargeur ne répond jamais à l'analyseur syntaxique par une erreur. Pour un fichier qu'il ne donne pas, il donne un texte source, `compile_error! { "rusterpret: …" }`, le même que le fichier existe, manque, soit un dossier ou ne soit pas du texte, si bien que l'analyseur syntaxique ne lit jamais de lui-même. `include_str!` et `include_bytes!` n'ont pas cette seconde lecture et répondent comme avant ;
- l'analyse travaille dans un dossier vide du cache, `apart` à côté de `locals`, si bien que le compilateur ne trouve rien par un chemin relatif. Un dossier qui ne peut être créé, dans lequel on ne peut entrer ou qui n'est pas vide termine la préparation par un 503 et sa raison, qui ne nomme aucun chemin, et la requête suivante essaie de nouveau ;
- le lieu d'un diagnostic est formé à partir de son seul nom, jamais en suivant un lien ;
- la ligne finale d'un refus, « It was not shown: … », nomme le chemin tel que la page l'a écrit, non le lieu auquel il se résout.

Pour un crate, l'analyseur syntaxique lit comme avant, parce que le vrai compilateur compile toujours un crate ; voir « Le prix, et ce qui reste ouvert ».

### Le prix, et ce qui reste ouvert

- **Un diagnostic sur un fichier refusé nomme ce fichier, ligne 1, colonne 1,** avec la ligne du `compile_error!`, là où il nommait avant la ligne de la page. Un fichier du dossier servi qui n'est pas en UTF-8 est nommé avec l'octet où il se rompt, sans la ligne que citerait le compilateur : nativement, et sans l'interface, le compilateur la cite.
- **L'indication « use `mod x` » n'apparaît plus derrière l'interface** pour un module utilisé et non déclaré. Sans l'interface elle apparaît comme avec cargo.
- **Un module nommé par un chemin absolu indique si un fichier existe à côté de lui.** Quand une page nomme un module par le chemin absolu d'un fichier du dossier servi, `#[path = "/…/site/blog/part.rs"]`, et que ce fichier utilise `linked::x()` sans le déclarer, le compilateur cherche lui-même `linked.rs` et `linked/mod.rs` à côté de lui. À travers un lien posé par le propriétaire qui mène dehors, l'indication dit si sa cible existe ; à travers un lien vers un dossier et `..`, `#[path = "/…/site/a/dl/../../x/part.rs"]`, elle dit si `<two folders above the target of the link>/x/<name>.rs` existe, pour n'importe quel nom que la page écrit. Aucun contenu et aucun nom de fichier. Ainsi dans la 0.1.24 aussi. Un test tient l'état ouvert ; il est prévu pour la 0.1.26, avec le chemin deviné de la 0.1.24, comme un seul sujet : du texte source par un chemin absolu derrière l'interface.
- **Un crate est toujours de confiance.** Tout ce que la 0.1.24 dit sous ce nom reste vrai : un crate du cargo home ou d'une source configurée est compilé par le vrai compilateur avec les droits de l'utilisateur, et il peut inclure tout fichier que cet utilisateur peut lire. Le compiler à l'intérieur de Rusterpret est la 0.1.26.
- `rusterpret serve --api <folder>` affiche l'usage et se termine par 2 ; le dossier vient en premier, comme le dit la ligne d'usage. Ainsi dans la 0.1.24, et aucun document ne montre l'autre ordre.

### Ce que la revue a trouvé dans les candidats de la 0.1.25

Un agent de l'équipe qui n'a pas écrit le code a vérifié `7ae7a8c` (branche `review-0.1.25`, `research/2026-12-20-0.1.25-review/`) et a dit de ne pas publier tant qu'un constat restait ouvert :

- **Le fichier d'un diagnostic disait si un chemin extérieur existe,** nouveau avec le candidat : le texte du refus était le même dans chaque état, mais `diagnostics.items[].file` et `error.location.file` valaient `"l.rs"` tant que la cible d'un lien du propriétaire manquait et `"<outside>"` dès qu'elle existait, et à travers un lien vers un dossier et `..` cela interrogeait n'importe quel chemin à côté des ancêtres de la cible. La cause était `canonicalize` du lieu, que le texte de remplacement rendait atteignable ; la forme plus étroite ci-dessus était ainsi dans la 0.1.24. Les tests ne comparaient que le corps, c'est pourquoi ils ne l'ont pas vu. Fermé dans `60769f1` ; les tests comparent maintenant la réponse entière.
- **Le point ouvert est plus large que ce que le développeur avait écrit :** un bit pour chaque lien avec un nom qui convient, c'était le mot du développeur ; avec un lien vers un dossier, c'est un fichier de n'importe quel nom, comme écrit plus haut.
- Un test échouait seul dans un arbre de travail neuf, parce qu'il demandait le dossier du cache avant qu'un autre test l'ait créé ; ainsi dans la 0.1.24. Il crée maintenant le dossier.

Le coordinateur, qui a lu la différence, a rejeté deux lignes du premier candidat avant la revue : le changement de dossier abandonnait son erreur, et sa condition était morte. Le deuxième candidat changeait de dossier pour le dossier servi, et sa propre sonde d'un lien là a fait basculer la décision vers le dossier vide.

### Pas encore pris en charge dans la 0.1.25

- Derrière l'interface un crate est compilé par le vrai compilateur, qui lit tout fichier que l'utilisateur peut lire.
- Derrière l'interface l'indication « use `mod x` » pour un module qui n'est pas déclaré n'apparaît pas.
- Ce que liste la 0.1.24.

### Tests

- La suite compte 385 tests là où la 0.1.24 en comptait 382 : 378 tournent dans `quick`, et sept y sont ignorés comme avant. Est nouveau ce que le compilateur lit de lui-même derrière l'interface, avec 26 cas, chacun avec le fichier extérieur dans quatre états (manquant, un fichier valide, un fichier qui n'est pas en UTF-8 avec un mot secret, un dossier), comparés sur la réponse entière par `evaluate`, MCP, un `GET`, `describe`, `run` et le journal ; démarré depuis le dossier au-dessus et dans le dossier servi ; des liens d'un fichier et d'un dossier qui mènent dehors ; la même chose pour une bibliothèque locale ; et le dossier vide de l'analyse, refusé avec un fichier dedans. Le test d'un chemin dans un message lit le nouveau lieu.
- Les deux tests de la frontière sont ignorés hors de Linux, comme les quinze de la 0.1.23.
- Mutations du nouveau code, chacune construite et lancée contre les nouveaux tests : dix, neuf rouges (`research/2026-12-20-0.1.25/mutations.txt`) : pas de texte de remplacement ; pas de changement de dossier, sous deux formes ; le dossier non vérifié pour sa vacuité ; le changement vers le dossier servi au lieu du dossier vide ; l'erreur du changement abandonnée ; la ligne finale avec le chemin résolu ; le lieu résolu avec `canonicalize`, pour une page et, trouvé par le relecteur, pour une bibliothèque locale qui ne compile pas. Verte : le refus nommé avec l'erreur du système, ce qui ne change rien qu'un cas atteint, parce que dehors le texte est le même dans chaque état de toute façon. Le relecteur en a construit huit de plus sur `7ae7a8c`, toutes rouges, et trois sur `60769f1`, dont celle pour la bibliothèque locale est restée verte jusqu'à ce que son cas soit dans le test.
- L'inventaire de la 0.1.24, 60 cas qui demandent un lieu ou une variable et deux diagnostics, a été relancé sur le candidat (`research/2026-12-20-0.1.25/inventory.txt`) : derrière l'interface aucune ligne ne porte le cargo home, la toolchain ou le dossier du cache, comme avec la 0.1.24 ; sans l'interface 61 lignes sur 62 sont les mêmes octets qu'avec la 0.1.24, et celle qui diffère porte le numéro d'un processus.

### Mesuré

Mesuré avec `measure.py` dans les deux phases qui atteignent l'analyse derrière l'interface, sur un AMD Ryzen 9 3950X ; les tables sont dans [`BENCHMARKS.md`](BENCHMARKS.md). Le benchmark et les autres phases n'ont pas tourné, parce que rien d'autre n'a changé.

- **Par l'interface,** où tourne le nouveau code, la 0.1.25 a été mesurée seule, trois exécutions, comme la 0.1.24 ; les deux passes sont à trois heures d'écart et ne sont pas une comparaison à tour de rôle. La requête après un enregistrement d'une page de 8 lignes par l'API HTTP prend 7.078 à 7.168 ms là où la passe de la 0.1.24 avait 7.005 à 7.103 ms, de 196 lignes 36.717 à 37.361 ms là où elle avait 36.090 à 36.628 ms, et par l'entrée standard 36.230 à 36.432 ms là où elle avait 37.389 à 39.914 ms. Ce qu'une préparation fait de plus, c'est un changement de dossier et un coup d'œil dans un dossier vide ; si les différences en viennent n'a pas été mesuré.
- **Mémoire avec 24 pages, à tour de rôle avec la 0.1.24 :** le serveur garde 82.7 MiB avec les deux après la deuxième édition de chaque page, le processus d'analyse 136.3 MiB à côté de 134.4 MiB. La phase a tourné sous une charge de 5.8 à 6.4.
- **Le programme est plus grand de 3,320 octets :** 2,595,336 octets à côté de 2,592,016.
- Rien de la 0.1.25 n'a été mesuré sur un Mac.

### Vérification de la 0.1.25

`testctl.py full` a réussi sur `1898f95`, sur une copie isolée, avec le client de référence (`research/2026-12-20-0.1.25/full-1898f95.txt`). Exécutés, les dix-sept domaines : format et lint du programme, du paquet de fuzzing et de l'invité, les 378 tests dont 7 ignorés, la page du playground, la vérification avec le SDK TypeScript 1.32.2, les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme avant, l'exécution aléatoire profonde avec la graine 1797787563 sur 20,000 tours, 181 s de fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget pour aucune, le démarrage à froid avec 4 tests en 560 s, et le paquet. Repris d'une exécution antérieure : rien. Sautés : Miri et Loom, qui n'ont rien à vérifier. Incomplet : rien. Aucune planification n'est en place. Les commandes du README ont tourné sur la compilation release de `55f4e1f` (`research/2026-12-20-0.1.25/readme/`). Le programme est dans tout cela celui de `60769f1` : les commits suivants changent des tests, des documents et des relevés.

Avant cette exécution, `quick` a échoué une fois sur le deuxième candidat, à une charge de 22 pendant que d'autres agents compilaient : `the_folder_of_the_local_libraries_of_a_stopped_analysis_process_is_removed`, un test sans l'interface, attendait une analyse que cargo n'avait pas atteinte au bout de 4.1 s (`research/2026-12-20-0.1.25/red/`). Seul, il a réussi trois fois, `quick` a réussi ensuite, et `full` aussi ; le test doit être durci, voir `CONTRIBUTING.md`. Après `full`, seuls des documents ont changé ; `quick` a réussi sur l'état final avec 378 tests.

Un agent de l'équipe qui n'a pas écrit le code a vérifié les candidats (branche `review-0.1.25`, `research/2026-12-20-0.1.25-review/`) : `7ae7a8c`, avec le verdict de ne pas publier tant que son unique constat restait ouvert, puis la différence jusqu'à `60769f1`, avec le verdict de publier. Ce qui a tenu sur `7ae7a8c`, derrière l'interface, en dehors de ce constat : 25 formes d'inclusion d'un fichier, de `include!` comme expression, item, type et motif, en passant par `include_str!`, `include_bytes!`, `#[path]`, `#[doc = include_str!]`, une macro qui produit le `include!` et `debugger_visualizer`, jusqu'à `global_asm!`, avec cinq écritures d'un chemin à l'extérieur et huit états du fichier, ont donné les mêmes octets par `evaluate`, un `GET`, `describe` et MCP, et aucun mot secret dans une réponse ou dans le journal ; de même avec le serveur démarré depuis le dossier parent, dans le dossier lui-même, par un chemin absolu et avec un lien comme dossier servi ; 19 cas particuliers à chaque démarrage ; 13 cas d'une bibliothèque locale ; `rusterpret mcp` sur l'entrée standard ; une session du playground ; le dossier vide de l'analyse sans droits, comme fichier, comme lien et avec un fichier dedans, chaque fois avec la réponse 503, sans chemin, et 200 une fois la cause disparue ; et sans l'interface, 1,771 réponses octet pour octet celles de la 0.1.24. Sur ses huit mutations, toutes ont fait passer un test au rouge, et sur trois autres sur `60769f1`, deux ; la troisième a maintenant un test. Non vérifié par cet agent : macOS, toute la suite, `full` et les mesures, les crates derrière l'interface, un fichier placé dans le dossier vide entre sa vérification et son utilisation, ce que seul le propriétaire peut faire, les en-têtes des réponses sans l'interface autres que le statut, et la machine virtuelle du playground.

Sur un Mac avec Apple Silicon (macOS 27.3), l'agent « Rusterpret Debugger » a lancé trois candidats, `b359673`, `7ae7a8c` et `60769f1` (`research/2026-12-20-0.1.25/mac/`). Sur chacun, une page, un module, un module désigné par `#[path]` à l'intérieur du projet et une bibliothèque locale ont répondu, avec et sans l'interface, comme `cargo run`, 16 comparaisons, et `41` est devenu `52` après une modification dans le même processus serveur. Sur `7ae7a8c` aussi : deux serveurs avec l'interface sur un même cache ne se sont pas gênés, un serveur démarré depuis le dossier parent avec un chemin relatif a répondu, et un module utilisé mais non déclaré a reçu l'indication de cargo sans l'interface et aucune avec. Sur `60769f1` : le lieu d'une panique et d'un diagnostic dans `error.location` et `diagnostics` était `index.rs` avec la ligne et la colonne de Rust natif, et une page qui est un lien vers un fichier du même dossier a répondu comme en natif. Sur les 385 tests sur `60769f1`, tous relancés, 288 ont réussi entièrement, 1 a réussi sans le pic de mémoire, 6 ont annoncé ok avec leur corps laissé de côté parce que `mkfifo` avait été remplacé, aucun n'a échoué, 27 étaient ignorés et 63 laissés de côté par les règles de la machine de la vérification. Non lancés sur un Mac : un fichier à l'extérieur du dossier servi dans ses états, un lien qui mène à l'extérieur, les deux tests de la frontière, qui y sont ignorés, et le test du dossier vide de l'analyse, qui a été laissé de côté.

### Publication de la 0.1.25

Publié le 2026-12-20 : le commit `9861189` avec le tag `v0.1.25` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.25 sur crates.io. Tout a été poussé et publié depuis la machine Linux, chaque étape de la procédure comme une commande à part : le tag et `main` ont été poussés et relus depuis le serveur avant que le crate soit publié.

Ensuite l'installation a été lancée comme un utilisateur la lance, hors du checkout, sous Linux (`research/2026-12-20-0.1.25/publication/`), pendant que d'autres agents compilaient sur la machine :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.25 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution entière a pris 16.9 secondes, la compilation 14.9 secondes, à une charge de 4.3 au début. Le premier démarrage de la commande installée a pris 14.6 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le changement de `6 * 7` en `6 * 8`. La commande installée fait 2,595,656 octets, 320 de plus que la compilation dans le checkout ; cela n'a pas été examiné.
- Ce qui est nouveau dans cette version, avec la commande installée, un serveur démarré dans le dossier parent du dossier servi. Avec `--api` : `include!` d'un fichier extérieur qui n'est pas de l'UTF-8, par son chemin absolu, a répondu avec l'unique texte du refus et le fichier à la ligne 1 ; `include!` par un chemin qui existe depuis le dossier où le serveur a été démarré, et à côté d'un fichier au nom semblable à cet endroit, a répondu que le fichier ne peut pas être lu, sans ligne et sans nom de fichier ; un module utilisé mais non déclaré, situé dans ce dossier, n'a reçu aucune indication ; et la page a ensuite de nouveau répondu `1`. Le même serveur sans `--api` a cité la ligne du fichier, a nommé `outside/names/statement.rs` et a donné l'indication « use `mod hidden` », comme le compilateur le fait pour cargo.
- Une mise à jour : la même ligne, lancée pour un répertoire qui contenait `rusterpret` 0.1.24, l'a remplacé par la 0.1.25 en 15.9 secondes, la compilation 14.5 secondes, à une charge de 24.0. Le premier démarrage suivant a préparé de nouveau la bibliothèque standard et a affiché son adresse après 15.3 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.24 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande qu'elle a installée fait 2,595,656 octets.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), que rustup a rendue par défaut, puis `rusterpret` 0.1.25. 48.7 secondes au total, 19.3 secondes pour la compilation, à une charge de 13.9. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 17.1 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,599,600 octets, 3,944 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné.
- Un clone neuf du dépôt, à `9861189` avec le tag `v0.1.25` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 378 réussis et 7 ignorés, en 191.1 secondes. Il a tourné une fois.
- Le coordinateur a lu la page du crate sur crates.io : le README qu'elle affiche pour la 0.1.25 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois. Au moment où ceci a été écrit, le MCP Registry listait la 0.1.21 comme version la plus récente ; la 0.1.22 à la 0.1.25 n'y sont pas inscrites. L'inscription est l'étape du coordinateur et sera notée quand elle y sera.
- Le rapport de la revue indépendante, que le commit de la release ne contenait pas, est dans le dépôt depuis le commit suivant (`research/2026-12-20-0.1.25-review/`).
- Au moment où ceci a été écrit, rien de la 0.1.25 publiée n'avait tourné sur un Mac.
- Ensuite, sur un Mac avec Apple Silicon (macOS 27.3), l'agent « Rusterpret Debugger » a installé la 0.1.25 depuis crates.io avec `--locked` ; le paquet est celui du tag `9861189`. Une page, un module, un module désigné par `#[path]` à l'intérieur du projet et une bibliothèque locale ont répondu avec et sans l'interface comme `cargo run`, 16 comparaisons, et `41` est devenu `52` après une modification dans le même processus serveur, huit fois. Une panique a nommé `index.rs:2:5` comme le fait cargo, et un module non déclaré `index.rs:1:21`, aussi dans `error.location` et dans `diagnostics`. Sur les 385 tests du tag, 288 ont réussi entièrement, 1 a réussi sans le pic de mémoire, 6 ont annoncé ok avec leur corps laissé de côté parce que `mkfifo` avait été remplacé, aucun n'a échoué, 27 étaient ignorés et 63 laissés de côté par les règles de la machine de la vérification. Non vérifié là : un chemin hors du dossier servi.

En dehors du magasin propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

### Erreurs de la 0.1.25 et leurs enseignements

- **Un test comparait une partie de la réponse et a manqué la partie qui changeait.** Le test du fichier refusé comparait le corps de la réponse dans quatre états du fichier ; les données à côté, `diagnostics` et `error.location`, portaient le lieu, et le lieu disait l'état. Le relecteur a comparé la réponse entière. La règle : un test qui tient « le même dans chaque état » compare tout ce qu'un client lit, par chaque voie.
- **Une première sonde se tenait là où le cas n'est pas.** La première sonde de l'analyseur syntaxique démarrait le serveur avec un chemin absolu et ne voyait aucune indication qui nomme un fichier ; la même sonde démarrée depuis le dossier au-dessus montrait les noms. Une sonde d'un chemin est lancée depuis chaque dossier dans lequel le serveur peut être démarré.
- **Une correction a déplacé la portée et ne l'a pas terminée.** Le deuxième candidat faisait travailler l'analyse dans le dossier servi, ce dont une question du coordinateur a ensuite montré qu'il suivait un lien du propriétaire. Un changement du dossier depuis lequel le compilateur résout est vérifié aussi contre les liens, pas seulement contre le dossier qu'il quitte.

## 0.1.24 (2026-12-20)

La 0.1.24 ferme ce que la 0.1.23 avait laissé ouvert comme premier point : derrière l'interface, un programme pouvait lire le chemin du cargo home et de la toolchain, qui contiennent le nom de l'utilisateur. Désormais le programme lui-même porte un substitut là où se trouvait un tel chemin, et `option_env!` dans un crate ne trouve rien de l'environnement du serveur. Cela vaut pour une page, pour les bibliothèques locales et pour les crates tels qu'ils sont ; un crate écrit pour lire davantage le peut toujours, voir « Le prix, et ce qui reste ouvert ». Rien n'a changé sans l'interface : là, une page répond octet pour octet comme avec la 0.1.23 et comme `cargo run`. La vitesse et la mémoire, que le plan du 2026-12-15 nommait pour ce numéro, passent à la 0.1.26, parce qu'une voie ouverte dans des versions publiées n'attend pas, et la 0.1.25 est réservée aux crates, voir plus bas.

### Derrière l'interface un programme ne porte aucun lieu hors du dossier servi

- **Le lieu d'une panique à l'intérieur de la bibliothèque standard est `<toolchain>/lib/rustlib/src/rust/library/…`** déjà comme valeur du programme : une page qui attrape la panique avec un hook à elle et lit `Location::file()` reçoit le substitut, et de même toute forme sous laquelle elle le donne. L'analyse écrit le substitut quand elle traduit le lieu.
- **Un crate est compilé de sorte que ses lieux portent le substitut.** `file!()`, le lieu d'une panique dans le crate, aussi dans une fonction générique, `Location::caller()`, une constante et un static construits à partir d'eux commencent par `<cargo-home>/` pour un crate sous le cargo home, dans les deux écritures de ce dossier, celle qui est donnée et celle qui est derrière un lien. Un crate d'une source ailleurs est nommé `<outside>/` et le nom de son dossier. La réponse est les mêmes octets où que se trouve le cargo home, ce qu'un test tient avec deux homes dont les noms diffèrent en longueur.
- **Le dossier de cargo et le fichier des fonctions de bibliothèque gardées sont un par mode.** Un serveur avec l'interface et un sans elle sur le même cache ne lisent pas les résultats l'un de l'autre, même en même temps ; le premier démarrage après un changement de mode compile une fois de plus les crates du projet.
- **Un diagnostic garde ses lignes de code source.** Le compilateur demande la source d'un crate par le nom qu'elle a désormais, et l'analyse trouve le fichier derrière `<cargo-home>` et `<outside>`, pour les dossiers des crates que le projet utilise et pour rien d'autre.

### Sécurité et exactitude : ce qu'un crate et un diagnostic donnaient derrière l'interface, dans les versions telles que publiées

- **Un crate lisait des variables du serveur à la compilation, avec `option_env!`.** Derrière l'interface une page ne reçoit aucune variable du serveur depuis la 0.1.15, mais le compilateur tournait pour un crate avec l'environnement dans lequel cargo tournait : `option_env!("HOME")`, `PATH`, `TMPDIR` et les chemins que cargo et Rusterpret fixent, comme `CARGO_HOME` et le dossier du cache, étaient des valeurs du programme. Montré avec la 0.1.23 telle qu'installée (`research/2026-12-20-0.1.24/inventory/`) ; à partir de la 0.1.15 d'après le code, sans exécution. Aucune autre variable ne passait par `option_env!` : un serveur démarré avec un secret dans une variable à lui et avec `RUSTERPRET_TOKEN` donnait à un crate `None` pour les deux, alors comme maintenant. Un secret n'était lisible que s'il se trouvait dans l'une de ces valeurs. Désormais le compilateur d'un crate reçoit `CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` et les deux chemins du manifeste comme substituts, et rien d'autre ; les variables par lesquelles Rusterpret achemine l'appel en ont aussi disparu.
- **Le texte d'un diagnostic nommait le chemin de la toolchain et du cargo home,** dans `report` de `describe`, dans le corps de `run` et `evaluate` et dans la réponse à un navigateur, tandis que les données à côté, `diagnostics`, portaient les substituts. C'était voulu ainsi dans la 0.1.16, pour garder le texte de la 0.1.15. Un programme pouvait lire le chemin avec une erreur de type faite exprès. Montré avec la 0.1.16, la 0.1.20 et la 0.1.23, chacune telle qu'installée (`research/2026-12-20-0.1.24/text.txt`). Désormais, tant que l'interface est activée, le texte passe par le remplacement de la 0.1.23 et nomme `<toolchain>`, `<cargo-home>` et `<cache>` ; le texte et les données nomment le même fichier, la même ligne et la même colonne. Sans l'interface le texte est celui du compilateur, octet pour octet. C'est un changement de comportement voulu : un programme qui lisait un vrai chemin dans ce texte trouve le substitut.
- **Le chemin d'un crate comme valeur,** le point que la 0.1.23 nommait comme ouvert : fermé comme décrit plus haut. Le test qui tenait l'état ouvert est retourné.

### Le prix, et ce qui reste ouvert

- **Un crate est de confiance, et cette version n'y change rien.** Trouvé par la revue indépendante sur le candidat, et donc vrai dans chaque version depuis la 0.1.15 : un crate du cargo home ou d'une source configurée est compilé par le vrai compilateur, avec les droits de l'utilisateur qui fait tourner le serveur, et rien ne borne les fichiers que lit ce compilateur. Un crate écrit pour cela inclut, avec `include_str!` ou `include_bytes!` et un chemin absolu ou `..`, un fichier du cargo home, `/etc/hostname`, et par `/proc` la ligne de commande du compilateur, avec les vrais chemins, et l'environnement du serveur, avec ses secrets et le jeton de l'interface ; la valeur atteint quiconque interroge la page. Il n'est pas nécessaire pour cela de deviner le numéro du processus du serveur : le texte d'une panique que personne n'a attrapée le nomme, comme nativement. L'environnement vidé de cette version ferme `option_env!` et rien de plus. Ce qui est enclos derrière l'interface, c'est la page et les bibliothèques locales. On ne connaît aucune voie par laquelle un programme derrière l'interface amène un crate à lui dans la source ; la revue en a cherché une. Donner l'interface à un programme auquel on ne fait pas confiance, c'est faire confiance à chaque crate de sa source. Compiler un crate à l'intérieur de Rusterpret, avec un chargeur qui n'atteint que son dossier, est la 0.1.25, une version pour cela seul.
- **Un crate qui inclut un fichier par le chemin de son manifeste ne compile pas derrière l'interface :** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))` cherche le fichier sous le substitut. La page répond 500, et le message de cargo, sur la machine du serveur, nomme le fichier. Sans l'interface il tourne comme avec `cargo run`. Un test tient les deux.
- **Le chemin du dossier servi n'est pas caché** à un programme derrière l'interface : `env!("CARGO_MANIFEST_DIR")` de la page, `current_dir`, `canonicalize` et `path::absolute` le donnent. Décidé, et dit dans le README.
- **Un chemin deviné peut être confirmé.** Le compilateur peut lire les dossiers des crates qu'un projet utilise et les sources de la bibliothèque standard aussi par leur vrai chemin, si bien qu'une page qui inclut un fichier de là par un chemin absolu deviné ne compile que lorsque la supposition est juste. Elle n'atteint aucun contenu hors de ces dossiers. Le remplacement lui-même confirme aussi une supposition, ce qu'a trouvé la revue indépendante : une page qui imprime un chemin deviné du cargo home, de la toolchain ou du dossier du cache, ou le met dans un `compile_error!`, reçoit en retour le substitut là où la supposition était juste et son propre texte là où elle était fausse, de nombreuses suppositions en une seule requête. Dans ce qu'une page a imprimé, dans le journal et dans les données d'un diagnostic, c'est ainsi depuis la 0.1.23 ; dans le texte d'un diagnostic c'est nouveau, là où se trouvait avant le vrai chemin. Les deux étaient ainsi avant la 0.1.24 ou sont plus faibles que ce qui s'y trouvait, et ce sont des points ouverts après elle ; `CONTRIBUTING.md` dit ce que demande de le fermer et ce que cela casserait.
- **Un crate qui demande `HOME`, `PATH`, `TMPDIR` ou `CARGO_HOME` est compilé de nouveau à chaque préparation des dépendances** derrière l'interface, ainsi que chaque crate qui dépend de lui, parce que cargo a la variable et que le compilateur ne l'a pas reçue. Avec trois petits crates qui ne dépendent pas les uns des autres une préparation prend 139 à 150 ms avec et sans cela (`research/2026-12-20-0.1.24/recompiled.txt`) ; la revue indépendante, avec de tout petits crates qui dépendent de celui qui demande, a vu 200 ms là où c'est 140 ms sinon, dans trois exécutions sur trois. Pour un crate profond dans un arbre, c'est tout l'arbre au-dessus de lui. À lever dans la 0.1.25.

### Ce que la revue a trouvé dans le candidat de la 0.1.24

Sur l'état `50f6ad9`, dont le programme est celui qui est publié. Le relecteur n'a écrit aucune partie du code, a posé 42 sources d'un lieu dans un crate, une page et une bibliothèque locale à côté de neuf écritures du cargo home, et a dit de publier. Trois constats, aucun n'étant un obstacle, tous maintenant dans les documents, et une mutation restée verte :

- **Un crate lit n'importe quel fichier,** le premier point sous « Le prix, et ce qui reste ouvert ». Par `run` le relecteur a obtenu la ligne de commande du compilateur, l'environnement du serveur avec un secret et le jeton, un fichier du cargo home et `/etc/hostname`, chacun avec le statut 200, et la même chose avec la 0.1.23. Aucune voie n'a été trouvée pour qu'un programme derrière l'interface amène un crate à lui dans la source : une source de répertoire à l'intérieur du dossier servi, une dépendance de chemin vers un dossier à l'extérieur et un fichier avec un point par l'interface ont été refusés.
- **Le crate compilé de nouveau entraîne avec lui chaque crate au-dessus de lui,** ce que le développeur n'avait vu que pour le crate seul.
- **Le remplacement confirme une supposition,** voir plus haut.
- **Une mutation est restée verte dans toute la suite :** sans la ligne qui nomme le dossier servi parmi les lieux, aucun test n'a échoué. La ligne est atteinte par un module qu'une page inclut par le chemin absolu d'un fichier du dossier servi ; un test la tient maintenant.

### Pas encore pris en charge dans la 0.1.24

- Une toolchain ou un cargo home qui se trouve à l'intérieur du dossier servi n'a pas été essayé avec l'interface.
- Derrière l'interface, un crate qui demande à `option_env!` `HOME`, `PATH`, `TMPDIR` ou `CARGO_HOME`, et chaque crate qui dépend de lui, est compilé de nouveau à chaque préparation des dépendances.
- Un substitut dans un chemin qu'une page écrit elle-même n'est résolu que dans un fichier du dossier de la page ; en dessous, `<outside>` est le nom d'un dossier.
- Ce que liste la 0.1.23.

### Tests

- La suite compte 382 tests là où la 0.1.23 en comptait 372 : 375 tournent dans `quick`, et sept y sont ignorés comme avant. Sont nouveaux les lieux et les variables qu'un crate peut lire, 19 cas par `run` avec deux cargo homes, dans quatre écritures dans le corps, dans ce que la page a imprimé et dans le journal ; le même projet sans l'interface à côté de `cargo run` et à côté d'un serveur avec l'interface sur le même cache ; une source de crates hors du cargo home ; un cargo home nommé par un lien ; le fichier unique des fonctions gardées par mode ; un lieu dans la bibliothèque standard pour une page avec un allocateur à elle et après que les fonctions gardées d'une page ont dépassé leur limite ; le texte d'un diagnostic par la voie du navigateur, `describe`, `evaluate`, le journal et une bibliothèque locale ; un substitut dans neuf chemins qu'une page ou une bibliothèque locale écrit elle-même ; un module qu'une page nomme par le chemin absolu du dossier servi ; et le crate qui inclut un fichier par le chemin de son manifeste. Trois tests de la 0.1.16 qui demandaient le vrai chemin dans le texte d'un diagnostic demandent maintenant le substitut.
- Deux nouveaux crates pour les tests : `rusterpret-test-places`, qui donne chaque lieu et chaque variable, et `rusterpret-test-carried`, qui inclut un fichier par le chemin de son manifeste.
- 25 mutations du nouveau code ont été construites (`research/2026-12-20-0.1.24/mutations.txt`) : 22 font passer leurs tests au rouge. Trois restent vertes, chacune pour une raison écrite dans `CONTRIBUTING.md` : un substitut pour un fichier que personne ne connaît, que rien n'atteint ; l'ordre des substituts, qui ne compte qu'avec une toolchain à l'intérieur du dossier servi ; et le wrapper qui laisse un membre tranquille, ce qui ne change rien. Deux autres étaient vertes au début et sont rouges depuis que leurs tests ont été aiguisés : un seul dossier de cargo pour les deux modes, que le test ne voyait pas parce que son crate était de toute façon compilé de nouveau, et les fonctions gardées abandonnées à leur limite, que le test n'atteignait pas.
- L'inventaire de la 0.1.23 a été relancé sur le candidat (`research/2026-12-20-0.1.24/inventory/`) : 60 cas qui demandent un lieu ou une variable de toutes les façons trouvées, et deux diagnostics. Derrière l'interface, la 0.1.23 telle qu'installée porte le cargo home dans 12 lignes de ses réponses, la toolchain dans 6 et le dossier du cache dans 1 ; le candidat n'en porte aucun, ni brut, ni en hexadécimal, ni à l'envers, ni avec un autre signe entre les parties. Sans l'interface, 61 lignes sur 62 sont les mêmes octets avec les deux programmes ; celle qui diffère porte le numéro d'un processus dans le nom d'un dossier.

### Mesuré

Mesuré contre la 0.1.23 telle qu'installée depuis crates.io, avec les deux programmes à tour de rôle, sur un AMD Ryzen 9 3950X pendant qu'un processus d'un autre utilisateur occupait un processeur ; les tables sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **Sans l'interface une requête coûte ce qu'elle coûtait.** La première requête après un changement d'une page de 7 lignes prend 6.484 à 6.771 ms à côté de 6.550 à 6.671 ms avec la 0.1.23, de 196 lignes 37.075 à 39.309 ms à côté de 36.644 à 38.472 ms, une requête inchangée de la plus petite page 0.153 à 0.203 ms à côté de 0.164 à 0.203 ms. Aucune ligne du benchmark n'est plus lente au-delà de la dispersion de ses exécutions.
- **Huit lignes sont plus rapides et n'ont pas été examinées :** le diagnostic d'une erreur de type 10.365 à 10.398 ms à côté de 10.459 à 10.558 ms, `fib(27)` 31.268 à 31.491 ms à côté de 31.796 à 32.547 ms, une requête arrêtée par la limite de pas 483.3 à 484.5 ms à côté de 490.6 à 497.6 ms, et parmi les pages ordinaires `collections.rs` 0.987 à 1.007 ms à côté de 1.024 à 1.040 ms, `abstractions.rs` 0.365 à 0.378 ms à côté de 0.384 à 0.417 ms, `details.rs` 0.788 à 0.817 ms à côté de 0.827 à 0.839 ms, `math.rs` 3.117 à 3.214 ms à côté de 3.221 à 3.346 ms et `integers.rs` 8.373 à 8.431 ms à côté de 8.646 à 8.713 ms. Rien dans cette version n'a été écrit pour la vitesse.
- **Par l'interface,** où tourne le nouveau code, la 0.1.24 a été mesurée seule ; la table de la 0.1.23 vient de sa propre passe, de sorte que les deux ne sont pas une comparaison à tour de rôle. La première requête après un changement d'une page de 8 lignes par l'API HTTP prend 7.005 à 7.103 ms là où la passe de la 0.1.23 avait 7.043 à 7.117 ms, de 196 lignes 36.090 à 36.628 ms là où elle avait 36.424 à 36.673 ms.
- **Un crate compilé de nouveau coûte sa vérification à chaque démarrage.** Avec un crate de 1,311 lignes au-dessus d'un crate qui demande `HOME`, la préparation des dépendances prend 197 à 213 ms à chacun des sept démarrages derrière l'interface, et 100 à 108 ms sans elle ; la 0.1.23 prend 99 à 103 ms dans les deux modes. Une seule passe.
- **Le premier démarrage après un changement de mode compile les crates une fois de plus :** 279 ms pour la préparation de ce projet là où la 0.1.23, qui a un seul dossier de cargo pour les deux modes, prend 101 ms.
- **Mémoire avec 24 pages :** le serveur garde 82.7 MiB à côté de 82.8 MiB après la deuxième édition de chaque page, le processus d'analyse 135.4 MiB à côté de 138.2 MiB.
- **Le programme est plus grand de 2.5 pour cent :** 2,592,016 octets à côté de 2,528,600.
- Rien de la 0.1.24 n'a été mesuré sur un Mac.

### Vérification de la 0.1.24

`testctl.py full` a réussi sur `fceca18`, sur une copie isolée, avec le client de référence. Exécutés, les dix-sept domaines : format et lint du programme, du paquet de fuzzing et de l'invité, les 375 tests dont 7 ignorés, la page du playground, la vérification avec le SDK TypeScript 1.32.2, les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme avant, l'exécution aléatoire profonde avec la graine 1797776577 sur 20,000 tours, 181 s de fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget pour aucune, le démarrage à froid avec 4 tests en 552 s, et le paquet. Repris d'une exécution antérieure : rien. Sautés : Miri et Loom, qui n'ont rien à vérifier. Incomplet : rien. Aucune planification n'est en place. Les commandes du README ont tourné sur la compilation release de `d25421b`. Le programme est dans tout cela celui de `d25421b` : les commits suivants changent des documents et des relevés.

Après cette exécution, seuls des documents ont changé ; `quick` a réussi sur l'état final avec 375 tests.

Un agent de l'équipe qui n'a pas écrit le code a vérifié le candidat `50f6ad9` à côté de la 0.1.23 (branche `review-0.1.24`, `research/2026-12-20-0.1.24-review/`) et a dit de publier. Ce qui a tenu : 42 sources d'un lieu dans un crate, une page et une bibliothèque locale, avec neuf écritures du cargo home, n'ont donné aucun vrai cargo home, aucune toolchain, aucun dossier du cache ni aucun secret dans les réponses, dans ce qu'une page a imprimé, dans `describe`, dans le journal ou dans la sortie du serveur, ni brut, ni en hexadécimal, ni à l'envers, ni échappé ; 30 cas d'un chemin derrière un substitut ont atteint les fichiers d'un crate que le projet utilise et rien d'autre, et un fichier à l'extérieur a reçu le même refus, qu'il existe ou non ; sans l'interface, 41 cas étaient octet pour octet ceux de la 0.1.23, sauf le numéro d'un processus et le nom du programme ; et les voies par lesquelles il a essayé d'amener un crate à lui dans la source ont été refusées. Sur ses onze mutations, neuf ont fait passer un test au rouge ; des deux restées vertes, l'une a maintenant un test, et l'autre ne change rien qu'un cas atteigne. Ses trois constats figurent plus haut. Il a lancé toute la suite sur `50f6ad9`, avec 374 réussis et 7 ignorés, et a lu la différence jusqu'à `e5fca67`. Non vérifié par cet agent : macOS, un cargo home avec la disposition du registre de crates.io, une toolchain ou un cargo home à l'intérieur du dossier servi, des chemins qui ne sont pas de l'UTF-8, `rusterpret mcp` sur l'entrée standard, le playground, les crates venant de git, et le temps comme moyen de distinguer une supposition juste d'une fausse. La disposition du registre a ensuite été essayée une fois par le développeur, avec `adler2` 2.0.1 du vrai cargo home de la machine : le diagnostic nomme `<cargo-home>/registry/src/…/adler2-2.0.1/src/lib.rs` avec sa ligne de source, et aucune réponse ne porte le vrai chemin (`research/2026-12-20-0.1.24/registry.txt`).

Sur un Mac avec Apple Silicon (macOS 27.3, APFS), l'agent « Rusterpret Debugger » a lancé `50f6ad9` (`research/2026-12-20-0.1.24/mac-50f6ad9/`). Derrière l'interface un crate d'une source de répertoire a été compilé par le compilateur avec l'environnement vidé, sans `PATH` et sans `DYLD_…`, depuis un cache vide, et la page a répondu `42` comme le programme natif, d'abord préparée puis réutilisée. Une panique à l'intérieur de ce crate était `index` à `<cargo-home>/vendor/rusterpret-test-faulty-0.1.0/src/lib.rs:2:5` dans la réponse, dans les données, dans le journal et dans la sortie du serveur, avec le cargo home du serveur nommé par `/tmp` et la source par `/private/tmp` ; aucune des deux écritures ne figurait nulle part. Sur 381 tests, 290 ont réussi entièrement, 1 a réussi sans le pic de mémoire, 8 ont annoncé ok avec tout leur corps laissé de côté parce que l'agent avait remplacé `mkfifo`, aucun n'a échoué, 25 étaient ignorés et 57 laissés de côté par les règles de la machine de la vérification. Parmi ceux laissés de côté figurent huit des dix nouveaux tests des lieux, parce que leurs pages lisent exprès un lieu ou un chemin ; le test du texte d'un diagnostic et celui du crate qui inclut un fichier par le chemin de son manifeste ont tourné et réussi. Non lancés sur un Mac : la confirmation d'un chemin deviné, et le test ajouté après cet état.

### Publication de la 0.1.24

Publié le 2026-12-20 : le commit `79e0bb7` avec le tag `v0.1.24` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.24 sur crates.io. Tout a été poussé et publié depuis la machine Linux, chaque étape de la procédure comme une commande à part : le tag et `main` ont été poussés et relus depuis le serveur avant que le crate soit publié.

Ensuite l'installation a été lancée comme un utilisateur la lance, hors du checkout, sous Linux (`research/2026-12-20-0.1.24/publication/`), pendant que d'autres agents compilaient sur la machine :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.24 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution entière a pris 20.7 secondes, la compilation 16.9 secondes, à une charge de 9.8 au début. Le premier démarrage de la commande installée a pris 15.4 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le changement de `6 * 7` en `6 * 8`. La commande installée fait 2,592,232 octets, 216 de plus que la compilation dans le checkout ; cela n'a pas été examiné.
- Ce qui est nouveau dans cette version, avec la commande installée. Avec `--api`, une page avec une erreur de type dont la note pointe dans la bibliothèque standard a nommé `<toolchain>/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:965:12` dans `report` de `describe`, dans le corps de `run` et dans la réponse à un navigateur ; la même page sans `--api` a nommé le vrai chemin de la toolchain. Un projet qui utilise `adler2` 2.0.1 depuis le dossier du registre du cargo home de la machine, avec `--api` : le diagnostic d'un appel erroné a nommé `<cargo-home>/registry/src/index.crates.io-1949cf8c6b5b557f/adler2-2.0.1/src/lib.rs:170:8`, la page corrigée a répondu 200 avec `38600999`, et aucune ligne du journal n'a porté le vrai cargo home.
- Une mise à jour : la même ligne, lancée pour un répertoire qui contenait `rusterpret` 0.1.23, l'a remplacé par la 0.1.24 en 15.3 secondes, la compilation 14.7 secondes. Le premier démarrage suivant a préparé de nouveau la bibliothèque standard et a affiché son adresse après 15.0 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.23 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande qu'elle a installée fait 2,592,232 octets.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), que rustup a rendue par défaut, puis `rusterpret` 0.1.24. 45.9 secondes au total, 19.9 secondes pour la compilation, à une charge de 7.4. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 14.8 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,596,272 octets, 4,040 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné.
- Un clone neuf du dépôt, à `79e0bb7` avec le tag `v0.1.24` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 375 réussis et 7 ignorés, en 188.7 secondes. Il a tourné une fois.
- Le README que crates.io affiche pour la 0.1.24 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois. Au moment où ceci a été écrit, le MCP Registry listait la 0.1.21 comme version la plus récente ; la 0.1.22, la 0.1.23 et la 0.1.24 n'y sont pas inscrites. L'inscription est l'étape du coordinateur et sera notée quand elle y sera.
- Au moment où ceci a été écrit, rien de la 0.1.24 publiée n'avait tourné sur un Mac.
- Ensuite, sur un Mac avec Apple Silicon (macOS 27.3), l'agent « Rusterpret Debugger » a installé la 0.1.24 depuis crates.io avec `--locked` ; le paquet est le tag `79e0bb7` (`research/2026-12-20-0.1.24/mac-published/`). Derrière l'interface un crate local a répondu `42` deux fois depuis un cache vide, et `43` après une modification de la page dans le même processus, comme nativement. Une panique à l'intérieur a nommé `<cargo-home>` dans le corps de la réponse, dans `body` et `printed` de `run`, dans le journal de l'interface et dans la sortie du serveur ; `/tmp` et `/private/tmp`, les deux écritures de son cargo home, n'apparaissaient nulle part. Sur les 382 tests du tag, lancés sans cible nommée, 290 ont réussi en entier, 1 a réussi sans le pic de mémoire, 8 ont annoncé ok avec leur corps laissé de côté parce que `mkfifo` était remplacé, aucun n'a échoué, 25 ont été ignorés et 58 laissés de côté par les règles de la machine de la vérification.

En dehors du magasin propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

### Erreurs de la 0.1.24 et leurs enseignements

- **La version est restée immobile 18 heures, parce qu'un tour a pris fin pendant que sa propre exécution tournait en arrière-plan.** Le fil qui a commencé la 0.1.24 a lancé `quick`, a écrit que la fin de l'exécution le réveillerait, et a terminé son tour. Rien ne l'a réveillé. C'était la troisième fois qu'un fil s'arrêtait ainsi. La règle, désormais dans la procédure de publication : un tour ne se termine pas pendant qu'une exécution à lui tourne en arrière-plan ; qui attend, attend à l'intérieur du tour. Et l'état est poussé avant la fin d'un tour, même inachevé : le travail de ce fil n'était que dans son arbre de travail.
- **Une commande a lu le dossier personnel du propriétaire de la machine, parce qu'une variable était vide.** Pendant la 0.1.23 une commande de la forme `cd $R && grep -rL …` a tourné avec `R` vide ; `cd` sans argument est allé dans le dossier personnel, et `grep` y a lu récursivement. Elle a été arrêtée, et rien n'a été changé. La règle : une variable dans une commande qui lit ou écrit récursivement s'écrit `${name:?}`, ou le chemin est écrit en entier.
- **Un test réussissait pour une raison à côté de celle pour laquelle il avait été écrit.** Le test qu'un serveur sans l'interface ne prend pas les résultats d'un serveur avec elle utilisait un crate que cargo compile de nouveau à chaque démarrage de toute façon ; avec un seul dossier pour les deux modes il restait vert. Une mutation l'a trouvé. Le projet de ce test a maintenant un second crate, qui ne demande rien.
- **Le code source a été modifié pendant qu'un long test tournait dessus.** La première exécution du démarrage à froid a fait échouer trois de ses quatre tests après huit minutes : ils démarrent le programme que cargo a construit et refusent un programme plus ancien que `src/main.rs`, et le développeur avait continué d'écrire. Le garde-fou avait raison. L'exécution a été répétée sur l'état fini.
- **La première passe de la mesure a comparé deux programmes portant un seul numéro.** Le candidat disait encore 0.1.23, comme le programme plus ancien installé, et les deux auraient partagé un seul dossier de cache, que la mesure sépare par la version. Le journal de la passe l'a montré dans sa deuxième ligne, avant la première exécution, et la passe a été arrêtée ; le numéro a d'abord été relevé, comme le fait de toute façon la procédure de publication, et la passe a tourné de nouveau.
- **Un fichier de résultats gardés dépendait de quelque chose qui ne le concerne pas.** Les fonctions de bibliothèque gardées derrière l'interface étaient d'abord un fichier par cargo home, bien qu'elles ne portent que des lieux de la bibliothèque standard, et le fichier contenait la table des vrais chemins. Les tests sont devenus 80 secondes plus lents, et c'était le signe. Désormais le fichier est un par mode et ne contient aucun chemin, et un test le lit pour y chercher le chemin de la toolchain.

## 0.1.23 (2026-12-19)

La 0.1.23 porte sur les erreurs d'une page, pour un programme qui pilote Rusterpret. Jusqu'ici une panique, une limite atteinte et un refus arrivaient comme un seul texte dans le corps, et la seule donnée était l'en-tête `X-Rusterpret-Error` avec quatre valeurs. Désormais la même réponse dit aussi sous forme de données ce qui s'est passé, où, et à travers quels appels, par l'API HTTP et par les deux voies de MCP. Rien de ce qui existait n'a changé : un programme qui lisait le texte de la 0.1.22 lit le même texte. Les tests sont aussi disposés pour qu'un Mac puisse les lancer sans liste tenue à la main.

### Une erreur d'une page sous forme de données

- **Un nouveau membre, `error`,** dans les réponses de `run`, `get` et `evaluate`, dans `describe` pour une page refusée, et à la ligne de la requête dans `log` : `class`, qui est la valeur de `X-Rusterpret-Error`, `kind`, `status`, `message`, `function`, `location` avec fichier, ligne et colonne, et `trace`, la chaîne des appels. La voie du navigateur reçoit un en-tête de plus, `X-Rusterpret-Error-Kind`. Le README décrit chaque partie sous « Les opérations ».
- **Vingt sortes, chacune produite par un test :** `panic`, `overflow`, `division`, `index`, `unwrap_none`, `expect_none` et `unwrap_err` pour une panique ; `stack`, `steps`, `memory` et `lock` pour une limite ; `abort`, `exit` et `access` ; `unsupported`, `outside` et `hidden` ; `response` ; `diagnostic` et `compiler`. La sorte d'une panique vient de la fonction de la bibliothèque standard par laquelle la panique est passée, telle que lue dans le code source de la toolchain fixée, et non du texte du message. Un chemin que la liste ne contient pas est `panic`, jamais une autre sorte.
- **Le message et le lieu sont ceux de Rust natif.** Un fichier avec 54 façons d'échouer ou de finir, `tests/programs/errors.rs`, est compilé nativement et servi. Pour les 46 qui paniquent nativement, le message, le fichier, la ligne et la colonne de `error` sont ceux de la sortie native, par l'API HTTP, MCP sur HTTP et MCP sur l'entrée standard, et les trois voies donnent les mêmes données. Parmi elles, une panique dans une closure, dans une fonction générique, dans une fonction de la bibliothèque standard qui nomme son propre lieu (donné avec `<toolchain>` pour son dossier), une que `catch_unwind` attrape, ce qui n'est pas une erreur, `resume_unwind`, une panique dans un destructeur pendant qu'une autre se déroule, ce qui est `abort`, et `std::process::exit`.
- **Une bibliothèque locale et un crate d'un registre.** Une panique dans une dépendance de chemin nomme `mylib/src/lib.rs` avec la ligne et la colonne que nomme `cargo run`, et la chaîne des appels nomme les fonctions de la bibliothèque avec leurs lieux. Une panique à l'intérieur d'un crate dans le cargo home nomme `<cargo-home>` et le reste du chemin, avec la ligne et la colonne de `cargo run`.
- **La chaîne des appels a au plus 32 entrées,** la plus interne d'abord. Une fonction de la page ou d'une bibliothèque locale vient avec le fichier, la ligne et la colonne de l'appel où elle se trouvait, une fonction de la bibliothèque standard ou d'une dépendance avec son nom. D'une chaîne plus longue restent les 24 plus internes et les 8 plus externes, de sorte que le point d'entrée est toujours là : une récursion qui atteint la limite de 1,000 appels répond avec 32 entrées et `omitted` 968.
- **Les limites, et ce qui ne quitte pas le dossier :** un message d'au plus 4,096 octets de JSON et un nom d'au plus 256 octets ; un fichier hors du dossier servi seulement sous la forme d'un substitut ; pour un refus qui ne nomme rien à dessein, `error` ne nomme rien non plus, ce que le test de `[env]` derrière l'interface tient pour le nouveau membre. La page du playground pose ce qu'un serveur répond comme texte seulement, ce qu'un test tient.

### Les tests sur un Mac sans liste tenue à la main

L'agent qui vérifie sur le Mac a laissé de côté 50 tests de la 0.1.22 par une liste de noms. D'après sa liste du 2026-12-17, les tests décident maintenant eux-mêmes :

- **Une capacité est montrée avant qu'un test ne s'en serve.** `Ground` dans les tests crée un lien symbolique, un lien dur et un lien dur d'un lien, un tube nommé et un dossier échangé contre un lien pendant qu'il est ouvert, et regarde si la bibliothèque standard d'une autre cible est installée. 24 tests l'interrogent d'abord et impriment `not run on this platform` avec ce qui manque ; un test imprime ce qui a été montré.
- **Les processus qu'un serveur laisse sont trouvés par `ps` là où il n'y a pas de `/proc` :** ceux qui sont sous le serveur d'après leurs parents, notés pendant qu'il tourne, et ceux des groupes de processus qu'ils mènent, chacun connu par son numéro et l'instant de son démarrage. Une première forme n'interrogeait `ps` que sur l'environnement et n'a rien trouvé sur le Mac de la vérification, où `ps` ne montre pas l'environnement d'un programme du système comme `/bin/sleep` ; une liste vide aurait réussi toute vérification qu'il ne reste rien. Aussi une ligne de `ps` qui ne peut pas être lue termine le test, chaque test nomme la sorte de processus qu'il doit avoir rencontrée sous le serveur en marche avant de vérifier qu'il n'en reste aucun, le processus de contrôle est le programme des tests lui-même, et un test tient que des enfants sans marque sont trouvés sous leur parent et après lui. Les trois tests qui étaient ignorés hors de Linux à cause de `/proc` tournent là où un tube nommé peut être créé. Avec `RUSTERPRET_TEST_PS` défini, la machine Linux prend aussi la voie de `ps`, et les tests des processus réussissent avec elle.
- **Une partie d'un test qui ne tourne pas est notée.** Un test qui réussit n'imprime rien, si bien qu'une ligne `not run on this platform` se perdait. Chaque partie de ce genre ajoute maintenant une ligne avec le test et la raison à un fichier, un par lancement, et `testctl.py` en rapporte le nombre : deux sur la machine Linux, les deux cas d'un nom dans une autre forme sur un système de fichiers qui distingue les formes.
- **Quinze tests sont ignorés hors de Linux, chacun avec sa raison dans l'attribut :** ils tentent à dessein la frontière du dossier servi ou d'une session, détournent l'exécution du compilateur ou échangent un manifeste pendant que cargo attend, ce que la machine de la vérification ne permet pas. `CONTRIBUTING.md` les énumère. `cargo test -- --ignored` les lance.
- **Rien de cela n'avait tourné sur un Mac quand ce fut écrit.** Ce que l'agent qui vérifie y a trouvé est sous « Vérification de la 0.1.23 ».

### Sécurité et exactitude : un lieu hors du dossier servi derrière l'interface, dans les versions 0.1.15 à 0.1.22 telles que publiées

- **Derrière l'interface, le corps d'une erreur à l'exécution, ce qu'une page imprimait et le journal nommaient le chemin absolu du cargo home** quand un crate de là paniquait : `panicked at` et le chemin entier de sa source, un lieu hors du dossier servi qui contient le nom de l'utilisateur. La revue indépendante l'a trouvé en posant le nouveau membre, qui masquait le chemin, à côté du corps, qui ne le faisait pas. Cela a été montré avec chaque version de la 0.1.15, la première à exécuter un crate, à la 0.1.22, chacune telle qu'installée (`research/2026-12-19-0.1.23/place.txt`) ; un chemin de la toolchain venait par la même voie.
- **Désormais, tant que l'interface est activée, ces trois portent les substituts des diagnostics :** `<cargo-home>`, `<toolchain>` et `<cache>`. Sans l'interface le chemin reste, comme `cargo run` l'imprime. Ce qu'une page imprime est du texte du programme, et le remplacement y touche tout texte qui contient un tel chemin, aussi celui que la page imprime elle-même. Le corps d'une page qui répond n'est pas touché.
- **Ouvert : un programme derrière l'interface peut toujours lire le chemin et le donner.** Le remplacement ferme ce que Rusterpret écrivait lui-même : le texte d'une erreur, la sortie et le journal, là où le chemin se trouve tel que cargo et le compilateur l'écrivent. Une page peut lire le même chemin comme donnée, comme lieu d'une panique qu'elle a attrapée ou comme `file!()` d'un crate, et le renvoyer ou l'imprimer sous une forme que le remplacement ne connaît pas ; le relecteur l'a fait en hexadécimal et à l'envers. Le test `left_open_by_0_1_23_a_page_behind_the_interface_reads_the_place_of_a_crate_and_gives_it_out` tient cet état. Le fermer à la source est le premier point de la 0.1.24.
- **Après une panique attrapée, un abandon nommait la fonction de la panique attrapée.** `catch_unwind` autour d'un dépassement dans `nested`, puis `std::process::abort()` dans `run`, répondait dans la 0.1.22 ``runtime error in `nested`: the program aborted``. La machine gardait la dernière panique même après qu'elle avait été attrapée. Désormais une panique attrapée est oubliée, et le corps dit `run`.

### Ce que la revue a trouvé dans le candidat de la 0.1.23

Sur l'état `acdd58b`, rien de cela n'a été publié. Le relecteur a posé 71 cas à lui à côté du programme natif, dont 61 concordaient :

- **Un abandon ou une sortie après une panique attrapée prenait le lieu et la chaîne de celle qui avait été attrapée,** pour la même cause que le corps ci-dessus.
- **`std::panic::panic_any` ne donnait ni message, ni lieu, ni chaîne,** parce qu'il ne passe pas par le gestionnaire d'où le membre était lu. Désormais le message est ce que la bibliothèque standard elle-même fait de la charge, `Box<dyn Any>` ou le texte d'un `&str` ou d'un `String`, et le lieu et la chaîne sont ceux de l'appel, comme Rust natif les imprime ; le corps porte maintenant la même ligne, là où il disait `a panic without a message left the page`. `resume_unwind` n'imprime rien nativement et ne porte pas de lieu ici.
- **Le dépassement de `pow` et des méthodes `strict_` était `panic`,** parce qu'elles paniquent par des fonctions à elles. Elles sont `overflow` maintenant, chacune avec un cas à côté du programme natif ; `strict_div` passe par la division ordinaire, par zéro `division` et sinon `overflow`.
- **La première correction a laissé deux trous, trouvés sur elle par le coordinateur et le relecteur.** Le remplacement d'un lieu derrière l'interface ne prenait ce qu'une page imprimait que si tout y était du texte : un octet qui n'est pas de l'UTF-8 avant la panique, et le chemin revenait. Il travaille maintenant sur les octets. Et une charge lancée dans un crate recevait le lieu de l'appel dans la page, là où Rust natif nomme le lieu dans le crate ; elle ne reçoit plus de lieu.
- **Sur le Mac, la première voie par `ps` n'a rien trouvé, et les lignes des parties qui n'ont pas tourné étaient avalées,** voir la section sur les tests sur un Mac.

### Pas encore pris en charge dans la 0.1.23

- Une erreur de l'interpréteur lui-même ne porte pas `error` ; son statut, son en-tête et son corps le disent.
- Une charge lancée avec `panic_any` à l'intérieur d'un crate ou de la bibliothèque standard vient avec son message et sa chaîne d'appels et sans lieu : nativement le lieu est celui dans le crate, que porte `printed`. Le corps dit pour elle `a panic without a message left the page`, comme dans la 0.1.22.
- Une lecture ou une écriture hors de la mémoire d'une requête (`access`), et une limite de pas ou de mémoire atteinte dans une fonction de la page, viennent avec la fonction et sans ligne.
- Un nom d'un membre ou d'une dépendance de chemin dans une autre forme Unicode que celle de son dossier, sur un système de fichiers qui prend les deux pour un, reste 501. Pour prendre le même dossier pour le même nom, chaque vérification d'un membre devrait travailler avec le nom qu'a le dossier pendant que la copie pour cargo garde celui qui est écrit, et aucun système de fichiers de la machine Linux ne peut montrer le cas ; il est laissé à une ronde sur un Mac.
- Ce que liste la 0.1.22 : les workspaces sans paquet à leur racine, `default-members` à côté de la page, les motifs derrière l'interface, les scripts de build et les macros procédurales.

### Tests

- La suite compte 372 tests là où la 0.1.22 en comptait 362 : 365 tournent dans `quick`, et sept y sont ignorés, à savoir le benchmark, le test d'endurance, les quatre du démarrage à froid et un assistant que les tests démarrent comme processus à eux. Un test tient que l'exemple de `error` dans le README est ce que le serveur donne pour la page du README. Sont nouveaux le catalogue des erreurs à côté du programme natif par les trois voies, les limites et les frontières d'une requête comme sortes avec une chaîne de 1,000 et de 100 appels, le journal et `evaluate`, la bibliothèque locale et le crate à côté de `cargo run`, la voie de `ps` à côté de `/proc`, et les capacités montrées. Six tests de versions antérieures regardent aussi le nouvel en-tête ou le nouveau membre : le verrou qui atteint sa limite, l'analyse qui échoue, `panic = "abort"`, `[env]` derrière l'interface, le diagnostic dans le playground et le client de référence, qui fait trois vérifications de plus.
- Un nouveau crate pour les tests, `rusterpret-test-faulty`, panique dans son propre code.
- 25 mutations du nouveau code et du contrôle des processus dans les tests ont été construites (`research/2026-12-19-0.1.23/mutations.txt`) : les 25 font passer leurs tests au rouge. La revue en a construit 14 à elle sur le candidat, dont deux sont restées vertes, et trois sur le contrôle des processus, toutes restées vertes ; des tests ont été écrits pour chacune des cinq.

### Mesuré

Mesuré contre la 0.1.22 telle qu'installée depuis crates.io, avec les deux programmes à tour de rôle, sur un AMD Ryzen 9 3950X pendant qu'un processus d'un autre utilisateur occupait un processeur ; les tables sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **Une requête qui répond coûte ce qu'elle coûtait.** La première requête après un changement d'une page de 7 lignes prend 6.52 à 6.65 ms à côté de 6.44 à 6.69 ms avec la 0.1.22, de 196 lignes 36.38 à 36.72 ms à côté de 37.49 à 39.03 ms, et toutes les autres lignes du benchmark se recouvrent sauf une : une requête inchangée de la plus petite page se trouve à deux niveaux, 0.145 à 0.158 ms et 0.168 à 0.196 ms, dans les exécutions des deux programmes de la même façon sur deux passes. La cause n'a pas été déterminée.
- **Une requête qui échoue porte davantage par l'interface.** La réponse de `run` pour un dépassement un appel sous `run` a 873 octets à côté de 496 et prend 0.444 à 0.501 ms à côté de 0.372 à 0.431 ms ; sous 100 appels 2,697 octets à côté de 501 et 0.435 à 0.552 ms à côté de 0.434 à 0.503 ms ; une récursion jusqu'à la limite de 1,000 appels 2,468 octets à côté de 388 et 0.358 à 0.461 ms à côté de 0.334 à 0.397 ms. Par la voie du navigateur les octets sont les mêmes et les temps se recouvrent. Ces trois passes ont tourné une fois, pendant qu'un autre agent compilait sur la machine.
- **Mémoire avec 24 pages :** le serveur garde 82.8 MiB à côté de 82.3 MiB après la deuxième édition de chaque page, le processus d'analyse 135.0 MiB à côté de 134.1 MiB. Les lieux des instructions ne sont gardés que pour les fonctions d'une page et d'une bibliothèque locale.
- **Trouvé par cette mesure et corrigé avant qu'elle soit répétée :** chaque préparation d'une page prenait 2.6 ms de plus qu'avec la 0.1.22, voir les erreurs plus bas.
- **Trois lignes sont plus rapides et n'ont pas été examinées :** `math.rs` 3.115 à 3.198 ms à côté de 3.374 à 3.404 ms, `integers.rs` 8.305 à 8.394 ms à côté de 8.911 à 9.426 ms, et une requête arrêtée par la limite de pas 488.8 à 491.4 ms à côté de 517.1 à 524.4 ms.
- **Le programme est plus grand de 2.3 pour cent :** 2,528,600 octets à côté de 2,471,544.
- Rien de la 0.1.23 n'a été mesuré sur un Mac.

### Vérification de la 0.1.23

`testctl.py full` a réussi sur `bdcfc51`, sur une copie isolée, avec le client de référence. Exécutés, les dix-sept domaines : format et lint du programme, du paquet de fuzzing et de l'invité, les 365 tests dont 7 ignorés, la page du playground, la vérification avec le SDK TypeScript 1.32.2, les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme avant, l'exécution aléatoire profonde avec la graine 1797694880 sur 20,000 tours, 181 s de fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget pour aucune, le démarrage à froid avec 4 tests en 540 s, et le paquet. Repris d'une exécution antérieure : rien. Sautés : Miri et Loom, qui n'ont rien à vérifier. Incomplet : rien. Aucune planification n'est en place. Une exécution précédente, sur `bfd29dd`, a échoué dans l'exécution aléatoire profonde avec la graine 1797690842 et a réussi dans les seize autres domaines (`research/2026-12-19-0.1.23/full/`) ; ce qu'elle a trouvé figure parmi les erreurs plus bas. Les commandes du README ont tourné sur la compilation release de `873a999`. Le programme est dans tout cela celui de `873a999` : les commits suivants changent des tests, des documents et des relevés.

Après cette exécution, seuls des documents ont changé ; `quick` a réussi sur l'état final avec 365 tests.

Un agent de l'équipe qui n'a pas écrit le code a vérifié le candidat en trois rondes à côté de Rust natif (branche `review-0.1.23`, `research/2026-12-19-0.1.23-review/`). Sur `acdd58b`, avec 71 cas à lui, il a trouvé les trois fautes nommées plus haut (l'abandon après une panique attrapée, `panic_any`, le dépassement de `pow`) et a dit de ne pas publier. Sur `a916e90` elles étaient corrigées, et il a trouvé la sortie qui n'est pas de l'UTF-8 et la charge lancée dans un crate. Sur `0fd5a12` il a trouvé les cinq corrigées, et qu'une page peut lire elle-même le chemin d'un crate, ce qui par décision du coordinateur reste ouvert et documenté. Il a lu la différence jusqu'à `873a999` et les trois lignes de `bdcfc51` dans les tests et ne les a pas exécutées. Sans l'interface, 106 réponses et la sortie du serveur étaient octet pour octet celles de la 0.1.22, sauf les corps nommés plus haut et le nouveau champ d'une ligne du journal. Ses 11 mutations du produit ont toutes fini par faire passer un test au rouge. Non vérifié par cet agent : macOS, `quick` et `full` dans leur ensemble, et le playground dans un navigateur.

Sur un Mac avec Apple Silicon (macOS 27.3, APFS), l'agent « Rusterpret Debugger » a lancé `a07c2e6`, `4fb184c` et `a916e90` (`research/2026-12-19-0.1.23/mac-a07c2e6/`, `mac-4fb184c/`, `mac-a916e90/`). Sur `a07c2e6` : un dépassement et une panique dans la bibliothèque standard ont donné le message, le fichier, la ligne et la colonne de Rust natif par l'API HTTP et MCP, et la voie par `ps` n'a rien trouvé pour `/bin/sleep`, ce qui a changé la façon de trouver les processus. Sur 368 tests, 283 ont tourné et réussi, 8 de plus sont revenus à la sonde d'un tube nommé, qu'il avait désactivé, 1 a échoué, 24 étaient ignorés par un attribut et 52 laissés de côté par les règles de sa machine. Sur `4fb184c` : deux enfants sans marque ont été trouvés sous leur shell et après lui, par numéro, démarrage et groupe ; le test de cela a échoué une fois encore sur une partie qui demandait encore la marque de `/bin/sleep`, et que `a916e90` a remplacée par l'assistant des tests. `cargo test` sans liste tenue à la main n'y a pas tourné pour la 0.1.23. Sur `a916e90` rien n'a échoué : sur 371 tests, 292 ont réussi entièrement, 2 ont réussi sans leur comparaison avec `/proc`, 8 sont revenus à la sonde d'un tube nommé, 25 étaient ignorés par un attribut et 44 laissés de côté par les règles de sa machine ; les deux tests des processus ont réussi, et par MCP `panic_any`, le dépassement de `pow` et l'abandon après une panique attrapée ont répondu comme la revue le demandait. Sur `0fd5a12`, dont le programme ne diffère de celui publié que par la longueur corrigée dans `873a999`, rien n'a échoué non plus : avec le cargo home écrit dans une autre casse que son dossier, le corps, `printed` et le journal ont nommé un crate de là partout comme `<cargo-home>/vendor/…` ; sur 371 tests, 290 ont réussi entièrement, 2 en partie, 8 sont revenus à la sonde d'un tube nommé, 25 étaient ignorés et 46 laissés de côté. Non lancé sur un Mac au moment où ceci a été écrit : les tests des processus qui ont besoin d'un tube nommé, le playground dans un navigateur, qui n'a été lu que dans sa source, et une page qui lit un chemin elle-même.

### Publication de la 0.1.23

Publié le 2026-12-19 : le commit `aa8f23b` avec le tag `v0.1.23` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.23 sur crates.io. Tout a été poussé et publié depuis la machine Linux. Le crate a été publié environ une minute avant que le tag soit poussé, contre l'ordre de la procédure de publication : le premier envoi a échoué, et son échec n'a pas arrêté la commande suivante. Les deux viennent du même commit ; voir les erreurs plus bas.

Ensuite l'installation a été lancée comme un utilisateur la lance, hors du checkout, sous Linux (`research/2026-12-19-0.1.23/publication/`), pendant qu'un autre agent compilait sur la machine :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.23 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution entière a pris 16.9 secondes, la compilation 14.6 secondes, à une charge de 7.1 au début. Le premier démarrage de la commande installée a pris 14.9 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le changement de `6 * 7` en `6 * 8`. La commande installée fait 2,528,664 octets, 64 de plus que la compilation dans le checkout ; cela n'a pas été examiné.
- Ce qui est nouveau dans cette version, avec la commande installée et `--api`. La page du README avec `x=2000000000` a répondu au navigateur par 500, `X-Rusterpret-Error: runtime`, `X-Rusterpret-Error-Kind: overflow` et le texte de la 0.1.22, et `run` avec le membre `error` que montre le README : `overflow`, `attempt to multiply with overflow`, `hello.rs` ligne 2 colonne 5, et les deux appels. Avec `x=7` elle a répondu 200 sans `error`. Une récursion sans fin a répondu `stack` avec 32 appels sur 1,000, `truncated` et `omitted` 968, le plus interne `down` et le plus externe `run`. `describe` d'une page avec une erreur de type a porté `diagnostic` avec `mismatched types` et son lieu. `log` a porté l'erreur aux lignes des trois requêtes qui ont échoué.
- Une mise à jour : la même ligne, lancée pour un répertoire dans lequel l'installeur avait mis `rusterpret` 0.1.22, l'a remplacé par la 0.1.23 en 15.0 secondes, la compilation 14.3 secondes. Le premier démarrage suivant a préparé de nouveau la bibliothèque standard et a affiché son adresse après 16.2 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.22 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande qu'elle a installée fait 2,528,664 octets.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), que rustup a rendue par défaut, puis `rusterpret` 0.1.23. 64.7 secondes au total, 21.7 secondes pour la compilation, à une charge de 7.7. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 32.9 secondes à une charge au-dessus de 20, et `hello.rs` a répondu `42`, puis `48`. Ce démarrage a tourné quelques minutes après l'installation, parce qu'un script de la vérification manquait au premier appel. La commande installée là fait 2,532,928 octets, 4,264 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné.
- Un clone neuf du dépôt, à `aa8f23b` avec le tag `v0.1.23` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 365 réussis et 7 ignorés, en 188.5 secondes. Il a tourné une fois.
- Sur un Mac avec Apple Silicon (macOS 27.3, arm64) l'agent « Rusterpret Debugger » a installé la 0.1.23 depuis crates.io avec `--locked` dans un cargo home neuf (`research/2026-12-19-0.1.23/mac-published/`). Le paquet nomme le commit du tag, `aa8f23b`. Un processus serveur a répondu à une page par 200 et `113`, puis par 200 et `227` après l'écrasement de la page. Par MCP la commande installée a donné pour trois cas de `tests/programs/errors.rs` ce que Rust natif a donné là : `Box<dyn Any>` à `errors.rs:101:15` pour une valeur lancée avec `panic_any`, `attempt to exponentiate with overflow` à `<toolchain>/lib/rustlib/src/rust/library/core/src/num/mod.rs:437:5`, et pour un abandon après une panique rattrapée le genre `abort` à `errors.rs:90:25`, là où Rust natif finit par SIGABRT et ne nomme aucun lieu. Avec un cargo home écrit dans une autre casse, le corps, `printed` et le journal ont nommé `<cargo-home>` et non le chemin. Sur les 372 tests du tag, chacun lancé seul et sans cible nommée, 290 ont réussi en entier, 2 ont réussi sans une partie (le pic de mémoire, la comparaison par `/proc`), 8 ont annoncé ok avec tout leur corps laissé de côté parce que l'agent avait remplacé `mkfifo`, aucun n'a échoué, 25 ont été ignorés et 47 laissés de côté par les règles de la machine de la vérification. Son premier checkout avait pris la branche du même nom au lieu du tag ; l'exécution comptée a utilisé le nom complet du tag.
- Avant la publication le même agent y avait lancé le commit `0fd5a12` (`research/2026-12-19-0.1.23/mac-0fd5a12/`), une exécution que la vérification ci-dessus ne nomme pas : sur ses 371 tests 290 ont réussi en entier, 2 sans une partie, 8 ont annoncé ok avec tout leur corps laissé de côté, aucun n'a échoué, 25 ont été ignorés et 46 laissés de côté.
- Le README que crates.io affiche pour la 0.1.23 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois. Au moment où ceci a été écrit, le MCP Registry listait la 0.1.21 comme version la plus récente ; ni la 0.1.22 ni la 0.1.23 n'y sont inscrites. L'inscription est l'étape du coordinateur et sera notée quand elle y sera.

En dehors du magasin propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

### Erreurs de la 0.1.23 et leurs enseignements

- **La première mesure a été perturbée par celui qui mesurait.** Pendant que `measure.py` tournait, le développeur a compilé et lancé des tests dans le même fil, pour la correction que le Mac avait demandée, et a compté sur le script pour répéter un lancement perturbé. Le script ne remarque que ce qui franchit son seuil. La mesure a été arrêtée et jetée, et elle a tourné une nouvelle fois depuis son début pendant que le code et les tests reposaient. La règle : tant qu'une mesure tourne, le fil qui mesure écrit des documents et rien d'autre.
- **Du code du produit a changé après que l'état a été annoncé comme fixe.** Trois descriptions d'outils ont été écrites dans le programme après le commit que le relecteur et le Mac avaient reçu. Des mots seulement, mais ils sont publiés, et une vérification vaut pour l'état qu'elle a lu. La règle existait depuis la 0.1.21 ; ce qui a manqué, c'est de prendre une description pour du code. L'état fixe a été nommé de nouveau, avec la commande qui montre la différence.
- **Une vérification qu'il ne reste rien ne tenait rien sur la plateforme pour laquelle elle était écrite.** La voie de `ps` a été essayée sous Linux en la forçant là, où `ps` montre l'environnement de tout processus de l'utilisateur. Sous macOS il ne montre pas celui d'un programme du système, et la liste était vide précisément pour les assistants que les tests cherchent. Forcer une voie sur une autre plateforme montre que le code tourne, non que son sol y tient. La règle : une vérification qui attend une liste vide doit d'abord trouver ce qu'elle cherche, sur la même machine, dans le même lancement.
- **Un changement de ce qui apparaît derrière l'interface n'est pas passé par l'exécution profonde avant `full`.** Le remplacement d'un lieu a touché aussi le chemin de la toolchain dans ce qu'une page imprime, et le test des 172 pages de la revue compare cette sortie au programme natif octet pour octet. `quick` lance un échantillon de leurs entrées et a réussi ; `full` les a toutes lancées et a échoué dans le domaine `random-deep`, après 45 minutes. La comparaison lit maintenant le substitut pour le dossier de la toolchain et rien d'autre, une mutation qui change une ligne de la sortie la fait toujours passer au rouge, et `full` a tourné de nouveau. La règle : un changement de ce que contient une réponse derrière l'interface lance la comparaison profonde avant `full`.
- **Une étape qui ne peut pas être défaite a tourné derrière une commande dont un tube avait avalé l'échec.** L'envoi de `main` et du tag était écrit dans une chaîne avec `cargo publish`, sa sortie passée par `tail`. L'envoi a échoué, parce que la branche de travail sur le serveur portait le nom du tag, `v0.1.23` ; la chaîne a vu le succès de `tail` et a publié le crate. L'envoi a été répété aussitôt avec les noms complets, et le tag et le crate sont le même commit. Les règles, désormais dans la procédure de publication : chaque étape est une commande à elle dont le code de sortie est lu avant la suivante, et une branche de travail ne porte jamais le nom d'un tag.
- **Une longueur se tenait à côté de la liste qu'elle compte, et une correction n'a changé que la liste.** La correction de `panic_any` a ajouté une septième fonction aux fonctions autour d'une requête ; le nombre qu'une liste gardée doit avoir pour être reprise est resté six. Rien n'a répondu faux : chaque préparation d'une page recherchait les fonctions et prenait 2.6 ms de plus qu'avec la 0.1.22. La mesure l'a trouvé, dans les trois paires. Le développeur avait vu la première paire, arrêté la passe, puis lu un fichier pendant que le script le réécrivait, pris la différence pour la dispersion de la machine et l'avait annoncé ; la phase entière, lue après sa fin, disait autre chose. La liste est maintenant un tableau de cette longueur, de sorte que le compilateur tient les deux ensemble. La règle : un fichier d'une mesure ne se lit que lorsque l'exécution a fini de l'écrire, et une différence d'un tiers n'est pas de la dispersion tant que deux exécutions du même programme ne la montrent pas.
- **Une ligne qui dit qu'une partie n'a pas tourné était imprimée là où personne ne lit.** Le harnais de tests ne montre la sortie d'un test que lorsqu'il échoue. Le relecteur l'a trouvé en lisant ; les lignes vont maintenant dans un fichier que l'on compte.

## 0.1.22 (2026-12-19)

La 0.1.22 porte sur les workspaces. Un projet dont le `Cargo.toml` nomme des membres à côté de son paquet répondait 501 jusqu'ici. Une matrice de 41 projets de ce genre a d'abord été posée à côté de `cargo run`, avec la 0.1.21 installée et avec une compilation où ce seul refus était désactivé : aucun projet n'a répondu par une autre valeur que celle affichée par `cargo run`, les membres nommés par un motif ont répondu 500 là où `cargo run` tourne, et une forme a répondu là où `cargo run` échoue. Le refus a disparu, les motifs sont suivis, et la matrice, 49 projets désormais, fait partie des tests. Avant la publication, un agent qui n'a pas écrit le code et l'agent de vérification sur un Mac ont trouvé des chemins vers une réponse fausse, vers un serveur qui attend et vers une question qu'un programme derrière l'interface pouvait poser sur des fichiers cachés, l'un d'eux dans les versions 0.1.19 à 0.1.21 publiées ; ils sont fermés et décrits ci-dessous. La 0.1.22 est développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sur la base de la 0.1.21.

### Workspaces

- **Un workspace avec des membres tourne.** La page est, comme avant, le paquet à la racine du workspace, et ses membres sont des bibliothèques locales comme toute dépendance de chemin : la page les utilise, un changement dans l'un donne le nouveau résultat à la requête suivante, et le lockfile est celui qu'écrit `cargo run`, avec chaque membre dedans, même un membre que personne n'utilise. Un `[workspace]` vide à côté d'une dépendance de chemin, qui fait de lui-même de cette bibliothèque un membre, était refusé lui aussi et tourne maintenant.
- **Ce qu'un workspace donne à ses membres est pris comme cargo le prend :** `[workspace.package]` avec version et édition, `[workspace.dependencies]` avec un chemin, avec des features et prise comme optionnelle, dans les dev et build dependencies, `[workspace.lints]` pour les membres qui les demandent et pour la page, `[workspace.metadata]`, les profils et le `resolver` de la racine, y compris un profil pour un seul paquet. Un profil dans le manifeste d'un membre n'est pas regardé, comme avec cargo.
- **Un membre que personne n'utilise ne gêne pas.** Aucune feature qu'il demande n'atteint un membre qu'il partage avec la page, avec le resolver 1, 2 et 3. Son script de build et sa macro procédurale ne tournent nulle part, ce qu'un test tient avec une marque qu'un tel script laisserait, et sa source n'est pas lue, si bien qu'une source qui ne compile pas n'arrête rien. Un membre que la page utilise et qui a un script de build est refusé avec 501 et son nom, comme toute bibliothèque locale.
- **Des membres par un motif.** `members = ["crates/*"]` est suivi avec `*`, `?` et un ensemble entre crochets, dans n'importe quelle partie du chemin, et `exclude` retire des dossiers comme avec cargo. 18 motifs sont posés à côté de `cargo run` dans un test : un nom qui commence par un point est rencontré, `[!ab]` exclut et `[^ab]` non, un motif qui rencontre un fichier n'en tire aucun membre, et un motif qui ne rencontre rien échoue comme cargo échoue. `./` devant un chemin dans `members` et dans `exclude` est pris comme cargo le prend. Un motif avec `**` est refusé avec 501, de même qu'un motif qui rencontre plus de 256 dossiers, un motif pour lequel plus de 4096 entrées de dossiers seraient lues et un motif avec une partie de plus de 255 caractères ou de plus de 16 `*`.
- **Tant que l'interface pour les programmes est active, `members = ["crates/*"]` répond 501.** Un motif de cargo rencontre des noms qui commencent par un point, si bien que sa réponse dirait à un programme derrière l'interface si un tel nom est là. Une partie d'un motif qui commence par `*`, `?` ou un ensemble qui contient le point y est refusée, et la réponse nomme l'issue : `members = ["crates/[a-z]*"]`, qui tourne avec et sans l'interface, ou les membres un par un. Sans l'interface, `crates/*` tourne comme avec cargo.
- **Le dossier sous un motif est surveillé.** Un dossier qui y arrive, un dossier qui reçoit son manifeste plus tard et un dossier qui s'en va changent le workspace à la requête suivante, sans redémarrage et sans changement d'un fichier lu auparavant ; le lockfile suit. Le dossier est surveillé par les noms qu'il contient, si bien qu'un membre qui arrive est vu aussi quand l'heure du dossier est reculée, comme `tar` et `rsync -t` la règlent. Il en va de même pour un membre qu'un agent écrit par `write` de l'interface.
- **Un membre passe les vérifications d'une dépendance de chemin avant que son manifeste soit lu :** un membre atteint par un lien ou hors du dossier servi et un membre dont le manifeste n'est pas un fichier ordinaire sont refusés avec 501, et, quand l'interface est active, aussi un membre sous un nom qui commence par un point. Un tube nommé à la place du manifeste d'un membre sous `.m/*` reçoit 501 aussitôt avec l'interface active. Un dossier que `exclude` nomme n'est ni vérifié ni lu, comme avec cargo : un tube nommé à la place de son manifeste n'arrête rien. Un membre nommé par un chemin absolu est refusé avant que cargo ne soit interrogé.

### Là où `cargo run` n'exécute pas la page

- **`default-members` sans le paquet de la racine est refusé avec 501.** `cargo run` dans un tel dossier cherche un binaire parmi les membres par défaut et ne prend pas la page ; la compilation de sonde y répondait 200 avec la page. La raison nomme `default-members` et `cargo run -p`.
- **Des `default-members` qui nomment un membre à côté du paquet de la racine sont refusés avec 501 eux aussi.** `cargo run` dans un tel dossier compile chaque membre par défaut et unit leurs features à celles de la page. Avec un membre par défaut qui active une feature d'une bibliothèque que la page utilise, `cargo run` a affiché `100` là où la page seule affiche `1`, avec les resolvers 1, 2 et 3 ; un membre par défaut qui ne compile pas arrête `cargo run` ; et un membre avec son propre binaire laisse cargo incapable de dire quel binaire lancer. Le premier candidat ne refusait que la dernière forme et répondait 200 avec `1` pour les autres, ce que la revue indépendante a trouvé. Avec `default-members = ["."]`, ou sans la clé, la page tourne comme avant.
- **Un refus dû à la forme du workspace n'écrit aucun lockfile.** L'agent de vérification a trouvé sur le Mac que la 0.1.21 écrivait `Cargo.lock` au démarrage d'un projet qu'elle refusait ensuite, là où `cargo run` échoue avant d'en écrire un. Pour un workspace sans paquet à sa racine, pour les deux formes de `default-members` ci-dessus, pour un motif avec `**` et pour un manifeste trop grand, le refus vient maintenant avant le lockfile, ce que des tests tiennent.
- **Le dossier servi comme membre d'un workspace au-dessus reste refusé,** désormais avec cette raison quand l'interface est éteinte : le lockfile, les profils et `[patch]` d'un tel projet se trouvent hors du dossier servi. Rien n'est écrit, ni dans le dossier servi ni au-dessus.

### Sécurité et exactitude : un manifeste d'une bibliothèque locale de plus de 16 MiB, dans les versions 0.1.19 à 0.1.21 publiées

- **Un changement dans le `Cargo.toml` d'une bibliothèque locale de plus de 16 MiB n'était pas vu, et la page continuait de répondre avec l'ancienne valeur.** Trouvé par la revue indépendante, avec une dépendance de chemin dont le manifeste fait 18 MB et dont la feature par défaut est remplacée par une autre de même longueur : `cargo run` affiche `100` puis `1` ; les versions 0.1.19, 0.1.20 et 0.1.21 telles qu'installées depuis crates.io ont répondu 200 avec `100` les deux fois. La 0.1.18 répondait 500 pour un tel projet. Le manifeste était lu en entier pour cargo, mais il n'était surveillé pour les changements que jusqu'à 16 MiB, et au-delà seulement comme « un grand fichier ». La 0.1.21 avait noté qu'un manifeste d'une bibliothèque de 17 MiB est accepté ; c'était l'erreur.
- **Désormais un tel manifeste est refusé avec 501 et la raison, sans être lu, et aucun lockfile n'est écrit,** pour un membre d'un workspace, utilisé ou non, comme pour une dépendance de chemin. `cargo run` lit un manifeste de cette taille ; un projet qui en a un doit le rendre plus petit pour tourner ici. Un test pose les trois formes sans et avec l'interface, fait passer chacune de petite à grande et retour, et change un grand manifeste à longueur égale.

### Ce que la revue a trouvé dans le premier candidat de la 0.1.22

Outre les deux points ci-dessus (des `default-members` à côté de la racine et le manifeste trop grand), sur l'état `2dc276b`, rien de cela n'ayant été publié :

- **Un motif avec beaucoup de `*` pouvait retenir la préparation pour de bon.** La comparaison d'un motif avec un nom essayait chaque façon de découper le nom ; `*a*a*a*a*a*a*a*a*b` contre un nom de 60 lettres `a` attendait plus de 30 secondes là où `cargo run` répond aussitôt, et un agent pouvait écrire un tel manifeste par l'interface. La comparaison ne revient plus désormais qu'au dernier `*`, et une partie avec plus de 16 `*` ou plus de 255 caractères est refusée.
- **Le manifeste d'un membre derrière un lien était ouvert et lu alors que le membre était refusé.** La réponse était 501 et rien du fichier n'atteignait une réponse ou le journal, mais le fichier derrière le lien, y compris un fichier hors du dossier servi, était ouvert à chaque requête pour voir s'il avait changé. Un membre n'est désormais surveillé qu'après avoir passé ses vérifications ; un membre refusé est surveillé sans suivre de lien, si bien que le projet tourne à la requête suivante dès que le lien a disparu. Avec un tube nommé derrière un tel lien, la première réponse prenait 30 secondes sans l'interface, parce que cargo était interrogé dans le vrai dossier pour la raison ; cette question n'est plus posée dès qu'un membre est refusé.
- **Derrière l'interface, un motif disait à un programme si un nom qui commence par un point existe.** Les motifs de cargo rencontrent de tels noms, et la réponse à `members = ["?env"]` était 200, 500 ou 501 selon ce qui se trouvait là ; `[.]hid/secret` disait la même chose d'un chemin deviné sous un tel nom. Tant que l'interface est active, une partie d'un motif qui commence par `*`, `?` ou un ensemble qui contient le point, et une partie écrite avec un point au début, est désormais refusée avec 501 avant qu'aucun dossier ne soit listé. `crates/[a-z]*` et `crates/lib-*` tournent derrière l'interface ; `crates/*` ne tourne que sans elle. Un test pose onze formes avec six états chacune d'un tel nom et tient que la réponse, l'état que décrit l'interface, le lockfile et le journal sont les mêmes.
- **`exclude = ["./m/out"]` n'excluait pas, et `members = ["./m/*"]` répondait 500** là où `cargo run` tourne. Les deux sont maintenant pris comme cargo les prend.
- **Sur un Mac, un nom dans `members` dans une autre casse que celle du dossier était refusé comme « atteint par un lien ».** Le système de fichiers habituel n'y distingue pas les majuscules des minuscules, si bien que `m/A` atteint le dossier `m/a`, et cargo le prend. Il est toujours refusé avec 501, désormais avec la raison que le nom n'est pas celui du dossier, et avant qu'un lockfile ne soit écrit ; trouvé par l'agent « Rusterpret Debugger ». Sous Linux, cela ne peut pas être atteint, si bien que ce n'est vérifié que sur le Mac.

### Pas encore pris en charge dans la 0.1.22

- Un workspace sans paquet à sa racine, le dossier servi comme membre d'un workspace au-dessus, des `default-members` qui laissent la page de côté ou nomment un membre à côté d'elle, un motif de membres avec `**`, avec plus de 256 dossiers ou avec plus de 16 `*` dans une partie, un membre nommé par un chemin absolu, et, sur un système de fichiers qui ne distingue pas les majuscules des minuscules, ni les deux formes Unicode d'une lettre (APFS), un nom dans `members` ou dans `path` qui n'est pas écrit comme le dossier.
- Un `Cargo.toml` d'un membre ou d'une dépendance de chemin de plus de 16 MiB.
- Tant que l'interface est active, un motif de membres avec une partie qui commence par `*`, `?` ou un ensemble qui contient le point, comme `crates/*`. Sans l'interface, il tourne.
- Un membre atteint par un lien, hors du dossier servi ou, quand l'interface est active, sous un nom qui commence par un point.
- `[patch]` et `[replace]`, les dépendances avec un script de build ou une macro procédurale, `links`, et ce que la 0.1.21 énumère au-delà.

### Tests

- La suite compte 362 tests là où la 0.1.21 en comptait 315 : 356 tournent dans `quick`, et six y
  sont ignorés, à savoir le benchmark, le test d'endurance et les quatre du démarrage à froid. 28
  des nouveaux sont des cas de la matrice, chacun à côté de `cargo run` d'un jumeau de son projet,
  dont cinq sans l'interface seulement, parce qu'ils nomment leurs membres par `crates/*`. 20 sont
  écrits à la main : les motifs à côté de cargo, les vérifications d'un membre avant que son
  manifeste soit lu, les refus sans lockfile, le membre qui arrive et qui s'en va, y compris avec
  l'heure de son dossier reculée, le script de build d'un membre que personne n'utilise, la source
  qui arrive après son manifeste, le manifeste de même longueur, le manifeste de plus de 16 MiB,
  les `default-members` à côté de la racine, le membre derrière un lien et le manifeste qui devient
  un lien, le nom dans une autre forme d'une lettre, le motif de beaucoup de `*`, `./` devant un
  chemin, `exclude`, le dossier servi sous un workspace, et le test qu'aucune réponse derrière
  l'interface ne dépend d'un nom qui commence par un point. Un test de la 0.1.21, qui tenait le
  refus des membres, a disparu.
- Deux cas de la matrice qui étaient des tests dans le premier candidat ont disparu avec les
  décisions ci-dessus : `default-members = [".", "u"]` et le membre que personne n'utilise avec un
  manifeste de 17 MiB y répondaient 200 et répondent 501 maintenant, ce que les nouveaux tests
  tiennent.
- 40 mutations du nouveau code ont été compilées (`research/2026-12-17-0.1.22/mutations.txt`) : 33
  font passer leurs tests au rouge. Des sept qui restent vertes, deux ne changent que le temps d'un
  démarrage et d'une requête, ce que la mesure montre ; une retire un second refus d'un workspace
  sans paquet à sa racine, qu'un refus antérieur couvre ; une garde une partie d'un motif là où rien
  ne se trouve et une laisse `exclude` retirer un membre nommé par lui-même, et cargo répond de même
  pour les deux ; et deux concernent le nom dans une autre casse, que seul un système de fichiers
  qui confond la casse peut montrer.

### Mesuré

Mesuré contre la 0.1.21 telle qu'installée depuis crates.io, avec les deux programmes à tour de
rôle, sur un AMD Ryzen 9 3950X pendant qu'un processus d'un autre utilisateur occupait un
processeur ; les tableaux sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **Surveiller chaque manifeste par ses octets coûte à chaque requête d'un workspace avec beaucoup
  de membres.** Une page avec cinq bibliothèques locales comme membres répond à une requête
  inchangée en 0.72 ms, médiane de 20 tours. Avec 200 membres de plus sous un motif, elle prend 5.02
  ms : avant chaque requête, le serveur lit le manifeste de chaque membre et les noms dans le
  dossier du motif, environ 0.02 ms par membre. Un démarrage y prend 627.76 ms contre 262.75 ms avec
  cinq membres, et la première requête après l'arrivée d'un membre 932.80 ms contre 387.24 ms. C'est
  le prix de ne pas se fier à l'heure d'un fichier ; une façon de ne le payer que lorsque quelque
  chose a changé reste un travail ouvert.
- **Cinq bibliothèques locales comme membres démarrent plus vite que comme dépendances de chemin :**
  262.75 ms contre 312.62 ms, parce que cargo est interrogé une fois pour tous les membres et non
  une fois pour chaque manifeste. La première requête après un changement dans la feuille prend
  45.39 ms contre 43.21 ms.
- **Le même projet sans workspace répond comme avec la 0.1.21,** à 0.02 ms près par requête : un
  démarrage 312.62 ms contre 313.30 ms, une requête inchangée 0.63 ms contre 0.61 ms, la première
  requête après un changement dans la feuille 43.21 ms contre 41.87 ms. Les 0.02 ms sont la question
  de savoir si le manifeste d'une bibliothèque locale est un lien, posée avant qu'il soit lu.
- **Le projet du premier crate, trois passes chacun :** un démarrage ultérieur 118.69 à 130.03 ms
  contre 115.96 à 125.19 ms, la première requête après un changement de `Cargo.toml` 115.19 à 116.92
  ms contre 115.45 à 116.24 ms.
- **Les pages répondent comme dans la 0.1.21 :** chaque ligne du benchmark se recoupe, une requête
  inchangée 0.161 à 0.192 ms contre 0.158 à 0.199 ms, la première requête après un changement d'une
  page de 196 lignes 36.29 à 37.04 ms contre 36.75 à 40.40 ms, une requête arrêtée par la limite de
  pas 524.94 à 528.72 ms contre 518.00 à 525.34 ms. Des onze pages des tests interrogées 2,000 fois,
  `system.rs` se situe au-dessus de ce que montrait la 0.1.21, 0.520 à 0.535 ms contre 0.498 à 0.506
  ms, et `doubled.rs` en dessous ; la raison n'a pas été examinée.
- **Le programme est plus gros de 2.7 pour cent :** 2,471,544 octets contre 2,407,392 pour la
  compilation de la 0.1.21.
- Rien de la 0.1.22 n'a été mesuré sur un Mac.

### Vérification de la 0.1.22

`testctl.py full` est passé sur `79599a0`, sur une copie isolée, avec le client de référence.
Exécuté, les dix-sept domaines : format et lint du programme, du paquet de fuzzing et de l'invité,
les 356 tests dont 6 ignorés, la page du playground, la vérification avec le SDK TypeScript 1.32.2,
les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté
comme avant, la passe aléatoire profonde avec la graine 1797668035 sur 20,000 tours, 181 s de
fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget pour aucune, le démarrage à
froid avec 4 tests en 541 s et le paquet. Repris d'une passe antérieure : rien. Sauté : Miri et
Loom, qui n'ont rien à vérifier. Incomplet : rien. Aucune planification n'est en place. Le démarrage
à froid est aussi passé seul avant chaque push qui touchait le chemin vers cargo, sur les états
devenus `81a84aa` et `8886800`. Les commandes du README ont tourné sur la compilation release de
`8886800`. Dans tout cela, le programme est celui de `8886800` : les commits qui le suivent changent
des tests, des documents et des relevés.

Après cette passe, seuls des documents ont changé ; `quick` est passé sur l'état final avec 356
tests.

Un agent de l'équipe qui n'a pas écrit le code a vérifié le candidat en trois tours à côté de
`cargo run` (branche `review-0.1.22`, `7c8cf03`, `research/2026-12-19-0.1.22-review/`). Sur le
premier candidat `2dc276b`, il a trouvé, avec 39 sondes : la mauvaise valeur avec `default-members`
à côté de la racine, le changement au-delà de 16 MiB qui n'est pas vu, y compris dans la 0.1.21
publiée, le motif qui retient la préparation, le manifeste lu derrière un lien, `./` devant un
chemin, et un membre qui arrive pendant que l'heure de son dossier est reculée. Sur `2eb8059`, tout
cela était corrigé, et il a trouvé qu'un motif derrière l'interface renseignait sur un chemin deviné
sous un nom avec un point. Sur `8886800`, il n'a rien trouvé : 27 formes d'un motif, chacune comme
`members`, `exclude` et `default-members`, face à sept états d'un nom avec un point, 567 démarrages
d'un serveur avec l'interface, ont donné une réponse par forme, avec statut, corps et lockfile ; un
membre nommé en toutes lettres sous un nom avec un point cause un `stat` et aucune ouverture ni
aucun listage ; un nom avec un tréma et une espace, et des chemins avec `//`, `./` et `x/..`, ne
sont pas refusés à tort ; et les 39 sondes répondent comme `cargo run`. Non vérifié par cet agent
sur `8886800` : la suite, les mutations, `full`, macOS, le test ajouté dans `34242eb`, et le
manifeste qui devient un lien, qu'il a lu sans le lancer.

Sur un Mac à puce Apple Silicon (macOS 27.3, APFS), l'agent « Rusterpret Debugger » a lancé
`2dc276b`, `2eb8059` et `8886800` (`research/2026-12-17-0.1.22/mac-8886800/`). Sur `2dc276b`, il a
trouvé le manifeste de 17 MiB qui répondait 200 et le nom dans une autre casse qui était déclaré
lien. Sur `8886800`, sans cible nommée : sur 361 tests, 298 ont réussi, aucun n'a échoué, 13 ont été
ignorés et 50 laissés de côté par les règles de la machine de la vérification. La matrice des
workspaces, 36 cas avec 327 requêtes : 221 réponses avec la valeur de `cargo run`, 33 avec le même
type d'échec, 73 avec 501, et aucune avec une autre valeur. Un nom dans une autre casse, comme
membre et comme dépendance de chemin, a répondu 501 avec la raison du nom dans les deux modes, et
aucun lockfile n'était là ni avant le démarrage, ni après la réponse, ni à la fin. Nouveau là-bas :
un nom dont la forme Unicode diffère de celle du dossier est refusé dans les huit combinaisons où
cargo tourne, ce qui est une limite de cette version. Sur `2eb8059`, le lockfile était celui de
cargo octet pour octet dans les 28 états des deux cas qui le changent. Le test ajouté après
`8886800` n'a pas tourné sur un Mac, et rien n'y a été mesuré.

Ajouté après la publication, le 2026-12-19 : l'agent « Rusterpret Debugger » a vérifié la version
publiée sur le Mac (macOS 27.3 sur arm64, APFS ; `research/2026-12-17-0.1.22/mac-v0.1.22/`). Le
paquet de crates.io, installé avec `--locked`, nomme le commit du tag, `20153e5`. Une page a changé
sous un même processus du serveur et a répondu 200 avant et après. La suite du tag, lancée sans
nommer de cible : sur 362 tests 299 ont réussi, aucun n'a échoué, 13 ont été ignorés et 50 laissés
de côté, les mêmes 50 que sur `8886800` ; le test ajouté après `8886800`, celui d'un membre nommé
dans une autre forme d'une lettre, y a réussi. Un workspace avec `members = ["crates/*"]` a répondu
200 avec la valeur de `cargo run` sans l'interface et 501 avec l'indication avec `--api`, et
`crates/[a-z]*` a répondu 200 avec cette valeur avec `--api`. Un membre nommé dans l'autre forme
Unicode de son dossier a répondu 501 avec la raison du nom dans les deux modes, là où cargo a
tourné, et il n'y avait pas de lockfile avant le démarrage, quand le serveur était prêt, après la
réponse ni à la fin.

### Publication de la 0.1.22

Publié le 2026-12-19 : le commit `20153e5` avec le tag `v0.1.22` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.22 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite l'installation a été exécutée comme un utilisateur l'exécute, hors du checkout, sous Linux (`research/2026-12-17-0.1.22/publication/`) :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.22 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution entière a pris 16.0 secondes, la compilation 14.4 secondes, avec une charge de 5.4 au début. Le premier démarrage de la commande installée a pris 15.1 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le changement de `6 * 7` en `6 * 8`. La commande installée fait 2,471,544 octets, autant que la compilation dans le checkout.
- Ce qui est nouveau dans cette version, avec la commande installée, sur des projets posés pour cela, chacun à côté de `cargo run` dans un jumeau. Un projet avec `members = ["crates/*"]`, un membre que la page utilise et un que personne n'utilise a répondu 200 avec `1`, comme l'a affiché `cargo run`, puis `2` après un changement du membre, et après l'arrivée d'un troisième membre sous le motif, le lockfile du projet le nommait et était octet pour octet celui de `cargo run`. Le même projet avec `--api` a répondu 501 avec la raison qui nomme `crates/[a-z]*`, et n'a écrit aucun lockfile ; avec `members = ["crates/[a-z]*"]` et `--api`, il a répondu 200 avec `1` et le lockfile de cargo. Un projet dont les `default-members` nomment à côté de la racine un membre qui active une feature a répondu 501 sans lockfile, là où `cargo run` a affiché `100`. Un membre avec un manifeste de 18,480,072 octets a répondu 501, là où `cargo run` a affiché `1`, et 200 avec `1` une fois le manifeste rendu petit.
- Une mise à jour : la même ligne, exécutée pour un répertoire dans lequel `rusterpret` 0.1.21 avait été installé depuis crates.io, l'a remplacé par la 0.1.22 en 15.4 secondes, la compilation 14.1 secondes. Le premier démarrage ensuite a préparé de nouveau la bibliothèque standard et affiché son adresse après 15.0 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.21 est resté dans le dossier de cache à côté du nouveau, avec 101 Mo et 101 Mo. La commande qu'elle a installée fait 2,471,544 octets. Le premier essai de cette vérification a échoué avant d'atteindre l'installeur : le script de la vérification a installé la 0.1.21 avec la toolchain stable du dossier depuis lequel il était appelé ; la 0.1.21 a ensuite été installée avec la toolchain épinglée, et la vérification a été relancée.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 Go), que rustup a définie par défaut, puis `rusterpret` 0.1.22. 38.1 secondes au total, 14.5 secondes pour la compilation. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 17.9 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,475,512 octets, 3,968 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné.
- Un clone neuf du dépôt, sur `20153e5` avec le tag `v0.1.22` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` est passé à sa première exécution, avec 356 réussis et 6 ignorés, en 151.1 secondes. Il a tourné une fois.
- Le README que crates.io affiche pour la 0.1.22 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois. Au moment où ceci a été écrit, le MCP Registry listait la 0.1.21 comme version la plus récente ; l'inscription de la 0.1.22 est l'étape du coordinateur et sera notée quand elle y sera.
- Ajouté le 2026-12-19 : la 0.1.22 n'est pas inscrite dans le MCP Registry. Deux codes d'appareil de la connexion, de 09:11 et 09:28 UTC le 2026-12-19, ont expiré sans confirmation. Le registre liste la 0.1.21 comme version la plus récente, depuis le 2026-12-19, 05:04 UTC, et la 0.1.16.

Hormis le stock propre à cargo des crates téléchargés, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Erreurs de la 0.1.22 et leurs enseignements

- **Une limite a été appliquée là où un fichier est surveillé et non là où il est lu.** Depuis la
  0.1.19, un fichier de cargo de plus de 16 MiB n'est pas lu. Le manifeste d'une bibliothèque locale
  était lu sans cette limite et surveillé avec elle, et les deux moitiés ensemble ont donné une page
  qui gardait une ancienne valeur. La 0.1.21 a même noté, comme décision, qu'un tel manifeste est
  accepté, et un test tenait le 200. Une limite appartient à la lecture, et la surveillance ne doit
  jamais voir moins que ce que la lecture a pris.
- **La question était « quel binaire cargo lancerait-il », et elle aurait dû être « que compile
  cargo ».** Le premier candidat refusait un membre par défaut avec un binaire et servait la page à
  côté de tout autre membre par défaut. `cargo run` les compile tous et unit leurs features, si bien
  que la page répondait avec une autre valeur qu'en natif. La matrice avait le cas, avec un membre
  qui ne changeait rien, et elle concordait.
- **Une comparaison de motifs a été écrite par récursion et personne n'a chronométré son pire cas.**
  18 motifs ont été posés à côté de cargo pour ce qu'ils rencontrent, aucun pour le temps qu'ils
  prennent.
- **Un membre a été mis sur la liste de ce qui est surveillé avant d'être vérifié.** La vérification
  l'a refusé, et la surveillance l'a lu quand même, à travers un lien.
- **Un oracle a d'abord été appelé une limite connue.** Un motif derrière l'interface disait si un
  nom avec un point existe. La première réponse a été de le noter pour une version ultérieure ; le
  relecteur a ensuite montré qu'il atteignait chaque chemin deviné sous un tel nom. Il est fermé
  pour toutes les formes maintenant, au prix que `crates/*` ne tourne pas derrière l'interface.
- **Le développement s'est arrêté 33 heures avec un commit qui n'était que local.** Le fil qui a
  construit le premier candidat s'est terminé au milieu d'une mesure, et son dernier commit restait
  dans son worktree. Le coordinateur l'a poussé depuis là. Chaque tour se termine maintenant par un
  push, vers une branche `wip/` quand l'état n'est pas prêt.
- **Une mesure a été commencée deux fois sur du code qui a changé ensuite.** Une fois dans le
  premier fil, et une fois de plus sur `2dc276b`, dix minutes avant que les résultats de la revue
  n'arrivent. Rien de l'une ni de l'autre n'est utilisé. La mesure de la publication tourne après le
  verdict de la revue.

## 0.1.21 (2026-12-17)

La 0.1.21 porte sur les projets de plusieurs crates qui dépendent les uns des autres. Avant tout
changement, une matrice de 37 projets de ce genre a été posée à côté de `cargo run` : aucun n'a
répondu avec une autre valeur, deux ont répondu 500 là où `cargo run` fonctionne, et le lockfile
différait de celui de `cargo run` sous deux formes. C'est corrigé, et la matrice fait désormais
partie des tests. Deux tests qui avaient échoué une fois chacun sous la charge des autres pendant le
travail sur la 0.1.20 ne dépendent plus du temps. La 0.1.21 est développée et testée sous Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), au-dessus de la 0.1.20.

### Des crates qui dépendent les uns des autres

- **Une bibliothèque locale nommée seulement pour une autre cible n'arrête plus le projet.** Une
  bibliothèque sous `[target.'cfg(windows)'.dependencies]`, ou sous `cfg(target_os = "macos")` sous
  Linux, n'est pas compilée, et `cargo run` fonctionne. La 0.1.19 et la 0.1.20 répondaient 500, « no
  matching package named ... found » (montré avec les deux telles qu'installées ; les versions
  antérieures n'ont pas été relancées) : la copie du projet sur laquelle cargo travaille ne
  contenait pas le manifeste de cette bibliothèque. La copie contient maintenant le manifeste de
  chaque dépendance de chemin que nomment les manifestes, y compris d'une qui n'est pas compilée, et
  des bibliothèques qu'une telle bibliothèque nomme elle-même. Elle passe avant cargo les mêmes
  vérifications qu'une bibliothèque compilée : un chemin qui sort du dossier servi et un manifeste
  qui n'est pas un fichier régulier sont refusés avec 501. Un changement de son manifeste est suivi
  comme celui de tout autre. Tant que l'interface est active, une telle bibliothèque sous un nom qui
  commence par un point est refusée comme une bibliothèque compilée ; le premier candidat y
  répondait 200, ce qu'a trouvé la revue indépendante.
- **Une bibliothèque nommée par un chemin absolu dans un manifeste et par un chemin relatif dans un
  autre est refusée avec 501 et la raison.** Sans l'interface, la 0.1.19 et la 0.1.20 répondaient
  500 avec le « package collision in the lockfile » de cargo : le chemin absolu mène cargo au
  dossier servi et le relatif à sa copie, et cargo prend les deux pour des paquets différents.
  `cargo run` exécute un tel projet ; ici il doit nommer la bibliothèque par un chemin relatif dans
  les deux manifestes. Avec l'interface active, un chemin absolu reste refusé comme avant.
- **Ce qui, d'après la matrice, répond comme `cargo run`,** chaque cas avec et sans l'interface, à
  un premier et à un second démarrage, à deux requêtes de suite et après des changements des
  fichiers sans redémarrage : une bibliothèque que deux autres partagent, avec un seul `static`, une
  chaîne de trois, une bibliothèque renommée avec `package`, deux versions d'une bibliothèque et
  d'un crate, un nom pour deux bibliothèques différentes dans deux crates, des features réunies
  entre plusieurs utilisateurs, une bibliothèque optionnelle avec sa feature active et inactive, des
  features par défaut désactivées, un crate avec un crate à lui, un type d'un crate qui traverse une
  bibliothèque et la page, une dépendance dev et une dépendance build d'une bibliothèque, un cycle
  par une dépendance dev, des `[lints]` qui ne valent que pour leur propre paquet, `--cfg` venant de
  l'environnement et d'une configuration dans la page, une bibliothèque et un crate, un lint refusé
  qui est plafonné pour un crate, un profil pour un paquet et pour `"*"`, des destructeurs de deux
  bibliothèques qui écrivent dans un `static` d'une troisième, un trait d'une troisième bibliothèque
  utilisé de façon générique, par `dyn` et par son `TypeId`, un type dont la disposition change dans
  la feuille puis revient, des modules de même nom dans deux bibliothèques, un nom de crate et un
  chemin de source qui diffèrent du paquet, une bibliothèque dans le dossier d'une autre, et un
  changement de la version et de l'édition de la feuille.

### Le lockfile

- **Un lockfile perd ce que `cargo run` en retire.** Quand une bibliothèque cesse d'en utiliser une
  autre, `cargo run` écrit le lockfile sans cette arête et sans le paquet dont plus personne n'a
  besoin. La 0.1.19 et la 0.1.20 laissaient un tel lockfile tel quel, parce que cargo l'accepte avec
  `--locked` ; chaque réponse était juste, le fichier n'était pas celui de `cargo run`. Désormais un
  lockfile qui nomme un paquet local que le plan de cargo ne contient pas est donné à cargo dans la
  copie, et il est réécrit quand cargo l'y change, et seulement alors : un lockfile avec un paquet
  pour une autre cible n'est pas touché, ni ses octets ni son heure.
- **Un lockfile que cargo écrit avant d'échouer est écrit ici aussi.** Pour un projet que cargo
  refuse après avoir résolu les dépendances, comme un paquet sous deux noms, `cargo run` laisse un
  nouveau lockfile et échoue. La 0.1.19 et la 0.1.20 échouaient comme cargo et n'en écrivaient
  aucun.
- **Un lockfile qui devrait changer et ne peut pas être écrit** répond 500 avec la raison, comme
  `cargo run` y échoue, même quand il ne nomme qu'un paquet de trop.

### Des tests qui attendaient la mauvaise chose

- **Les tests ne lisent le journal du serveur que lorsqu'il contient la ligne de chaque réponse
  qu'ils ont lue.** Un fil des tests garde le journal ; un test pouvait y regarder avant que ce fil
  ait les lignes que le serveur avait écrites avant la réponse. Avec ce fil ralenti de 5 ms par
  ligne, l'ancienne forme a échoué dans trois passes de la suite sur trois, et la nouvelle en a
  réussi trois sur trois.
- **Le test du cargo qu'un état plus récent arrête attend l'appel qui reste bloqué.** Il prenait un
  appel court de cargo pour celui qui attend et comptait de nouveau entre deux appels. Sous 400
  boucles de calcul, l'ancien test a échoué dans 5 passes sur 10 à côté du nouveau, qui n'a échoué
  dans aucune ; deux serveurs construits faux exprès font passer le nouveau test au rouge.

### Pas encore pris en charge dans la 0.1.21

- Un workspace avec des membres, des dépendances avec un script de compilation ou une macro
  procédurale, `links`.
- Une bibliothèque locale nommée à la fois par un chemin absolu et par un chemin relatif, et un
  chemin absolu tant que l'interface est active.
- Un flag pour le compilateur en dehors des dix de la 0.1.20, `profile.rustflags`,
  `panic = "abort"`.
- Tant que l'interface est active, un refus pour un script de compilation ne nomme aucun paquet
  d'une bibliothèque locale, comme depuis la 0.1.18 ; sans elle la réponse nomme le paquet, y
  compris dans la feuille d'une chaîne.

### Tests

- La suite compte 315 tests là où la 0.1.20 en comptait 270 : 309 tournent dans `quick`, et six y
  sont ignorés, à savoir le benchmark, le test d'endurance et les quatre du démarrage à froid. 40
  des nouveaux sont la matrice, chacun à côté de `cargo run` d'un jumeau de son projet ; trois
  autres fixent le lockfile laissé tel quel, celui qui ne peut pas être écrit et les vérifications
  d'une bibliothèque qui n'est pas compilée. Sur la machine calme, `quick` prend environ 23 secondes
  de plus pour eux. Un autre test fixe que le script de compilation d'une bibliothèque qui n'est pas
  compilée ne tourne nulle part.
- Neuf mutations, chacune compilée et lancée contre ses tests
  (`research/2026-12-17-0.1.21/mutations.txt`) : huit ont fait passer leurs tests au rouge. La
  neuvième, interroger cargo aussi pour un crate d'un registre que le plan ne contient pas, ne
  change aucune réponse ni aucun fichier, seulement le temps d'un démarrage, et c'est la mesure qui
  la montre.

### Mesuré

Mesuré contre la 0.1.20 telle qu'installée depuis crates.io, avec les deux programmes à tour de
rôle, sur un AMD Ryzen 9 3950X pendant qu'un processus d'un autre utilisateur occupait un processeur
; les tableaux sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **Un projet de plusieurs crates démarre et répond comme avec la 0.1.20.** Une page avec cinq
  bibliothèques locales en chaîne, médianes de 20 tours : un démarrage 310.19 ms contre 310.08 ms,
  une requête inchangée 0.61 ms contre 0.61 ms. La première requête après un changement dans la
  feuille a eu, sur trois passes, une médiane de 41.88 à 45.29 ms contre 42.03 à 45.05 ms.
- **Un lockfile qui nomme un crate pour une autre cible ne coûte rien de plus :** un démarrage
  316.98 ms contre 317.98 ms. Une forme antérieure de la correction y prenait 344.11 ms contre
  317.11 ms.
- **Le projet du premier crate, trois passes chacun :** un démarrage ultérieur 117.75 à 127.34 ms
  contre 115.45 à 124.78 ms, la première requête après un changement de `Cargo.toml` 115.17 à 115.94
  ms contre 114.77 à 115.42 ms. Le premier démarrage avec un dossier de cache et un cargo home qui
  ne contiennent rien du projet : 372.03 ms contre 384.66 ms, médianes de 10 démarrages.
- **Les pages répondent comme dans la 0.1.20 :** une requête inchangée 0.172 à 0.193 ms contre 0.162
  à 0.189 ms, la première requête après un changement d'une page de 196 lignes 36.72 à 37.00 ms
  contre 36.14 à 40.52 ms. Une requête arrêtée par la limite de pas a pris environ un pour cent de
  plus, 525.09 à 529.08 ms contre 519.88 à 522.57 ms ; mesuré de nouveau avec quatre programmes à
  tour de rôle, une compilation de la 0.1.20 dans le checkout est aussi lente que la 0.1.21, et seul
  le programme que construit `cargo install` est plus rapide : le même code source, un autre
  programme. Quelle propriété de cette compilation est en cause n'a pas été déterminé.
- **Le programme est plus gros de 0.5 pour cent :** 2,407,392 octets contre 2,395,616 pour la
- **Sur un Mac il en va de même,** mesuré par l'agent « Rusterpret Debugger » sur un Apple M5 Max
  sur batterie, 20 paires à tour de rôle sur `0b3970f` : un démarrage de la page avec cinq
  bibliothèques locales jusqu'à la première réponse 1068.28 ms contre 1068.33 ms avec la 0.1.20, la
  première requête après un changement dans la feuille 20.21 ms contre 20.71 ms.
  compilation de la 0.1.20.

### Vérification de la 0.1.21

`testctl.py full` est passé sur `8f303d8`, sur une copie isolée, avec le client de référence.
Exécuté, les dix-sept domaines : format et lint du programme, du paquet de fuzzing et de l'invité,
les 309 tests dont 6 ignorés, la page du playground, la vérification avec le SDK TypeScript 1.32.2,
les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté
comme avant, la passe aléatoire profonde avec la graine 1797527510 sur 20 000 tours, 181 s de
fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget pour aucune, le démarrage à
froid avec 4 tests en 538 s et le paquet. Repris d'une passe antérieure : rien. Sauté : Miri et
Loom, qui n'ont rien à vérifier. Incomplet : rien. Aucune planification n'est en place. Le démarrage
à froid est aussi passé seul sur `a7db76f`, `7545975`, `1af4d44`, `52dc7f1`, `bbd8b4e` et `8f303d8`,
avant chaque push qui touchait le chemin vers cargo. Les commandes du README ont tourné sur la
compilation release de `8f303d8`.

Après cette passe, seuls des documents ont changé ; `quick` est passé sur l'état final avec 309
tests.

Un agent de l'équipe qui n'a pas écrit le code a vérifié le candidat `32dc70b` à côté de `cargo run`
: 20 formes d'une bibliothèque qui n'est pas compilée, dont une avec un script de compilation,
`links`, une macro procédurale, `[patch]`, `[replace]`, une table de workspace, `[lints]` et un
manifeste de 17 MiB, 24 variantes d'un lockfile, un lockfile qui est un lien, un lien physique ou un
dossier, et un manifeste qui change pendant sa lecture, avec 25 requêtes par voie. Il n'a trouvé
aucune valeur fausse sans un mot, aucun programme natif et rien d'écrit à l'extérieur. Il a trouvé
qu'une bibliothèque pour une autre cible sous un nom à point n'était pas refusée derrière
l'interface, ce qui est corrigé, et cinq mutations qu'aucun test ne faisait passer au rouge. L'une
d'elles est rouge depuis (une entrée d'un lockfile qui ne peut pas être lue). Quatre ne sont fixées
par aucun test : le plan est interrogé par nom et version, là où cargo refuse le cas de lui-même ;
les mots d'un échec après que cargo a écrit un lockfile ; la lecture du manifeste d'une bibliothèque
non compilée à travers le fichier lié, un second mur qui ne compte que dans une course ; et un échec
de cargo qui laisse le lockfile tel quel. La revue n'a pas vérifié un lockfile de version 1. Les
deux corrections faites ensuite, toutes deux pour le nom à point, n'ont pas été revérifiées par cet
agent ; le coordinateur a lu la première.

Sur un Mac à puce Apple Silicon, l'agent « Rusterpret Debugger » a lancé l'état `0b3970f` sans cible
nommée : sur ses 312 tests, 259 ont réussi, aucun n'a échoué, 3 ont été ignorés et 50 laissés de
côté par les règles de la machine de la vérification (`research/2026-12-17-0.1.21/mac-0b3970f/`). Un
projet avec une bibliothèque pour Windows et un autre avec une bibliothèque pour Linux ont répondu
comme `cargo run` dans trois états du lockfile chacun, avec le lockfile de cargo octet pour octet,
et le cas de la matrice avec une bibliothèque pour macOS a répondu avec cette bibliothèque, avec et
sans l'interface. Il manquait à cet état trois tests de la matrice, par une erreur décrite plus bas,
et le changement fait ensuite, le nom à point refusé avant la lecture de son manifeste, n'a pas
tourné sur un Mac ; le tag non plus.

Ajouté après la publication, le 2026-12-17 : la vérification d'un nom avec un point est passée avant
la lecture du manifeste après le verdict de la revue indépendante et après la passe sur le Mac, si
bien qu'au tag personne d'autre que le développeur n'avait lu ces lignes. Le relecteur a ensuite
vérifié le tag `c7f0f75` lui-même et n'a rien trouvé
(`research/2026-12-17-0.1.21-review/delta-v0.1.21.txt` sur la branche `review-0.1.21`, `80940a0`) :
15 formes d'une bibliothèque sous un nom qui commence par un point, chacune sans et avec `--api`, à
côté de `cargo run` ; la mutation qui retire la vérification de `Crates::traced` fait passer un test
au rouge ; un tube nommé à la place de `.w/Cargo.toml` reçoit 501 en 42 ms ; et un dossier `.w`
absent et un dossier présent donnent le même 501. Le code écrit après le verdict reçoit désormais un
tour delta avant le tag (`CONTRIBUTING.md`, procédure de release).

Ajouté après la publication, le 2026-12-17 : l'agent « Rusterpret Debugger » a vérifié la version
publiée sur le Mac (macOS 27.3, Apple M5 Max ; `research/2026-12-17-0.1.21/mac-v0.1.21/`). Le paquet
de crates.io, installé avec `--locked`, nomme le commit du tag, `c7f0f75`. Une page a changé sous un
même processus du serveur et a répondu 200 avant et après. La suite du tag, lancée sans cible nommée
: sur 315 tests 262 ont réussi, aucun n'a échoué, 3 ont été ignorés et 50 laissés de côté, les mêmes
50 que sur `0b3970f` ; les trois tests qui manquaient à cet état ont réussi. Une bibliothèque nommée
seulement pour Windows a répondu comme `cargo run`, avec le même lockfile octet pour octet. Une
bibliothèque sous `.w`, nommée seulement pour Windows et compilée, a répondu comme `cargo run` sans
l'interface et 501 avec la raison du nom avec un point avec `--api`. Ainsi le changement postérieur
à `0b3970f` et le tag ont tourné sur un Mac.

### Publication de la 0.1.21

Publié le 2026-12-17 : le commit `c7f0f75` avec le tag `v0.1.21` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.21 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite l'installation a été exécutée comme un utilisateur l'exécute, hors du checkout, sous Linux (`research/2026-12-17-0.1.21/publication/`) :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.21 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution entière a pris 14.9 secondes, la compilation 14.1 secondes, avec une charge de 4.2 au début. Le premier démarrage de la commande installée a pris 15.0 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le changement de `6 * 7` en `6 * 8`. La commande installée fait 2,407,208 octets, 184 de moins que la compilation dans le checkout. Cela n'a pas été examiné.
- Ce qui est nouveau dans cette version, avec la commande installée, sur des projets posés pour cela, chacun à côté de `cargo run` dans un jumeau. Un projet avec une bibliothèque nommée seulement sous `[target.'cfg(windows)'.dependencies]` et sans lockfile a répondu 200 avec `1`, comme l'a affiché `cargo run`, et son lockfile était octet pour octet celui qu'a écrit `cargo run`, avec le paquet pour Windows dedans ; un second démarrage a laissé ce fichier tel quel, le même fichier avec la même heure. Avec la bibliothèque sous `.w`, le projet a répondu 200 sans l'interface et 501 avec `--api`. Un projet dans lequel une bibliothèque en utilise une autre a répondu `11` ; quand la bibliothèque a cessé de l'utiliser, le même serveur a répondu `1`, et le lockfile ne nommait plus le paquet et était octet pour octet celui de cargo. Une bibliothèque nommée par un chemin absolu dans la page et par un chemin relatif dans une bibliothèque a répondu 501, là où `cargo run` a affiché `1`. Après la fin des serveurs, aucun processus de cargo ne restait.
- Une mise à jour : la même ligne, exécutée pour une copie d'un répertoire dans lequel `rusterpret` 0.1.20 avait été installé depuis crates.io, l'a remplacé par la 0.1.21 en 14.2 secondes, la compilation 13.6 secondes. Le premier démarrage ensuite a préparé de nouveau la bibliothèque standard et affiché son adresse après 15.2 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.20 est resté dans le dossier de cache à côté du nouveau, avec 101 Mo et 101 Mo. La commande qu'elle a installée fait 2,407,208 octets, autant que celle installée dans un répertoire vide.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 Go), que rustup a définie par défaut, puis `rusterpret` 0.1.21. 36.8 secondes au total, 14.0 secondes pour la compilation. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 18.4 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,411,528 octets, 4,320 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné non plus.
- Un clone neuf du dépôt, sur `c7f0f75` avec le tag `v0.1.21` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` est passé à sa première exécution, avec 309 réussis et 6 ignorés, en 131.1 secondes. Il a tourné une fois.
- Le README que crates.io affiche pour la 0.1.21 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois. Le MCP Registry liste la 0.1.16 : les versions 0.1.17 à 0.1.21 n'y sont pas inscrites.
- Ajouté le 2026-12-19 : depuis le 2026-12-19, 05:04 UTC, le MCP Registry liste `io.github.LEVOGNE/rusterpret` 0.1.21 comme version la plus récente, active, avec les trois arguments `mcp`, le dossier et `--port`. Le coordinateur l'a inscrite avec `mcp-publisher` 1.8.33 à partir du `server.json` de l'étiquette `v0.1.21`, connecté avec un code d'appareil que le propriétaire a confirmé. La 0.1.16 y reste comme version plus ancienne ; les versions 0.1.17 à 0.1.20 n'ont jamais été inscrites.

Hormis le stock propre à cargo des crates téléchargés, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Erreurs de la 0.1.21 et leurs enseignements

- **Le prix d'une correction a failli être noté comme son prix.** La première forme de la correction
  du lockfile interrogeait cargo une fois de plus pour chaque lockfile qui nomme un paquet que le
  plan ne contient pas, y compris un crate pour une autre cible, comme en ont beaucoup de projets.
  Un démarrage sur un tel projet prenait 344.11 ms contre 317.11 ms avec la 0.1.20. Cela ne s'est vu
  que parce que la mesure avait un second projet à côté de l'habituel. Depuis, cargo n'est interrogé
  que pour un paquet local.
- **Une vérification a été écrite qu'aucun test ne pouvait montrer.** La deuxième forme regardait
  chaque arête du lockfile. Deux mutations de celle-ci sont restées vertes, même contre deux tests
  écrits pour elles : cargo refuse de lui-même un tel lockfile avec `--locked`, et le chemin d'un
  lockfile qui ne convient pas prend le relais. La vérification est ressortie. Une nouvelle branche
  est mutée avant d'être gardée.
- **Une mesure a commencé sur un programme qui se nommait par l'ancien numéro.** Les fichiers de
  version devaient changer avec les documents, après la mesure. Une passe a été jetée et une autre
  arrêtée après quelques minutes. Les fichiers de version changent avant toute mesure.
- **Un test a été ajouté dans un arbre de travail pendant qu'une passe du démarrage à froid y
  travaillait.** La passe utilisait le programme qu'elle avait chargé, et `src/` n'a pas changé, si
  bien qu'elle compte pour le push devant lequel elle se trouvait et pour rien de plus ; le
  démarrage à froid a tourné de nouveau dans `full`. Une comparaison d'un ancien et d'un nouveau
  test sous charge a aussi été jetée une fois : l'arbre de travail de l'ancien test préparait sa
  bibliothèque standard pendant les tours et a tourné quand la charge était déjà terminée.
- **Depuis la 0.1.19, trois tests auraient réussi sur un Mac sans vérifier leur partie sur les
  processus.** Ils cherchent les processus que laisse un serveur à travers `/proc`, n'en ont trouvé
  aucun là où il n'y a pas de `/proc`, et ont pris cela pour « aucun ne reste ». Aucune passe
  publiée sur un Mac ne les a comptés comme réussis, parce que l'agent qui vérifie les avait laissés
  de côté pour une autre raison ; un développeur qui les aurait lancés sur un Mac aurait vu du vert
  sans preuve. Trouvé par cet agent en lisant ses exclusions contre les tests. Désormais une telle
  vérification échoue à voix haute là où elle ne peut pas regarder, et une partie d'un test qui ne
  tourne pas sur une plateforme le dit.
- **Une modification des tests a coupé trois tests, et une passe complète est passée sans eux.** Le
  test des vérifications a été remplacé entre deux noms du fichier, et trois tests de la matrice se
  trouvaient entre eux. `full` est passé avec 306 tests là où 309 étaient attendus, et la passe sur
  un Mac a tourné sur cet état. Cela s'est vu quand le nombre du rapport a été lu contre le nombre
  attendu. Les trois sont revenus, et les noms des tests de chaque état antérieur ont été posés à
  côté de ceux de l'état final : aucun ne manque. Un nombre attendu s'écrit avant la passe, il ne se
  lit pas sur elle.

## 0.1.20 (2026-12-17)

La 0.1.20 prend les réglages d'une page et de chaque bibliothèque locale dans les appels du
compilateur que cargo fait lui-même. Rusterpret se tient dans chacun de ces appels comme
`RUSTC_WRAPPER`, enregistre ce que cargo donne aux unités du projet, et l'analyse compile la page et
les bibliothèques avec exactement cela. Trois refus de la 0.1.18 prennent ainsi fin là où un test
montre le résultat de `cargo run` : les flags pour le compilateur, `[lints]` et l'environnement que
cargo donne à un paquet. Ce qui n'est pas montré reste refusé avec son nom. Le brouillon a été écrit
pour la 0.1.18 et déplacé ici par le plan du propriétaire du 2026-12-15. La 0.1.20 est développée et
testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), au-dessus de la 0.1.19.

### Les appels du compilateur par cargo passent par Rusterpret

- **Ce que fait le wrapper.** Pour chaque appel du compilateur, cargo lance Rusterpret, qui lit les
  arguments avant que le compilateur ne tourne. Un appel pour une unité du projet, le paquet de la
  page ou une bibliothèque locale, est enregistré avec ses arguments et son environnement puis
  reçoit une source vide, si bien que cargo obtient les métadonnées qu'il attend et ne compile aucun
  code du projet ; le processus d'analyse compile la page et les bibliothèques à partir de
  l'enregistrement. Un appel pour une crate de crates.io fait tourner le compilateur comme avant,
  pour les métadonnées seulement.
- **Ce que le wrapper refuse, avant que le compilateur ne démarre :** tout réglage hors de deux
  listes, une macro procédurale, un appel qui produit plus que des métadonnées (un programme, un
  script de build, tout ce qui est lié) et un appel avec autre chose qu'un seul fichier source. La
  première liste contient ce que l'analyse reprend : l'édition, le nom et le type de la crate,
  `--cfg`, `--check-cfg`, les niveaux de lint, `--cap-lints`, `--extern`, `-L`, `-O` et `-C` avec
  `overflow-checks`, `debug-assertions`, `panic` et `opt-level`. La seconde contient ce qui n'a pas
  d'effet sur l'analyse, dont les réglages que cargo passe de lui-même, comme `-C debuginfo`, `-C
  metadata`, `-C incremental` et `-C codegen-units`. Les deux listes figurent dans
  `CONTRIBUTING.md`.
- **Les deux réglages propres à Rusterpret** pour le compilateur, `-Zalways-encode-mir` et sa
  bibliothèque standard préparée, sont ajoutés dans le wrapper aux appels pour la cible. Jusqu'à la
  0.1.19 ils passaient par `CARGO_ENCODED_RUSTFLAGS`, qui prenait la place de tout flag du projet.
- **Une bibliothèque nommée par un chemin absolu,** qui tourne depuis la 0.1.18 tant que l'interface
  est éteinte, est connue du wrapper par son dossier réel.

### Flags pour le compilateur

- **Dix flags sont repris comme `cargo run` les reprend :** `--cfg`, `--check-cfg`, `-A`, `-W`,
  `-D`, `-F`, `--force-warn`, `--cap-lints`, `-C overflow-checks` et `-C debug-assertions`. Ils sont
  pris dans `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` et
  `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` de l'environnement du serveur, et dans `build.rustflags`,
  `target.<triple>.rustflags` et `target.<cfg>.rustflags` d'une configuration de cargo. Les tests
  comparent la page et une bibliothèque locale à `cargo run` pour chaque source, et chaque flag avec
  et sans lui. Une modification des flags dans une configuration se voit à la requête suivante, sans
  redémarrage.
- **Tout autre flag reste refusé avec 501,** avec sa source et son nom, avant que cargo ne lance un
  compilateur avec lui : parmi eux `-C target-cpu`, `-C link-arg`, `-C linker`, `-C panic`, `-C
  opt-level`, `-C codegen-units`, tout `-Z`, `--emit` et `-g`. Ils concernent le code natif ou des
  programmes, et aucun test ne montre leur effet dans l'interpréteur. `build.target` pour une autre
  machine et `profile.rustflags` restent refusés comme avant. Quand Rusterpret prépare pour une
  autre cible que cette machine, tout flag d'une cible est refusé lui aussi, parce que `cargo run`
  choisit ces flags d'après cette machine ; `testctl.py full` a trouvé une page qui répondait 200
  avec `1` là où `cargo run` affiche `110`.
- **Tant que l'interface pour les programmes est allumée, les flags de l'environnement du serveur
  restent refusés.** cargo y tourne sans l'environnement du serveur, un tel flag ne serait donc pas
  appliqué. Un test l'a trouvé pendant le développement : la page répondait 200 avec `1` là où
  `cargo run` affiche `110`. Les flags d'une configuration de cargo y sont repris aussi.

### `[lints]`

Les niveaux de `[lints]` dans le `Cargo.toml` du projet et d'une bibliothèque locale s'appliquent
comme `cargo run` les applique : cargo les donne à l'unité du paquet, et l'analyse les prend dans
l'appel enregistré. Les tests comparent cinq formes de la table, dont un niveau avec priorité et une
table pour clippy, dans les deux manifestes, avec et sans l'interface. `[lints]` d'un workspace
reste refusé avec le workspace lui-même.

### L'environnement que cargo donne à un paquet

- **`env!` et `option_env!` répondent comme nativement** pour les variables que cargo fixe pour un
  paquet, comme `CARGO_PKG_NAME`, `CARGO_PKG_VERSION` et `CARGO_PRIMARY_PACKAGE`, dans une page et
  dans une bibliothèque locale, avec et sans l'interface. Jusqu'à la 0.1.19 une telle question
  recevait 501.
- **`CARGO_MANIFEST_DIR` est le dossier servi,** non la copie sur laquelle cargo travaille.
- **Un nom de `[env]` d'une configuration de cargo** atteint le code sans l'interface, comme
  nativement. Tant que l'interface est allumée, une configuration de cargo qui fixe `[env]` fait
  refuser le projet avec 501, quoi que demande la page, et la réponse ne nomme aucun nom, aucune
  valeur ni aucun fichier. De la 0.1.17 à la 0.1.19 le nom y était absent et la page répondait 200
  avec `None` là où `cargo run` donne la valeur : une valeur fausse sans un mot, que le test de la
  0.1.19 tenait pour voulue.
- **Derrière l'interface, un projet est compilé et exécuté dans un environnement vide,** et la
  mesure y est `cargo run` dans un environnement vide, non dans celui du serveur. Une page ou une
  bibliothèque qui demande avec `env!` ou `option_env!` une autre variable de l'environnement du
  serveur, comme `HOME`, ou un nom comme `CARGO_FEATURE_<NAME>`, `CARGO_CFG_<NAME>` ou
  `CARGO_BIN_NAME` que cargo ne fixe pas pour cette unité, ne trouve rien, que le serveur ait la
  variable ou non. Un 501 à une telle question dirait à un programme qui écrit des pages quels noms
  l'opérateur a fixés, y compris des noms d'identifiants. Un test interroge deux serveurs, l'un avec
  les noms et l'autre sans eux, et reçoit les mêmes octets.
- **Une bibliothèque qui demande une variable que son paquet fixe autrement que celui de la page**
  reçoit la valeur que cargo lui donne ; elle est compilée dans un processus à elle.
- **Refusée avec 501 et le nom :** une question pour une variable que cargo et la toolchain fixent
  pour le build lui-même, à savoir `PATH`, `LD_LIBRARY_PATH`, les deux de `DYLD`, `CARGO_MAKEFLAGS`,
  `MAKEFLAGS`, `MFLAGS` et `CARGO_TARGET_DIR`.

### Sécurité

- **Un flag de l'environnement n'atteint aucun compilateur avant d'être refusé.** Depuis le wrapper,
  `RUSTFLAGS` reste dans l'environnement de cargo, d'où la 0.1.19 le retirait. Un test place dans
  chacune des quatre variables un flag que le compilateur ne connaît pas et obtient le refus avec le
  nom de la variable ; sans le refus, `cargo metadata` lance le compilateur avec le flag et le test
  échoue. Un flag que la première vérification laisserait passer rencontrerait encore le wrapper,
  qui le refuse avant que le compilateur ne démarre.
- **La bibliothèque standard est préparée comme dans la 0.1.19 :** son cargo tourne avec un
  environnement vidé et des wrappers vidés, et le cas `environment` de la zone `cold-start` fixe
  maintenant aussi `RUSTFLAGS`.
- **Chaque vérification avant cargo se tient où elle se tenait :** ce qui se trouve à la place d'un
  fichier de cargo, `include`, `paths`, `[patch]`, `[replace]`, la taille, le gardien et la limite.

### Corrections

- **Un workspace au-dessus du cache dont cargo ne peut pas charger les membres** est refusé avec le
  message du cas du cache et le conseil de fixer `RUSTERPRET_CACHE`. La 0.1.19 nommait un membre
  hors du dossier servi, que le projet n'a pas. Trouvé par la revue indépendante de la 0.1.19.
- **`cargo test` n'a pas besoin de `RUSTERPRET_TARGET` sur un Mac.** Trois tests prenaient le côté
  natif de Linux quand aucune cible n'était nommée ; ils prennent maintenant la cible de l'hôte,
  comme le serveur, et le test de la limite de taille ne lit la mémoire dans `/proc` que sous Linux.

- **Derrière l'interface, une variable que cargo fixe pour le compilateur est refusée quand une page
  la demande.** Dans le premier candidat, `option_env!("CARGO")` y répondait 200 avec `None`, là où
  `cargo run` donne le chemin de cargo. La réponse est maintenant 501 avec le nom. Trouvé par la
  revue indépendante.
- **Derrière l'interface, un réglage de cargo dans l'environnement du serveur fait refuser le
  projet. Les versions 0.1.15 à 0.1.19 sont concernées.** cargo y tourne sans l'environnement du
  serveur, si bien que `CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false` disparaissait sans un mot : la
  0.1.19 publiée répond 200 avec `true` là où `cargo run` affiche `false`. Toute variable fixée,
  même vide, dont le nom commence par `CARGO_` reçoit maintenant 501, sauf les noms que cargo fixe
  lui-même et `CARGO_HOME` ; et à côté d'elles `RUSTFLAGS` et `RUSTC_BOOTSTRAP`. La réponse donne la
  nature et non le nom, que le serveur écrit dans sa propre sortie. Sans l'interface, ces variables
  atteignent cargo comme avant. Trouvé par la revue indépendante.
- **D'un réglage du compilateur donné deux fois, le dernier vaut,** comme pour `cargo run`, avec un
  test depuis la revue ; et `-C overflow_checks` avec un tiret bas est pris comme le compilateur le
  prend.

### Pas encore pris en charge dans la 0.1.20

- Un flag pour le compilateur hors des dix, de quelque source que ce soit, et tout flag dans
  l'environnement du serveur tant que l'interface est allumée.
- `profile.rustflags`, `[lints]` d'un workspace, `panic = "abort"` et un `build.target` pour une
  autre machine.
- Les dépendances avec un script de build ou une macro procédurale, et un workspace avec des
  membres.
- `--cfg` est donné à la page, aux bibliothèques et aux crates de crates.io, comme nativement ; un
  nom que lit la bibliothèque standard n'agirait nativement qu'avec une bibliothèque standard
  construite pour lui, et cela n'a pas été examiné.
- Une question avec `env!` ou `option_env!` pour le chemin des bibliothèques (`LD_LIBRARY_PATH`,
  sous macOS `DYLD_FALLBACK_LIBRARY_PATH`) ou pour `CARGO_MAKEFLAGS` répond 501 aussi sans
  l'interface, là où `cargo run` donne une valeur : cette valeur nomme le dossier de cargo du projet
  réel, et Rusterpret prépare dans une copie, si bien qu'un 200 porterait un autre chemin sans un
  mot.
- Tant que l'interface est active, une variable de l'environnement du serveur n'atteint ni page ni
  bibliothèque : `option_env!` donne `None` là où `cargo run` dans cet environnement donne la
  valeur. La différence est voulue : la réponse ne doit pas dépendre de ce que l'opérateur a fixé.

### Tests

- La suite compte 270 tests là où la 0.1.19 en comptait 259 : 264 tournent dans `quick`, et six y
  sont ignorés, à savoir le benchmark, le test d'endurance et les quatre du démarrage à froid. Les
  refus des flags et de `[lints]` sont devenus des comparaisons avec `cargo run`, les questions sur
  l'environnement répondent comme nativement, et de nouveaux tests fixent les refus derrière
  l'interface, les wrappers de rustc, le cache de cargo et l'environnement vide.
- Dix-sept mutations, chacune compilée et lancée contre son test
  (`research/2026-12-17-0.1.20/mutations.txt`) : quatorze sur le code terminé ont fait passer leurs
  tests au rouge, et trois autres ont été vues rouges avant la correction que porte leur commit.

### Mesuré

La 0.1.20 contre la 0.1.19 telle qu'installée depuis crates.io, à tour de rôle ; les tableaux sont
dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **Un projet avec un `Cargo.toml` prépare ses dépendances en environ un tiers du temps.** Un
  démarrage ultérieur prend 115 à 118 ms à côté de 310 à 315 ms avec la 0.1.19, le premier démarrage
  358 à 375 ms à côté de 473 à 513 ms, et la première requête après une modification de `Cargo.toml`
  113 à 114 ms à côté de 298 à 299 ms, les deux programmes à tour de rôle. Le chemin pour y arriver
  : le premier candidat de la 0.1.20 était plus lent d'environ 190 ms que la 0.1.19, parce que
  chaque appel du compilateur que fait cargo lance d'abord Rusterpret, 16,3 ms au lieu de 9,3 ms
  pour `rustc -vV`, et que cargo faisait environ 27 de ces appels pour une préparation. Il les
  faisait parce que Rusterpret mettait `RUSTC_WORKSPACE_WRAPPER` à une valeur vide depuis la 0.1.15,
  ce qui éteint le cache de cargo pour ce que le compilateur lui dit, sans intention. La 0.1.20 ne
  vide la variable que là où une configuration ou l'environnement nomme un tel wrapper, et dans
  aucun cas un wrapper ne tourne.
- **Les pages n'ont pas changé** au-delà de ce dont diffèrent les passes d'un même programme : une
  requête inchangée 0,155 à 0,207 ms à côté de 0,168 à 0,204 ms avec la 0.1.19, la première requête
  après la modification d'une page de 196 lignes 36,6 à 40,0 ms à côté de 36,4 à 37,5 ms. Dans un
  projet, une requête inchangée prend 0,41 à 0,50 ms à côté de 0,42 à 0,44 ms, et la première
  requête après une modification de la page 6,8 à 7,2 ms à côté de 7,3 à 7,3 ms.
- **Le premier démarrage après la mise à jour prépare de nouveau la bibliothèque standard,** comme
  après chaque mise à jour : 15,11 s à côté de 14,83 s pour la 0.1.19, un démarrage chacune.
- **Le programme est plus grand de 4,5 pour cent :** 2 395 616 octets à côté de 2 291 880.
- **Sur un Mac, il en va de même,** mesuré par l'agent « Rusterpret Debugger » sur un Apple M5 Max
  sur batterie, médianes de 20 passes à tour de rôle : un démarrage ultérieur 153 ms à côté de 453
  ms avec la 0.1.19, la première requête après une modification de `Cargo.toml` 114 ms à côté de 295
  ms. Le premier candidat y était plus lent de 360 à 370 ms que la 0.1.19.

### Vérification de la 0.1.20

`testctl.py full` est passé sur `d66810a`, sur une copie isolée, avec le client de référence.
Exécuté, les dix-sept domaines : format et lint du programme, du paquet de fuzzing et de l'invité,
les 264 tests dont 6 ignorés, la page du playground, la vérification avec le SDK TypeScript 1.32.2,
les tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté
comme avant, la passe aléatoire profonde avec la graine 1797499484 sur 20 000 tours, 181 s de
fuzzing pour chacune des quatre cibles, sans rien trouver dans le budget pour aucune, le démarrage à
froid avec 4 tests en 552 s et le paquet. Repris d'une passe antérieure : rien. Sauté : Miri et
Loom, qui n'ont rien à vérifier. Incomplet : rien. Aucune planification n'est en place. Trois passes
antérieures sont gardées à côté dans `research/2026-12-17-0.1.20/full/` : celle sur `41f3794` a
échoué dans les tests avec la bibliothèque standard de macOS, avec l'erreur des flags d'une cible
décrite plus haut, celle sur `4ba1b91` est passée, et celle sur `cf2e7b1` a réussi seize domaines et
échoué au démarrage à froid, dans le test de la limite que décrivent les erreurs ci-dessous ; le
programme est le même dans `cf2e7b1` et dans `d66810a`, seuls les tests et les documents diffèrent.
En chemin, `quick` a échoué deux fois avec un test chaque fois, une fois par la lecture du journal
décrite ci-dessous et une fois sous la compilation d'un autre agent, et il est passé sur la machine
calme. Les commandes du README ont tourné sur la compilation release de `d66810a`.

Un agent de l'équipe qui n'a pas écrit le code a vérifié le candidat `ac2c7d2` contre `cargo run`
des mêmes projets, avec 114 comparaisons, dix appels du wrapper à la main et trois mutations. Il a
trouvé les deux valeurs fausses sans un mot derrière l'interface que décrit « Corrections », et une
mutation qu'aucun test ne faisait passer au rouge. Après les corrections il a vérifié `a379021`,
dont le code est celui qui est publié : 171 comparaisons en 11 sondes, chacune avec un premier et un
second démarrage du serveur, le second avec le cache de cargo rempli. Les deux constats sont clos,
le nom d'une variable refusée ne figure dans aucune réponse, aucun en-tête, aucune opération de
l'interface ni aucune description pour MCP, aucun wrapper de rustc n'a tourné dans huit cas, et
quatre mutations sont passées au rouge. Son point sur les variables de l'environnement du serveur a
mené à la règle de l'environnement vide et à son test. La revue n'a pas vérifié : un wrapper de
workspace venant d'une configuration dans `CARGO_HOME` et le démarrage à froid et à chaud
séparément, que fixent les tests de cette version, une cible étrangère, macOS et la mesure. Les
courses, un enregistrement manquant du wrapper et `--cfg` sur la bibliothèque standard, elle les a
lus sans les exécuter. Un `.rustc_info.json` falsifié n'a changé aucune réponse dans ses quatre cas
; l'effet n'est montré que par l'unique passe du développement, de 0 à 100.

Sur un Mac à puce Apple Silicon, l'agent « Rusterpret Debugger » a lancé les tests sur `a379021`
sans cible nommée : 231 réussis, aucun échec, 4 ignorés et 34 laissés de côté par les règles de la
machine de la vérification, aucun pour une propriété de macOS
(`research/2026-12-17-0.1.20/mac-a379021/`). Le test ajouté et les deux tests modifiés après cet
état n'ont pas tourné sur un Mac.

### Publication de la 0.1.20

Publié le 2026-12-17 : le commit `b128700` avec le tag `v0.1.20` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et le crate `rusterpret` 0.1.20 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite l'installation a été exécutée comme un utilisateur l'exécute, hors du checkout, sous Linux (`research/2026-12-17-0.1.20/publication/`) :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.20 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution entière a pris 15.9 secondes, la compilation 13.9 secondes, avec une charge de 2.8 au début. Le premier démarrage de la commande installée a pris 15.4 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le changement de `6 * 7` en `6 * 8`. La commande installée fait 2,395,712 octets, 96 de plus que la compilation dans le checkout. Cela n'a pas été examiné.
- Ce qui est nouveau dans cette version, avec la commande installée, sur des copies du projet avec une bibliothèque locale issues du clone neuf ci-dessous, chacune à côté de `cargo run` du même projet. Une page qui interroge `cfg!(fast)` a répondu 200 avec `1` sans flag, et avec `101` avec `RUSTFLAGS=--cfg fast` dans l'environnement du serveur et avec `build.rustflags` dans `.cargo/config.toml` ; `cargo run` a affiché `1` et `101`. Avec `-C target-cpu=native` dans ce fichier, le même serveur a répondu 501 avec la source et le flag, et de nouveau `1` après le retrait du fichier. Avec `[lints.rust] unused_variables = "deny"` ajouté à `Cargo.toml`, une page avec une variable inutilisée est passée de 200 à 500 avec le diagnostic sur le même serveur, et `cargo run` ne l'a pas compilée. Une page avec `env!("CARGO_PKG_NAME")`, `env!("CARGO_PKG_VERSION")` et `option_env!("HOME")` a répondu `local-page 0.1.0 true 1`, comme l'a affiché `cargo run`, et avec `--api` `local-page 0.1.0 false 1`, ce qui est l'environnement vide. Avec `--api`, `RUSTFLAGS` et `CARGO_BUILD_JOBS=2` dans l'environnement du serveur ont chacun répondu 501, et la réponse n'a pas nommé la variable. Trois démarrages sur le projet ont pris 0.25, 0.18 et 0.16 seconde jusqu'à l'affichage de l'adresse. Après la fin des serveurs, aucun processus de cargo ne restait.
- Une mise à jour : la même ligne, exécutée pour une copie d'un répertoire dans lequel `rusterpret` 0.1.19 avait été installé depuis crates.io, l'a remplacé par la 0.1.20 en 14.5 secondes, la compilation 13.4 secondes. Le premier démarrage ensuite a préparé de nouveau la bibliothèque standard et affiché son adresse après 15.0 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.19 est resté dans le dossier de cache à côté du nouveau, avec 101 Mo et 101 Mo. La commande qu'elle a installée fait 2,395,712 octets, autant que celle installée dans un répertoire vide.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 Go), que rustup a définie par défaut, puis `rusterpret` 0.1.20. 34.9 secondes au total, 13.8 secondes pour la compilation. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 16.3 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,399,912 octets, 4,200 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné non plus.
- Un clone neuf du dépôt, sur `b128700` avec le tag `v0.1.20` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` est passé à sa première exécution, avec 264 réussis et 6 ignorés, en 115.8 secondes. Il a tourné une fois.
- Le README que crates.io affiche pour la 0.1.20 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois. Le MCP Registry liste la 0.1.16 : les versions 0.1.17 à 0.1.20 n'y sont pas inscrites.

Hormis le stock propre à cargo des crates téléchargés, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Erreurs de la 0.1.20 et leurs enseignements

- **Trois phases de la mesure ont tourné sous la charge d'autres.** Le passage n'a pas atteint son
  seuil dans les phases `playground`, `crates` et `install` et a mesuré quand même. Rien n'en est
  utilisé ; elles ont été répétées trois heures plus tard sur une machine calme, et la comparaison
  du projet a tourné avec les deux programmes à tour de rôle.
- **Une phrase du changelog de la 0.1.19 nomme les deux programmes dans le mauvais ordre.** Sous «
  Mesuré », elle donne une requête inchangée à 0,162 à 0,174 ms contre 0,145 à 0,172 ms et la
  modification d'une page de 196 lignes à 36,7 à 39,3 ms contre 36,4 à 39,0 ms, dans une phrase qui
  se lit comme la 0.1.19 contre la 0.1.18 ; les premières valeurs sont celles de la 0.1.18. Les
  tableaux des benchmarks sont justes, et l'affirmation que les pages n'ont pas changé tient. Trouvé
  en lisant le même rapport pour la 0.1.20. La phrase est corrigée sur place, dans les six langues ;
  rien d'autre n'a changé dans cette section.
- **Pendant cinq versions, cargo a tourné sans son cache.** Depuis la 0.1.15,
  `RUSTC_WORKSPACE_WRAPPER` était mis à une valeur vide, pour l'emporter sur un wrapper d'une
  configuration, et personne n'a mesuré ce que cela coûtait. Cela s'est vu quand le wrapper de la
  0.1.20 a rendu chaque démarrage du compilateur plus cher et qu'une vérification sur un Mac a
  trouvé le démarrage presque deux fois plus lent. Depuis, un réglage qui l'emporte sur quelque
  chose n'est posé que là où il y a quelque chose sur quoi l'emporter, et un nombre plus lent est
  ramené à sa cause avant d'être noté comme le prix.
- **Un test de la limite a pris une machine lente pour une erreur.**
  `cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again` donne 40 s à
  cargo et voulait 200 dès la première requête après le retrait du tube. Dans la passe de `full` sur
  `cf2e7b1`, cette préparation, 16 s sur une machine calme, a duré plus de 40 s sous la charge des
  autres et a été arrêtée, comme le dit la limite, et le domaine `cold-start` a échoué. Sous 64
  boucles de calcul, l'ancien test a échoué trois fois sur trois avec le même message, et le nouveau
  est passé trois fois sur trois : il demande jusqu'à quatre fois, et chaque requête doit
  recommencer la préparation. Un serveur qui garde le premier échec le fait passer au rouge
  (`research/2026-12-17-0.1.20/cold-start-limit-under-load.txt`). Une fenêtre de temps dans un test
  se mesure à ce que le serveur peut répondre, non à une passe calme.
- **Un test a compté des lignes du journal du serveur avant leur arrivée.**
  `every_change_of_what_stands_in_the_place_of_a_configuration_of_cargo_is_a_new_state` a échoué une
  fois dans `quick` : la réponse était là, et le fil du test qui lit le journal n'avait pas encore
  gardé les lignes que le serveur avait écrites avant la réponse
  (`research/2026-12-17-0.1.20/log-read-before-it-arrived.txt`). Sous charge, l'échec n'est pas
  revenu en 17 passes ; la cause est donc lue dans le code et dans cette seule sortie. Ce test et le
  test de la limite attendent maintenant la ligne de leur propre requête avant de compter. Les
  autres tests qui lisent le journal juste après une réponse n'ont pas été passés en revue.
- **Une ligne du README a gardé les chiffres d'une version antérieure.** Le tableau de ce qui a
  réellement été exécuté donnait le premier démarrage avec un cache vide à 14.4 à 14.6 s dans la
  mesure et à 14.1 s lors de l'exécution du tableau, y compris dans le README de la 0.1.19, dont
  l'exécution a pris 17.2 s. Pour la 0.1.20, la mesure a donné 14.6 à 15.0 s et l'exécution du
  tableau 15.1 s, pendant qu'une passe de `full` travaillait à côté. Trouvé en lisant les chiffres
  du tableau contre la sortie de son exécution, ligne par ligne.

## 0.1.19 (2026-12-17)

La 0.1.19 porte sur les fichiers que cargo lit pour un projet : le lockfile, les configurations de
cargo et les sources qu'une configuration nomme. Sa règle est celle de la 0.1.18 : un cas pris en
charge donne le résultat de `cargo run`, et un cas qui ne l'est pas donne 501 avec sa raison. Les
constats viennent de la revue indépendante de la 0.1.18 et des vérifications de l'agent
« Rusterpret Debugger » sur un Mac le 2026-12-16. La 0.1.19 est développée et testée sous Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sur la base de la 0.1.18.

### `Cargo.lock` est écrit comme `cargo run` l'écrit

Jusqu'à la 0.1.18, un projet dont le `Cargo.lock` ne correspondait pas à `Cargo.toml` répondait 500
jusqu'à ce que quelqu'un lance cargo à la main, par exemple après le changement de version d'une
bibliothèque locale, et un projet sans lockfile répondait 500 lui aussi. `cargo run` écrit le
fichier dans les deux cas. La 0.1.19 fait de même.

- **Comment :** cargo résout hors ligne dans la copie privée des manifestes que tient Rusterpret,
  après chaque refus qui vient avant cargo. Seul un résultat qui diffère est écrit, par un fichier
  temporaire dans le dossier servi et un renommage.
- **Le même fichier :** dans un jumeau du projet, `cargo run --offline` écrit le lockfile que le
  test compare octet par octet, pour un projet sans dépendances, avec une bibliothèque locale, avec
  une bibliothèque dont la source a un emplacement à elle, et avec un crate d'une source de
  répertoire.
- **Le même serveur répond,** sans redémarrage. Un lockfile qui correspond n'est pas touché.
- **C'est dit :** le journal indique que Rusterpret a écrit le fichier, et `describe` le nomme sous
  `dependencies.written`.
- **Sans le réseau.** Quand le lockfile demande un paquet absent du cargo home, la réponse reste
  celle qui avertit, avec `cargo generate-lockfile` comme issue, et aucun fichier n'apparaît.
- **Jamais dans le playground,** où aucun cargo ne tourne pour une session.
- **Pas avant un refus qui garde cargo à l'intérieur.** Tout ce qui empêche cargo de lire ou
  d'écrire hors du dossier servi ou de lancer un programme est vérifié d'abord : la sorte et la
  taille des fichiers, les flags, `paths`, `include`, un chemin hors du dossier et un workspace
  dans un dossier au-dessus, pour lequel cargo écrirait le lockfile là-bas et Rusterpret n'en écrit
  aucun.
- **Il reste quand le projet est refusé ensuite.** Un projet que Rusterpret ne sait pas encore
  exécuter, avec un script de build ou `[lints]`, répond 501, et le lockfile est écrit quand même :
  `cargo run` l'écrit dans ce même projet avant de construire. `describe` le nomme avec le refus.
- **Ni à travers un lien ni contre les droits du fichier.** Un `Cargo.lock` qui est un lien répond
  501 quand il faudrait l'écrire, là où cargo écrit à travers le lien. Un fichier sans droit
  d'écriture, ou qu'on ne peut pas lire, répond 500, comme `cargo run` échoue à cet endroit, et
  n'est pas remplacé. On essaie s'il peut être écrit comme cargo l'essaie, en l'ouvrant en
  écriture, et on ne le lit pas dans son mode ; un lockfile d'un autre propriétaire n'a pas tourné.
- **Pas de verrou du paquet.** cargo tient un verrou pendant qu'il écrit. Rusterpret compare le
  fichier une fois de plus avant le renommage et n'écrit rien s'il a changé ; un éditeur qui
  enregistre entre la comparaison et le renommage perd sa modification.
- **Une protection n'a pas de test :** quand cargo laisse le lockfile tel quel après l'avoir dit
  périmé, rien n'est écrit. Cet état n'a pas pu être produit.

### Une limite propre à cargo

`--analysis-limit` met fin à l'attente d'une requête et non à cargo, si bien qu'un cargo bloqué
restait jusqu'à la fin du serveur. `--cargo-limit <seconds>` met fin à un appel de cargo, après
600 s sauf réglage contraire. Les requêtes qui attendaient reçoivent 503 avec la raison, le
résultat n'est pas gardé, et la requête suivante prépare de nouveau les dépendances. Les appels de
cargo qui préparent la bibliothèque standard sont soumis à la même limite.

### Ce qui se trouve à la place d'un fichier de cargo

- **Chaque sorte est un état à part.** Absent, un fichier, un dossier, un fichier spécial, plus
  grand que 16 MiB, illisible, un lien qui ne mène nulle part : le même serveur suit un changement
  de l'une à l'autre. La 0.1.18 prenait un dossier pour un fichier absent, si bien qu'un dossier à
  la place de `.cargo/config.toml` répondait 500 et continuait de répondre 500 après son retrait
  (trouvé par le débogueur sur un Mac).
- **Ce sur quoi cargo échoue nativement donne 500 avec la raison de cargo,** comme échoue
  `cargo run` de la page : un dossier à la place d'une configuration ou de `Cargo.lock`, une erreur
  de syntaxe, un fichier qu'on ne peut pas lire.
- **Un fichier de plus de 16 MiB est refusé avec 501** et n'est pas lu. Avec une configuration de
  400 MiB, le serveur de la 0.1.18 prenait environ 1 258 Mo et 1,2 à 1,4 s pour chaque requête ; la
  0.1.19 prend environ 31 Mo et moins de 1 ms (builds de release, trois exécutions chacun,
  `research/2026-12-16-0.1.19/large.txt` ; la charge de la machine due à d'autres a monté pendant
  les exécutions, ce dont la mémoire ne dépend pas).

### Nouveaux refus

- **`include` dans une configuration de cargo répond 501.** Nativement, cargo prend les fichiers
  qu'il nomme. Rusterpret le refuse pour l'instant, parce que cargo lirait ces fichiers avant que
  Rusterpret les ait regardés : un tube nommé à cet endroit retenait cargo. Prendre `include` reste
  à faire.
- **Une source de répertoire contenant ce qui n'est pas un fichier répond 501 :** le manifeste et
  la liste des sommes de contrôle de chaque paquet d'une source de répertoire que la configuration
  nomme sont regardés avant que cargo les lise.

### Sécurité et exactitude : la bibliothèque standard et votre propre configuration de cargo

Rusterpret prépare la bibliothèque standard une fois par version, avec cargo, dans le dossier de
son cache. cargo lit chaque `.cargo/config.toml` d'un dossier situé au-dessus de celui où il
tourne, et avec le cache à son emplacement habituel c'est aussi `~/.cargo/config.toml`. Jusqu'à la
0.1.18 cela avait quatre effets, montrés avec la 0.1.18 publiée
(`research/2026-12-16-0.1.19/cold-0.1.18-*.txt`) :

- Un `rustc-wrapper` nommé là tournait, 40 fois dans l'exécution, et un éditeur de liens de l'hôte
  5 fois.
- Un `[profile.release]` à cet endroit construisait une autre bibliothèque standard, qui restait
  dans le cache. Une page qui répond autrement avec une telle bibliothèque a été cherchée dans
  19 cas et n'a pas été trouvée.
- `paths` vers un dossier absent, un `include` d'un fichier absent ou un dossier à la place du
  fichier arrêtaient le serveur avant qu'il écoute.
- Un `Cargo.toml` dans un dossier au-dessus du cache qui nomme le projet auxiliaire de la
  préparation comme membre de son workspace décidait de la façon dont la bibliothèque était
  construite : avec une surcharge d'un paquet dans son profil de release, la page répondait 200
  avec une autre bibliothèque, et cargo écrivait un `Cargo.lock` dans ce dossier. Trouvé par la
  revue indépendante de la 0.1.19 et montré avec la 0.1.18 publiée.

Une configuration du projet lui-même n'avait aucun effet, et avec l'interface pour programmes
activée un programme ne peut pas en écrire une : `write` et `move` de `.cargo/config.toml` sont
refusés, et une page qui atteint `.cargo` est arrêtée. Sans l'interface, une page écrit avec les
droits du développeur, et avec le cache sous le dossier servi elle pouvait laisser une
configuration au-dessus de lui.

Depuis la 0.1.19 :

- **La même bibliothèque quoi que disent la configuration et l'environnement.** cargo tourne avec un
  environnement vidé qui garde `PATH`, `HOME`, `TMPDIR`, `SDKROOT` et `DEVELOPER_DIR`. Les wrappers
  sont vidés, l'éditeur de liens de l'hôte et dix valeurs du profil de release sont fixés avec
  l'appel, et la source porte un nom à elle, qu'aucune configuration ne peut nommer. Le test prépare
  la bibliothèque avec chacun de ces réglages et compare chaque fichier avec la bibliothèque d'une
  exécution sans configuration. Aucun programme d'une configuration ne tourne.
- **Rien au-dessus du cache n'est pris pour le workspace.** Le projet auxiliaire de la
  préparation est un workspace à lui, donc cargo ne cherche pas plus haut et n'y écrit aucun
  lockfile. Le test compare la bibliothèque et la liste des fichiers au-dessus du cache avant et
  après. La copie privée d'un projet est protégée de la même façon : quand un workspace au-dessus
  du cache la nomme comme membre, le projet répond 501 et cargo n'écrit rien.
- **Ce qui ne peut pas être supplanté refuse la préparation,** avec le fichier ou la clé et
  l'issue : `[env]`, `paths`, `[patch]`, `include`, un éditeur de liens dans une table
  `target.'cfg(..)'`, une surcharge d'un paquet dans le profil, une table que Rusterpret ne connaît
  pas, un fichier qui n'est pas un fichier régulier ou qui dépasse 16 MiB, un dossier, une erreur
  de syntaxe. La réponse est 501. Avant que rien ne soit construit, le plan de cargo est lu, et
  un paquet de la bibliothèque standard qui viendrait d'un autre endroit que les sources de la
  toolchain refuse lui aussi la préparation ; les chemins sont résolus d'abord, parce que cargo y
  garde un `..`.
- **Le serveur écoute quand même.** Chaque page répond avec la raison, et une fois la
  configuration réparée la requête suivante prépare la bibliothèque, sans redémarrage. Le
  playground s'arrête à son démarrage avec la raison et un code de sortie différent de 0.
- **La bibliothèque est reconstruite pour la 0.1.19,** comme pour chaque version : le dossier du
  cache porte la version, une bibliothèque de la 0.1.18 n'est donc pas reprise.
- **Par rapport à la 0.1.18, les appels du compilateur diffèrent par deux ajouts,**
  `-C linker=cc` et `-C codegen-units=16`, dans les 31 unités (`units.txt` au même endroit).

### Pas encore pris en charge dans la 0.1.19

- `include` dans une configuration de cargo, et un éditeur de liens dans une table
  `target.'cfg(..)'` au-dessus du dossier du cache.
- Les sources autres qu'une source de répertoire vers lesquelles une configuration mène cargo ne
  sont pas regardées ; la limite pour cargo met fin à un cargo qui s'y bloque.
- La configuration du cargo home propre à Rusterpret, sous le dossier de cache, n'est pas
  regardée avant que cargo tourne : qui peut y écrire peut aussi remplacer la bibliothèque
  préparée. Et cargo lit la configuration trois fois pendant la préparation de la bibliothèque
  standard, pour les réglages, le plan et la construction ; un changement entre elles n'est pas
  remarqué.
- Ce que listait la 0.1.18 reste : les flags pour le compilateur, `[lints]`, `[patch]` et
  `[replace]`, un workspace avec des membres, une bibliothèque atteinte par un lien.

### Tests

- 14 nouveaux tests dans `quick` et quatre dans la nouvelle zone `cold-start` de `full`, qui
  prépare la bibliothèque standard 29 fois avec un cache vide à elle (environ 9 minutes).
- Mutations, chacune construite et exécutée contre ses tests (`research/2026-12-16-0.1.19/`) :
  9 sur 10 pour le lockfile, la limite, `include`, la taille et la source de répertoire sont
  passées au rouge, la dixième est la protection sans test nommée plus haut ; la mutation qui
  prend un dossier pour un fichier absent a fait passer ses deux tests au rouge ; 7 sur 7 pour la
  bibliothèque standard sont passées au rouge.

### Mesuré

La 0.1.19 contre la 0.1.18 telle qu'installée depuis crates.io, à tour de rôle, sur le commit
`266200d` depuis un worktree à lui, la phase `install` sur `64273bf` et la phase `crates` une fois
de plus sur `e40c674`, dont le code est le code final ; les tableaux sont dans
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Les pages n'ont pas changé** au-delà de ce dont diffèrent les passes d'un même programme : une
  requête inchangée 0,145 à 0,172 ms contre 0,162 à 0,174 ms, la première requête après la
  modification d'une page de 196 lignes 36,4 à 39,0 ms contre 36,7 à 39,3 ms. Le formulaire d'un
  cas déjà enregistré est plus bas de 0,02 ms dans les trois passes.
- **Un projet avec un `Cargo.toml` prend autant de temps que dans la 0.1.18 :** un démarrage
  ultérieur 296 à 309 ms, la première requête après une modification de `Cargo.toml` 297 à 298 ms,
  une requête inchangée 0,39 à 0,49 ms.
- **Le premier démarrage après la mise à jour prépare de nouveau la bibliothèque standard,** comme
  après chaque mise à jour : 15,34 s et 15,18 s avec un cache vide, à côté de 15,09 s et 14,94 s
  pour la 0.1.18, un démarrage chacune. Dans l'installation neuve il a pris 14,7 à 15,1 s en trois
  passes. Que les appels du compilateur portent maintenant `-C linker=cc` et
  `-C codegen-units=16` ne se voit dans aucune ligne des pages.
- **Une configuration de cargo de 400 MiB** se trouve plus haut, dans la partie sur les fichiers de
  cargo.

### Vérification de la 0.1.19

Sur un Mac, des cas isolés ont tourné à la main, sur les commits nommés, avec macOS 27.3 sur
arm64 ; les tests de la 0.1.19 n'y ont pas tourné dans leur ensemble.

- Sur `46f26fe` : un dossier à la place de `.cargo/config.toml` et de `.cargo/config`, dans le
  dossier servi et dans le dossier au-dessus, répond 500 avec le chemin et `Is a directory` et,
  une fois retiré, 200 avec la valeur native depuis le même processus.
- Sur `1f03ad5` : avec un cache vide et une configuration au-dessus du cache, un wrapper et un
  éditeur de liens répondent 200 et leur marqueur n'est pas écrit, `overflow-checks` répond 200,
  `[env]` et `paths` répondent 501 avec la clé, et un dossier répond 501 puis 200 depuis le même
  processus.
- Sur `64273bf`, le code du premier candidat : le premier démarrage avec un cache vide répond 200
  avec et sans `SDKROOT` et `DEVELOPER_DIR`, donc `cc` trouve les outils dans l'environnement vidé ;
  un wrapper dans la configuration et dans l'environnement du serveur ne laisse aucun marqueur ;
  `[env]`, `paths`, une table `source.rusterpret-std` et un dossier répondent 501 puis 200. Un
  lockfile absent est écrit comme cargo l'écrit, un fichier sans droit d'écriture répond 500 comme
  cargo échoue, un lien est refusé avec le lien et la cible inchangés, et un membre d'un workspace
  au-dessus n'en reçoit aucun. Parmi les cas de la zone `cold-start`, 17 ont réussi ainsi que celui
  du cache sous le dossier servi. Non exécutés là-bas : les cas avec une source étrangère et son
  script de build, le lien qui ne mène nulle part, le tube nommé et la limite pour un cargo bloqué.
- Également sur `64273bf` : un lien qui ne mène nulle part comme `~/.cargo/config.toml` répond 200
  avec un cache vide et avec un cache rempli, comme nativement ; `paths` et une table
  `source.rusterpret-std` répondent 501 puis 200 ; six serveurs arrêtés par SIGTERM ne laissent
  rien. Le gardien y a tourné sous le `/bin/sh` de macOS, Bash 3.2.57, avec un remplaçant de
  cargo : avec `--cargo-limit 2` la réponse est 503 avec la raison après 2,013 s pendant qu'une
  page statique répond 200, après SIGTERM et SIGKILL du serveur les deux groupes de processus sont
  vides au bout d'environ 40 ms, et un code de sortie de 42 avec 3 145 728 octets de sortie
  standard et 4 194 304 octets d'erreur standard passe sans changement. Non exécuté sous macOS :
  une source menée ailleurs avec un marqueur dans son script de build, un tube qui bloque, et
  SIGKILL avec un vrai cargo bloqué ; sous Linux, la zone `cold-start` et les tests du gardien les
  montrent.

La revue indépendante du candidat `f4f4e5c` par un autre fil du développeur, qui n'a pas écrit le
code (`research/2026-12-16-0.1.19-review-2/`) : ses sondes ont tenu pour une source de la
bibliothèque standard nommée sous quatre graphies, pour l'environnement du serveur et `[alias]`, qui
ne changent rien, et pour chaque cas du lockfile, chacun à côté de `cargo run`. Elle a trouvé une
erreur : un `Cargo.toml` au-dessus du dossier du cache qui prend le projet auxiliaire pour un membre
de son workspace donnait une autre bibliothèque standard et écrivait un `Cargo.lock` à côté de lui,
dans la 0.1.18 aussi. Et elle a montré que la vérification du plan de cargo seule pouvait être
contournée par un chemin passant par les sources de la toolchain, que le droit d'écrire un lockfile
était lu dans son mode au lieu de l'ouvrir, et que les deux limites n'étaient pas décrites.
`e40c674` corrige les quatre, comme décrit plus haut. La contre-épreuve avec la 0.1.18 publiée y
montre la même erreur : une autre bibliothèque et un `Cargo.lock` écrit dans le dossier au-dessus du
cache (`research/2026-12-16-0.1.19/workspace-0.1.18.txt`). Dans son second tour, sur `21dcc50` avec
le code de `e40c674`, onze sondes ont tourné : les dix du premier tour ont réussi sans changement,
un workspace au-dessus du cache sous quatre formes laisse la même bibliothèque et aucun `Cargo.lock`
au-dessus, et un projet dont la page déborde répond 501 sous un workspace au-dessus du cache avec un
profil à lui, là où un 200 avec une valeur fausse aurait été l'erreur. Sans le refus de la source,
la vérification du plan seule a refusé avec 501 le chemin simple et le chemin avec `..`, et aucun
script de build n'a tourné. Son verdict était de publier. Seulement lu, non exécuté : un lockfile
d'un autre propriétaire, les deux moments entre une vérification et l'appel de cargo qui la suit, et
un lockfile que cargo laisse tel quel. Un message reste comme travail ouvert : un workspace
au-dessus du cache dont cargo ne peut pas charger les membres est refusé avec 501 pour un membre
hors du dossier servi, là où le conseil de déplacer le cache a sa place ; nativement le projet y
tourne.

Les vérifications propres du développeur sous Linux, avec leur sortie dans
`research/2026-12-16-0.1.19/` : des mutations du code, chacune construite et exécutée contre ses
tests, dont 9 sur 10, 1 sur 1, 7 sur 7, 7 sur 9 et, pour les corrections après la revue, 4 sur 4 ont
fait passer un test au rouge. Deux restées vertes sont des protections sans test à elles : un
lockfile que cargo laisse tel quel, et un lockfile illisible pris pour un fichier absent, ce que
rattrape la vérification des droits. La lecture du plan de cargo, la troisième restée verte, a un
test depuis la revue : sans le refus de la source, le plan seul refuse toujours le dossier étranger,
et si en plus ses chemins ne sont pas résolus, le démarrage à froid passe au rouge. Une autre a mis
fin à la passe qui la mesurait et ne compte pas. Un flag pour le compilateur dans l'environnement du
serveur laisse la bibliothèque standard telle quelle et refuse un projet avec 501, comme depuis la
0.1.18, tandis qu'un fichier seul répond 200 ; le cas `environment` de `cold-start` et le test des
flags le fixent.

`testctl.py full` a réussi sur `21dcc50`, sur une copie isolée, avec le client de référence.
Exécutées, les dix-sept zones : formatage et lint du programme, du paquet de fuzzing et de l'invité,
les 253 tests avec 6 ignorés (le benchmark, l'exécution d'endurance et les quatre du démarrage à
froid), la page du playground, la vérification avec le SDK TypeScript 1.32.2, les tests avec la
bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme avant,
l'exécution aléatoire approfondie avec la graine 1797464046 sur 20 000 tours, 181 s de fuzzing pour
chacune des quatre cibles, sans rien trouvé dans le budget pour aucune, le démarrage à froid avec 4
tests en 541 s et le paquet. Repris d'une passe antérieure : rien. Sauté : Miri et Loom, qui n'ont
rien à vérifier. Incomplet : rien. Aucune planification n'est en place. Après ce commit, seuls des
documents ont changé. Les commandes du README ont tourné sur le build release de `e40c674`.

### Publication de la 0.1.19

Publié le 2026-12-17 : le commit `d3e9f2f` avec le tag `v0.1.19` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et la crate `rusterpret` 0.1.19 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite l'installation a été exécutée comme un utilisateur l'exécute, hors du checkout, sous Linux (`research/2026-12-16-0.1.19/publication/`) :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.19 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'ensemble a pris 14.1 secondes, la compilation 13.2 secondes, à une charge de 2.0 à son début. Le premier démarrage de la commande installée a pris 15.1 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après le remplacement de `6 * 7` par `6 * 8`. La commande installée fait 2,291,880 octets, 40 de moins que la compilation du checkout. Cela n'a pas été examiné.
- Ce qui est nouveau dans cette version, avec la commande installée, sur une copie du projet de la première crate du clone neuf ci-dessous, avec `strsim` depuis une source de répertoire : la page a répondu 200 avec `1`. Une fois `Cargo.lock` retiré elle a répondu 200 avec `1`, et le lockfile était de nouveau là, octet pour octet l'original. Avec la version du paquet mise à 0.2.0 dans `Cargo.toml` elle a répondu 200 avec `1`, et le lockfile était égal à celui que `cargo run --offline` a écrit dans un jumeau du projet ; le journal a nommé les deux écritures avec leur raison. Avec `include` dans `.cargo/config.toml` elle a répondu 501 avec le nom, avec un dossier à la place de ce fichier 500, comme cargo y échoue, et après chaque retrait de nouveau 200 avec `1`, sans redémarrage. Après la fin du serveur aucun processus de cargo ne restait. `--cargo-limit` n'a pas tourné avec la commande installée.
- Une mise à jour : la même ligne, exécutée pour une copie d'un répertoire dans lequel `rusterpret` 0.1.18 avait été installé depuis crates.io, l'a remplacé par la 0.1.19 en 13.6 secondes, la compilation 13.1 secondes. Le premier démarrage ensuite a préparé de nouveau la bibliothèque standard et affiché son adresse après 14.9 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.18 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande ainsi installée fait 2,291,880 octets, autant que celle installée dans un répertoire vide.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), que rustup a mise par défaut, puis `rusterpret` 0.1.19. 35.7 secondes au total, 13.3 secondes pour la compilation. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 14.3 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,295,968 octets, 4,088 de plus que celle installée dans un répertoire vide ; cela non plus n'a pas été examiné.
- Un clone neuf du dépôt, sur `d3e9f2f` avec le tag `v0.1.19` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première passe, avec 253 réussis et 6 ignorés, en 114.3 secondes. Il a tourné une fois.
- Le README que crates.io affiche pour la 0.1.19 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois. Le MCP Registry liste la 0.1.16 : la 0.1.17, la 0.1.18 et la 0.1.19 n'y sont pas inscrites.

Hormis le stock propre à cargo des crates téléchargées, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Erreurs de la 0.1.19 et leurs enseignements

- **Un commit qui refusait tout premier démarrage a été poussé.** La vérification du plan de cargo
  lisait l'identifiant d'un paquet, et cargo nomme les paquets fournis avec la toolchain par
  l'identifiant de crates.io. `quick` a réussi, parce que son cache est chaud et qu'il ne prépare
  jamais la bibliothèque standard ; la zone `cold-start` l'a montré quelques minutes plus tard.
  Depuis, une modification de cette préparation exécute `cold-start` avant le push, et le plan de
  test la nomme comme déclencheur.
- **Un message de commit a nommé une passe verte qui était rouge.** La passe de `quick` avant le
  commit avait un échec, dû à un test qui lisait le journal du serveur avant que sa dernière ligne
  y soit ; le message portait le compte d'une passe antérieure. Depuis, le compte d'un message est
  lu dans la sortie de la passe de cet état précis. Le test attend maintenant sa ligne.
- **Un script a modifié le programme et s'est arrêté avant de modifier le test.** Deux fois, une
  passe de six minutes a répété un échec qu'on croyait corrigé, parce que la sortie du script
  était filtrée. Depuis, un tel script modifie un seul fichier ou affiche ce qu'il a modifié, et
  sa sortie est lue en entier.
- **Les sources ont été modifiées pendant qu'une passe les utilisait.** Une passe de `quick` est
  revenue avec vingt tests rouges qui n'avaient rien à voir avec la modification. Depuis, rien
  n'est modifié dans le dossier d'où une passe construit tant qu'elle n'est pas finie.
- **Une mutation a mis fin à la passe qui la mesurait.** Sans groupe de processus à lui, le
  gardien de cargo tue le groupe du serveur, et sous un test c'est la passe de test et le script
  autour. Le résultat compte comme non obtenu et est rapporté ainsi.
- **Le remplacement du numéro de version a touché une phrase nouvelle.** Dans cinq langues, la
  phrase sur la passe de la 0.1.18 sur un Mac est devenue une phrase sur la 0.1.19. Le compte de
  chaque version par langue, contre le fichier anglais, l'a trouvé avant le commit.

## 0.1.18 (2026-12-16)

La 0.1.18 renforce les bibliothèques d'un projet de la 0.1.17. Sa règle : un cas pris en charge
donne le résultat de `cargo run`, et un cas qui ne l'est pas donne 501 avec sa raison, jamais 200
avec une autre valeur. Les constats viennent des vérifications de l'agent « Rusterpret Debugger »
sur le candidat de la 0.1.17, sous Linux et sur un Mac, le 2026-12-15. La 0.1.18 est développée et
testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sur la base de la 0.1.17.

### Les flags pour le compilateur sont refusés avec leur nom

La 0.1.17 laissait de côté les rustflags d'une configuration de cargo et de l'environnement, sans un
mot : avec `rustflags = ["--cfg", "fast"]` sous `[build]`, une page qui renvoie `cfg!(fast)`
répondait `false` avec 200, là où `cargo run` affiche `true`. C'est une réponse fausse. La 0.1.18
répond à un tel projet par 501 et nomme le réglage, jusqu'à ce qu'une version ultérieure prenne les
flags dans les propres appels du compilateur par cargo.

- **Ce qui est refusé :** `build.rustflags` et `target.<triple>.rustflags` ou
  `target.<cfg>.rustflags` dans une configuration de cargo, sous forme de liste ou d'un seul texte ;
  `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` et
  `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` dans l'environnement du serveur ; et `build.target` ou
  `CARGO_BUILD_TARGET` qui nomme une autre cible que celle pour laquelle Rusterpret prépare.
- **Sans redémarrage.** Quand le fichier de configuration disparaît, la requête suivante répond de
  nouveau.
- **Une table `target.<cfg>` est refusée sans évaluer son `cfg`.** Elle peut refuser un projet dont
  les flags ne s'appliqueraient pas sur cette machine : bruyant, pas faux.
- **Un appel au lieu de deux.** Les réglages viennent d'un seul `cargo config get`, qui donne toute
  la configuration telle que cargo l'a fusionnée. La même réponse donne les noms de `[env]` et la
  table `unstable`, pour lesquels la 0.1.17 appelait cargo une fois chacun.

### Les dépendances de chemin sont vérifiées avant que cargo ne résolve quoi que ce soit

Pour une bibliothèque atteinte par un lien qui mène hors du dossier servi, la 0.1.17 répondait 501,
mais une trace des appels système faite par le debugger a montré que cargo avait déjà ouvert le
`Cargo.toml` à l'extérieur et regardé son `src/lib.rs`. La 0.1.18 demande d'abord à cargo les
seules dépendances de chemin d'une copie privée du manifeste (`cargo metadata --no-deps`, qui n'en
ouvre aucune), ouvre elle-même le manifeste de chacune, sous le dossier servi et sans passer par
aucun lien, le place dans la copie et redemande jusqu'à ce qu'aucun nouveau chemin n'apparaisse. Un
chemin qui quitte le dossier, ou un lien sur son trajet, est refusé à cet endroit.

- **Vérifié avec une trace :** avec le lien vers l'extérieur, aucun processus du serveur n'ouvre un
  fichier sous le dossier extérieur ; ce qui reste est un `readlink` de ce dossier, par lequel
  Rusterpret distingue un lien vers l'intérieur d'un lien qui mène dehors.
- **Un piège à la place du manifeste :** un manifeste extérieur qui n'est pas valide, ou un tube
  nommé à sa place, qui retiendrait un lecteur, ne change rien : la réponse est le 501, et le
  message de cargo sur le fichier n'apparaît pas.
- **Un manifeste qui nomme un workspace ou un membre hors du dossier servi** est refusé par 501, là
  où la 0.1.17 répondait 500 avec le message de cargo sur le fichier extérieur.
- **`[patch]` et `[replace]` sont refusés avant que cargo ne résolve.** Un paquet qu'ils prennent
  d'un chemin n'est pas parmi les dépendances de chemin que nomme cargo, et cargo ouvrait son
  manifeste, aussi hors du dossier servi, avant que la 0.1.17 ne le refuse. Désormais un
  `Cargo.toml` qui nomme `patch` ou `replace`, et une configuration de cargo qui définit l'un des
  deux, reçoivent un 501 avant cette exécution de cargo. La 0.1.17 refusait déjà tout paquet de ce
  genre pris dans un dossier, donc aucun projet qui tournait n'est refusé.
- **Trouvé par les en-têtes des tables et les clés.** Rusterpret suit les en-têtes des tables, les
  clés pointées et les tables en ligne du manifeste, avec les noms entre guillemets et leurs
  échappements résolus, après que cargo a accepté le fichier, et refuse quand une clé commence par
  `patch` ou `replace` au niveau supérieur. Une dépendance qui s'appelle elle-même `patch`,
  `replace` ou `lints` tourne, comme le montre un test face à `cargo run`. Un fichier dont il ne
  peut pas suivre la forme est refusé.
- **Pas fermé :** un `Cargo.toml` dans un dossier au-dessus du dossier servi est lu par la propre
  recherche de workspace de cargo. Quand il ne peut pas être lu, la réponse nomme ce type d'échec.

### `[lints]` est refusé avec son nom

Rusterpret n'applique pas les niveaux de `[lints]` d'un `Cargo.toml`, et la 0.1.17 le disait comme
limite connue : avec `dead_code = "deny"` et une fonction que personne n'appelle, `cargo run`
s'arrête sur l'erreur et la page répondait 200. La 0.1.18 répond 501 et nomme le fichier quand le
`Cargo.toml` du projet, ou d'une bibliothèque locale compilée pour la page, nomme `lints`, aussi
sous la forme `lints.workspace = true`. Sans la table, la requête suivante répond de nouveau, sans
redémarrage. Une bibliothèque qui n'est pas compilée, une seulement pour les tests, n'apporte aucun
refus. Une table `[lints]` dans une configuration de cargo n'a pas d'effet avec le cargo épinglé :
essayée, elle donne l'avertissement et aucune erreur, donc elle n'est pas refusée. Par l'interface,
le refus arrive comme le statut 501 de `run` avec le même texte.

### Vos propres bibliothèques

- **Une bibliothèque réservée aux tests ou à un build est laissée de côté.** Une bibliothèque locale
  sous `[dev-dependencies]` seulement répondait 500 dans la 0.1.17 (« no matching package »), et une
  sous `[build-dependencies]` d'un paquet sans script de build, 501. Aucune n'agit sur `cargo run`,
  et les deux projets répondent maintenant comme en natif. Avec un script de build, le 501 reste.
- **`#![feature]` dans une bibliothèque locale.** Une bibliothèque locale peut activer une
  fonctionnalité instable de la nightly épinglée, comme le peut une page et comme en natif ; la
  0.1.17 répondait `E0725`. Un test exécute une bibliothèque avec `#![feature(specialization)]`
  face à `cargo run`. Une crate de crates.io garde `E0725`.
- **Une bibliothèque nommée par un chemin absolu** sous le dossier servi s'exécute tant que
  l'interface pour les programmes est désactivée, et une modification de celle-ci donne le nouveau
  résultat à la requête suivante. Tant que l'interface est activée, elle reste refusée par 501.
- **Une nouvelle version d'une bibliothèque locale.** Quand la version dans le `Cargo.toml` d'une
  bibliothèque change, `cargo run` écrit lui-même le nouveau `Cargo.lock`, et Rusterpret, qui
  n'écrit jamais de fichier de verrouillage, répond 500. La réponse nomme maintenant la nature de
  l'échec aussi sans l'interface : `Cargo.lock` ne correspond pas à `Cargo.toml`, avec la commande
  qui l'écrit. Après que cargo l'a écrit, la requête suivante répond sans redémarrage. Écrire le
  fichier de verrouillage est le travail d'une version ultérieure.
- **`pthread` et `dl` sur un Mac.** La bibliothèque système de macOS porte les deux, si bien que,
  pour une cible Apple, une crate qui les nomme avec `#[link]` n'est plus refusée. `util` reste
  refusée là. Vérifié avec la bibliothèque standard de macOS interprétée sous Linux ; le debugger a
  vu les trois refus de la 0.1.17 sur un Mac.

### Sécurité

- **`paths` dans une configuration de cargo est refusé avant que cargo ne tourne.** La revue
  indépendante du candidat `b1662c5` a trouvé que `paths = [...]` dans la configuration du dossier
  de cargo ou du projet faisait ouvrir au premier `cargo metadata` un manifeste hors du dossier
  servi avant que le refus n'arrive : avec un manifeste non valide à cet endroit, la réponse était
  500 avec le message de cargo, et avec un tube nommé à sa place 503 après 74 s, et un processus de
  cargo restait en vie après la fin du serveur. La 0.1.17 et les versions antérieures sont
  concernées, ce que montre le cas : le tube face à la 0.1.17 installée a donné 503 après 75 s et a
  laissé cargo derrière lui. La 0.1.18 refuse `paths` par 501 avec son nom tiré de la réponse de
  `cargo config get`, comme `[patch]` et `[replace]`, avant tout autre appel de cargo.
- **Un tube nommé à la place d'un fichier que cargo lit ne retient plus le serveur.** Le delta de la
  revue a trouvé qu'un tube nommé en guise de `.cargo/config.toml` dans le dossier servi ou dans un
  dossier au-dessus faisait attendre le serveur lui-même : le port ouvert, aucune réponse, aucune
  ligne dans le journal, et `--analysis-limit` n'agissait pas, dans un cas pendant 14 minutes. Le
  serveur lisait ces fichiers lui-même, pour la marque du projet, sans limite. La 0.1.17 et les
  versions antérieures sont concernées, ce que montre le cas dans le dossier servi. Désormais le
  serveur ne lit `Cargo.toml`, `Cargo.lock` et les fichiers de configuration de cargo que s'ils sont
  des fichiers ordinaires, et avant chaque appel de cargo il regarde `Cargo.toml`, `.cargo/config`
  et `.cargo/config.toml` du dossier servi jusqu'à la racine, `Cargo.lock` et le dossier de cargo :
  si l'un d'eux est un tube, un périphérique ou un socket, la réponse est 501 avec sa raison, et
  cargo ne tourne pas. Un `Cargo.toml` au-dessus du dossier servi fait maintenant aussi partie de ce
  que le serveur surveille, si bien que sa modification prépare de nouveau le projet. Un test met un
  tube à huit endroits, avec et sans l'interface : 501 en quelques secondes, un fichier du dossier
  livré entre-temps, et la page de nouveau sans le tube, sans redémarrage. Entre le regard et la
  lecture un fichier peut encore être échangé ; pour ce cas le gardien ci-dessous arrête cargo avec
  le serveur.
- **Aucun processus de cargo ne survit au serveur.** Jusqu'ici seul un état plus récent du projet
  arrêtait un appel plus ancien de cargo. Désormais un gardien lance chaque appel de cargo :
  `/bin/sh`, chef d'un nouveau groupe de processus, lance cargo dans ce groupe et attend sur un tube
  venant du serveur ; quand le tube se ferme, aussi parce que le serveur a été tué, il tue son
  propre groupe et rien d'autre. Le gardien est là avant cargo, il ne tue aucun processus par un
  numéro, et il n'utilise que ce que le shell a d'intégré, si bien qu'aucun programme du `PATH` du
  serveur ne tourne. Un état plus récent arrête un appel plus ancien en fermant ce tube. Des tests
  retiennent cargo à un tube nommé là où il cherche un workspace au-dessus du projet, avec et sans
  l'interface et avec un `PATH` dont `cat`, `kill`, `sleep` et `sh` laisseraient une trace, arrêtent
  le serveur par SIGKILL et ne trouvent aucun processus qu'il a lancé ; un état plus récent laisse
  un cargo en attente, pas deux. Sur cinq mutations du gardien, quatre font échouer un test, et une,
  où cargo hérite de l'extrémité de lecture du tube, ne change rien.

### Pas encore pris en charge dans la 0.1.18

Tout ce qui est listé pour la 0.1.17 vaut toujours, sauf ce que cette version corrige. Un workspace
avec des membres, une bibliothèque atteinte par un lien à l'intérieur du dossier servi et une
bibliothèque nommée par un chemin absolu tant que l'interface est activée répondent 501. `[lints]`,
les flags pour le compilateur et l'environnement que cargo définit pour un paquet ne sont pas
appliqués et répondent 501 avec leur nom. Un cas est connu où un projet répond 200 là où `cargo run`
donne une autre valeur : tant que l'interface pour les programmes est activée, un nom que définit
l'`[env]` d'une configuration de cargo est absent pour `option_env!`, comme l'a décidé la 0.1.17,
parce que le refus dirait à un programme ce que contient la configuration.

Trois choses trouvées par la revue du delta restent ouvertes pour la prochaine version, et aucune
n'est nouvelle. Un `include` dans une configuration de cargo mène cargo à un fichier que Rusterpret
ne regarde pas : avec un tube ou un périphérique à cet endroit cargo attend, la page répond 503, le
serveur continue de répondre et rien ne reste après sa fin ; avec `/dev/zero` cargo lit sans fin, et
sa mémoire n'a pas été mesurée. Un très gros fichier surveillé : avec 400 MB en guise de
`.cargo/config.toml` la première réponse a été 500 après 50 s malgré la limite, chacune des
suivantes a pris 2.5 s et le serveur a grossi jusqu'à 1,230 MB, parce qu'il lit et hache ce fichier
à chaque requête ; cela n'a pas été exécuté avec la 0.1.17. Et les dossiers d'une source de
répertoire, où un tube en guise de `Cargo.toml` d'un paquet retient cargo.

### Tests

Nouveaux tests, chacun comparé avec `cargo run` du même projet :

- des flags dans une configuration, sous quatre graphies, avec et sans l'interface, chacun refusé
  avec son nom et de nouveau répondu après la suppression du fichier, et `build.target` pour une
  autre machine ;
- des flags dans l'environnement du serveur, dans quatre variables, avec et sans l'interface, et
  `CARGO_BUILD_TARGET` ;
- un lien vers une bibliothèque extérieure, avec un manifeste non valide et avec un tube nommé à sa
  place ;
- une dépendance de chemin extérieure dont le manifeste n'est pas valide, avec et sans
  l'interface : le 501, et aucun mot du fichier dans la réponse, le journal ou le message de cargo ;
- une bibliothèque seulement sous `[dev-dependencies]`, et une seulement sous
  `[build-dependencies]` ;
- une bibliothèque avec `#![feature(specialization)]` et une avec `#![feature(rustc_attrs)]` ;
- une bibliothèque nommée par un chemin absolu, modifiée deux fois, refusée tant que l'interface est
  activée, et refusée quand le chemin mène dehors ;
- une bibliothèque dont la version change, jusqu'à ce que cargo ait écrit le fichier de
  verrouillage et après ;
- `[lints]` dans le `Cargo.toml` de la page et d'une bibliothèque, face à `cargo run`, qui s'arrête
  sur le lint : refusé par HTTP et par `run` de l'interface, de nouveau répondu sans la table, et
  pas refusé pour une bibliothèque seulement pour les tests ;
- `[patch]` sous deux graphies, l'une avec un échappement dans son nom, et `[replace]`, chacun
  nommant un manifeste extérieur non valide, avec et sans l'interface, et `[patch]` dans une
  configuration de cargo, face à `cargo run`, qui prend le patch ;
- un projet avec trois bibliothèques locales appelées `patch`, `replace` et `lints`, avec les trois
  mots aussi comme mots-clés, dans un texte de plusieurs lignes et sous `[package.metadata]`, qui
  répond comme `cargo run` ; et les trois tables sous 14 graphies, comme en-têtes, clés pointées et
  tables en ligne, chacune refusée, trois d'entre elles comme workspace avec des membres ;
- `pthread`, `dl` et `util` nommées par une page, pour Linux et pour la bibliothèque standard de
  macOS ;
- `paths` dans la configuration du projet et du dossier de cargo, chacune nommant comme manifeste un
  tube nommé extérieur : 501 en quelques secondes et aucun processus de cargo après la fin du
  serveur, et un cargo bloqué sur un tube au-dessus du projet, qui se termine avec le serveur ;
- `rusterpret --version` et `-V`, qui affichent `rusterpret` et la version et se terminent avec 0.
  Jusqu'à la 0.1.17, les deux affichaient l'aide d'utilisation.

Tests de la 0.1.17 qui indiquent maintenant aussi le côté natif, écrits par le debugger : un module
trouvé deux fois (`E0761`) avec l'exécution de cargo, un script de build du paquet de la page que
cargo exécute, les valeurs que cargo donne pour `CARGO_PKG_NAME`, `CARGO_PRIMARY_PACKAGE` et
`CARGO_PKG_VERSION`, et `cfg!(panic = "abort")` sous le profil. Deux attentes valent par plateforme
depuis l'exécution sur un Mac : une bibliothèque nommée avec `+verbatim` se lie en natif sur macOS
et échoue sous Linux, et cargo passe `-C split-debuginfo` sur macOS, ce qui n'agit pas sur une
analyse. La deuxième exécution sur un Mac, de la 0.1.17 publiée, en a ajouté deux : l'éditeur de
liens de macOS ne fait qu'avertir d'un second `__rust_dealloc`, et le programme affiche 11, là où il
ne se lie pas sous Linux ; et cargo y nomme `DYLD_FALLBACK_LIBRARY_PATH` au lieu de
`LD_LIBRARY_PATH`. Dans les deux cas, Rusterpret répond comme avant, dans le premier par 501. Les
quatre ont tourné sous Linux, aussi avec la bibliothèque standard de macOS interprétée, et pas sur
un Mac : si `+verbatim` et `-C split-debuginfo=unpacked` y passent, le debugger le vérifie après la
publication.

### Mesuré

La 0.1.18 contre la 0.1.17 telle qu'installée depuis crates.io, à tour de rôle, sur le commit
`4f539ea` depuis un worktree à lui ; les tableaux sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

- **Les pages sans projet** n'ont pas changé au-delà de ce dont diffèrent les passes d'un programme
  : une requête inchangée, 0.158 à 0.189 ms contre 0.159 à 0.187 ms ; la première requête après la
  modification d'une page de 196 lignes, 36.0 à 37.3 ms contre 36.6 à 37.2 ms.
- **Un projet avec un `Cargo.toml` démarre 10 à 20 ms plus tard** et prend autant de plus après une
  modification de `Cargo.toml` : un démarrage ultérieur prenait 283 à 298 ms et prend 300 à 310 ms.
  Un appel de cargo en plus nomme les dépendances de chemin avant que rien ne soit résolu, et un
  shell entoure chaque appel.
- **Une requête inchangée d'un projet** a pris 0.45 à 0.51 ms à côté de 0.38 ms, parce que le
  serveur interrogeait le système deux fois pour chaque fichier surveillé qui manque. Le commit
  `058c277` interroge une fois. Il n'a été mesuré que pendant qu'un autre agent compilait : 0.39 à
  0.42 ms à côté des 0.39 à 0.49 ms de la 0.1.17, une observation et non une comparaison.
- **Le formulaire pour un cas déjà enregistré** a mesuré 0.03 ms de plus dans les trois passes,
  0.425 à 0.432 ms contre 0.390 à 0.411 ms. Sa cause n'a pas été cherchée.

### Vérification de la 0.1.18

La revue indépendante du candidat `b1662c5` par un autre fil du développeur, qui n'a pas écrit le
code (`research/2026-12-15-0.1.18-review/`) : ses sondes des chemins de sortie du dossier servi, du
profil, des flags, de `[env]`, des programmes nommés dans une configuration, de git et d'un autre
registre hors ligne et de `[lints]` sous 18 graphies ont tenu, et 9 de ses 11 mutations du code ont
fait échouer un test. Des deux qui sont passées, celle des noms sur Apple fait échouer le test quand
il tourne avec la bibliothèque standard de macOS, comme le lance le domaine `foreign-target` de
`testctl.py full`, et l'autre change `-Zallow-features=` de cargo en `-Zallow-features=x`, qui
n'autorise toujours aucune feature que demande un manifeste, si bien que rien ne change qu'un test
pourrait voir. Son verdict était de ne pas publier avant le cas de `paths`, que la 0.1.18 corrige
comme ci-dessus.

Le même fil a ensuite revu chaque correction. Sur `bd42a22` il a lu le premier gardien et nommé deux
instants où cargo n'en avait pas, et des programmes pris dans le `PATH`. Sur `fbe5b2c`, avec le
gardien tel qu'il est maintenant, 17 sondes ont tenu : aucun processus n'est resté après l'arrêt du
serveur par KILL, TERM ou INT, le tube n'était tenu que par le serveur et le shell, le code de
sortie et 70 MB de sortie de cargo ont été transmis. Le même tour a trouvé le tube nommé à la place
d'un fichier de configuration, qui retenait le serveur lui-même. Sur `ce9734a`, qui corrige cela,
neuf sondes ont tenu, chacune de six mutations des corrections a fait échouer un test, et son
verdict a été de publier (`research/2026-12-16-0.1.18-delta/`). Non vérifié : un socket à la place
d'un tel fichier, la source de répertoire avec un tube par la revue elle-même, le cas au-dessus du
dossier servi contre la 0.1.17, `-C split-debuginfo` et `+verbatim` sur un Mac, et l'instant entre
le regard sur un fichier et sa lecture.

`testctl.py full` a réussi sur `a4c6fd6`, sur une copie isolée, avec le client de référence.
Exécutés, les seize domaines : format et lint du programme, du paquet de fuzzing et de l'invité, les
238 tests dont 2 ignorés, la page du playground, la vérification avec le TypeScript SDK 1.32.2, les
tests avec la bibliothèque standard de `aarch64-apple-darwin`, dont deux sont laissés de côté comme
avant, la passe aléatoire profonde avec la graine 1797446525 sur 20,000 tours, 181 s de fuzzing pour
chacune des quatre cibles, sans rien trouver dans le budget pour aucune, et le paquet. Repris d'une
passe antérieure : rien. Sautés : Miri et Loom, qui n'ont rien à vérifier. Incomplet : rien. Aucune
planification n'est en place. Les commandes du README ont tourné sur `058c277` ; après ce commit
seuls des documents ont changé. `mcp-publisher` 1.8.33 a déclaré `server.json` valide. Le MCP
Registry liste toujours la 0.1.16 : la 0.1.17 n'y a pas été inscrite, parce que la connexion pour
cela a expiré sans confirmation.

### Publication de la 0.1.18

Publié le 2026-12-16 : le commit `c22b783` avec le tag `v0.1.18` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release de ce tag et la crate `rusterpret` 0.1.18 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite l'installation a été exécutée comme un utilisateur l'exécute, hors du checkout, sous Linux (`research/2026-12-16-0.1.18/publication/`) :

- L'installeur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.18 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'ensemble a pris 15.4 secondes, la compilation 13.9 secondes, à une charge de 48 à son début, due au travail d'autres. Le premier démarrage de la commande installée a pris 15.2 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après le remplacement de `6 * 7` par `6 * 8`. La commande installée fait 2,211,616 octets, 184 de plus que la compilation du checkout. Cela n'a pas été examiné.
- Ce qui est nouveau dans cette version, avec la commande installée : `rusterpret --version` et `-V` ont affiché `rusterpret 0.1.18`. Une copie du projet de la bibliothèque locale du clone neuf ci-dessous, dont la page renvoie `cfg!(fast)`, a répondu 200 avec `false`. Avec `rustflags = ["--cfg", "fast"]` sous `[build]` de sa configuration elle a répondu 501 et nommé `build.rustflags`, là où `cargo run` du même projet a affiché `true`. Avec `paths` dans la configuration, avec `[lints]` dans `Cargo.toml` et avec un tube nommé en guise de `.cargo/config.toml` elle a répondu chaque fois 501 avec la raison, et après chaque retrait de nouveau 200 avec `false`, sans redémarrage. Après la fin du serveur aucun processus de cargo ne restait.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.17, l'a remplacé par la 0.1.18 en 13.2 secondes, la compilation 12.5 secondes. Le premier démarrage ensuite a préparé de nouveau la bibliothèque standard et affiché son adresse après 15.0 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.17 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande ainsi installée fait 2,211,616 octets, autant que celle installée dans un répertoire vide. Un premier essai de cette vérification a échoué à cause de son propre montage, qui installait la 0.1.17 avec la toolchain par défaut de la machine au lieu de celle qui est fixée.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), que rustup a mise par défaut, puis `rusterpret` 0.1.18. 34.9 secondes au total, 13.0 secondes pour la compilation. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 15.9 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,215,112 octets, 3,496 de plus que celle installée dans un répertoire vide ; cela non plus n'a pas été examiné.
- Un clone neuf du dépôt, sur `c22b783` avec le tag `v0.1.18` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première passe, avec 238 réussis et 2 ignorés, en 102.8 secondes. Il a tourné une fois.
- Le README que crates.io affiche pour la 0.1.18 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois. Le MCP Registry liste la 0.1.16 : ni la 0.1.17 ni la 0.1.18 n'y sont inscrites, parce que la connexion par code d'appareil a expiré sans confirmation et que le jeton du dépôt ne peut pas ajouter le workflow qui publierait l'entrée.

Hormis le stock propre à cargo des crates téléchargées, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Erreurs de la 0.1.18 et leurs enseignements

- **Une mesure sur du code qui changeait sous elle.** Le benchmark compile le programme avant chaque
  passe, et le gardien a été réécrit dans le même checkout pendant que la mesure tournait. Dès sa
  deuxième passe elle a mesuré du code qu'aucun test n'avait exécuté, et elle s'est arrêtée dans la
  phase `crates` parce que ce gardien tuait cargo aussitôt : une tâche d'arrière-plan d'un shell lit
  `/dev/null`, pas le tube. Rien de ce passage n'est utilisé. Depuis, une mesure tourne depuis un
  worktree à elle sur un commit fixe, dans lequel rien n'est modifié, et sa note nomme ce commit.
- **Une exécution que personne n'attendait.** La mesure a été lancée détachée, pour survivre à la
  session. Elle s'est arrêtée après 46 minutes, rien n'a réveillé le développeur, et le travail est
  resté à l'arrêt 16 heures, un serveur de l'exécution arrêtée écoutant encore. Depuis, une longue
  exécution est une commande d'arrière-plan du tour, dont la fin est signalée, et après une
  interruption la première étape est de chercher ses propres exécutions et processus.

## 0.1.17 (2026-12-15)

La 0.1.17 exécute des pages dont le projet nomme des bibliothèques à lui avec `path`, la commande du
propriétaire du 2026-12-05 : ne modifier qu'une fonction de sa propre bibliothèque, laisser la page
intacte, recharger et voir le nouveau résultat. La 0.1.17 est développée et testée sous Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sur la base de la 0.1.16.

### Vos propres bibliothèques

Un projet peut nommer des bibliothèques sous son dossier avec un `path` relatif, et une telle
bibliothèque peut en utiliser une autre de la même façon. Une modification d'une fonction d'une
bibliothèque, d'un de ses modules ou d'un fichier de module qui manquait donne le nouveau résultat à
la requête suivante et n'exécute pas cargo ; voir
[Vos propres bibliothèques](README.md#vos-propres-bibliothèques).

- **Cargo planifie, le processus d'analyse compile.** Au démarrage du serveur, et quand
  `Cargo.toml`, `Cargo.lock` ou un fichier de configuration de cargo change, le plan de
  `cargo check --unit-graph` sur la copie privée donne à chaque bibliothèque locale son édition, ses
  features, son profil et ses dépendances, et `cargo check` ne prépare que les crates de crates.io.
  Le processus d'analyse compile ensuite lui-même chaque bibliothèque locale, dans l'ordre de leurs
  utilisations, par le même lecteur de fichiers que la page, et la passe à la page avec `--extern`.
- **Une bibliothèque reçoit un nouveau nom à chaque compilation.** Le processus d'analyse passe
  comme `-C metadata` une valeur aléatoire qui lui est propre et un compteur, si bien qu'un nom de
  symbole d'une bibliothèque locale ne représente jamais deux contenus différents, et qu'aucune
  traduction que le processus d'analyse a gardée d'une compilation antérieure ne peut s'exécuter. Si
  une bibliothèque est compilée de nouveau se décide comme pour une page, d'après les fichiers que
  le compilateur a lus et ceux qu'il a cherchés en vain : une bibliothèque est compilée de nouveau
  quand ses arguments, un de ces fichiers, la compilation d'une bibliothèque qu'elle utilise ou les
  noms que définit `[env]` ont changé, c'est-à-dire tout ce qui entre dans son résultat. La
  compilation d'une bibliothèque qu'elle utilise est comparée par son numéro, non par le nom de son
  fichier.
- **Ce que garde un processus d'analyse.** Les fonctions et les statics d'une bibliothèque locale,
  et les fonctions d'autres crates instanciées avec ses types, sont traduites avec la page et ne sont
  pas gardées entre les préparations, comme celles de la page. Les fonctions de bibliothèque que
  garde un processus d'analyse ne croissent pas avec les modifications d'une bibliothèque.
- **Pourquoi pas `cargo check` de la bibliothèque.** La sonde menée avant tout code
  (`research/2026-12-05-local-library/probe.txt`) a trouvé deux défauts sur cette voie. Cargo nomme
  un paquet de chemin d'après son emplacement, non d'après son contenu, si bien qu'après une
  modification du seul corps d'une fonction les noms de symboles restent les mêmes, et dans la sonde
  la traduction gardée de l'ancien corps s'est exécutée dans 2 cas sur 2 (constat A). Et cargo
  décide d'après l'heure d'un fichier s'il le vérifie de nouveau, si bien qu'un fichier dont l'heure
  a reculé n'a pas été vérifié (constat B). Les deux ont désormais un test.
- **Les arguments sont ceux de cargo.** Un test compare les arguments de chaque bibliothèque avec
  ceux que `cargo check -v` passe à `rustc` pour la même unité : avec une feature activée et
  désactivée, les éditions 2021 et 2024, et une bibliothèque qu'une autre bibliothèque locale
  utilise. Toute différence fait échouer le test, sauf `-C metadata`, `-C extra-filename`,
  `-C incremental`, les chemins de la sortie et de `-L`, le chemin de la source et le format des
  messages, `-C linker=` et `-C strip=`, qui n'agissent pas sur une analyse, et `--sysroot`,
  `-Zalways-encode-mir` et `-Zallow-features=`, qui sont ceux de Rusterpret : comme pour une crate de
  crates.io il ajoute `-Zalways-encode-mir` et le `--sysroot` de sa bibliothèque standard préparée,
  et `-Zallow-features=` vient de la façon dont il lance cargo.
- **La page prend les réglages de son paquet.** Les réglages de la page viennent de l'unité de son
  paquet dans le même plan, par la même fonction que pour une bibliothèque : `--cfg` de ses
  features, `--check-cfg`, `-C overflow-checks`, `-C debug-assertions` et les bibliothèques de
  crates.io. Le test ci-dessus les compare aussi à `cargo check -v`, avec un profil qui désactive les
  vérifications de dépassement, les assertions de débogage et les informations de débogage.
  Jusqu'ici une page tournait avec les vérifications de dépassement et les assertions de débogage
  quoi que dise le profil, si bien que `[profile.dev] overflow-checks = false` donnait une panique là
  où `cargo run` donne la valeur repliée ; cela vaut pour les pages depuis la 0.1.15.
- **`panic = "abort"` est refusé.** Un profil avec `panic = "abort"` reçoit un 501, pour une page et
  pour une bibliothèque locale. En natif, une panique termine alors le processus sans déroulement,
  et aucun test ne montre que l'interpréteur fait de même. Jusqu'ici une bibliothèque recevait
  `-C panic=abort` et la page non, si bien que `cfg!(panic = "abort")` différait entre elles.
- **Une dépendance inutilisée, comme cargo la traite.** Cargo passe à chaque unité
  `--force-warn=unused_crate_dependencies` avec `--json=unused-externs-silent`. Avec ce réglage
  JSON, le compilateur ne signale pas du tout ce lint, lu dans `report_unused_deps_in_crate` du
  compilateur épinglé, si bien qu'une bibliothèque ou une page avec
  `#![deny(unused_crate_dependencies)]` et une dépendance qu'elle n'utilise pas compile en natif.
  Rusterpret écrit ses messages sous forme de texte et ne peut pas reprendre ce réglage ; il plafonne
  plutôt le lint à `allow` dans le compilateur, pour les pages comme pour les bibliothèques locales,
  ce qui sous `deny` et `forbid` donne la réponse de `cargo run`. Les deux réglages de cargo restent
  hors de la comparaison ci-dessus. La correction vaut aussi pour les pages ayant des dépendances de
  crates.io : depuis la 0.1.15, une telle page répondait 500.
- **`describe`** nomme les bibliothèques locales sous `dependencies.libraries`, chacune avec son nom
  de crate, son dossier, ses arguments et les bibliothèques locales qu'elle utilise, aussi dans le
  schéma que l'outil annonce. Tant que l'interface est activée, les chemins des arguments sont
  masqués comme dans les messages de cargo.
- **Toute réponse sur un fichier compte.** Quand le compilateur demande si un fichier existe et
  reçoit oui sans le lire, comme pour `mod a;` avec `a.rs` et `a/mod.rs`, ce fichier fait désormais
  aussi partie des sources de la page ou de la bibliothèque. Jusqu'ici une page gardait l'erreur
  `E0761` après la suppression de `a/mod.rs`, jusqu'à ce qu'un autre fichier change ; cela vaut pour
  les pages depuis avant la 0.1.15. Une réponse, résultat ou diagnostic, dépend des fichiers de
  chaque bibliothèque compilée pour elle, si bien que le diagnostic d'une bibliothèque disparaît
  quand un fichier d'une bibliothèque compilée avant elle change. Un dossier compte comme le
  compilateur le compte : son lecteur de fichiers demande `path.exists()`, à quoi un dossier répond
  oui, si bien qu'un dossier `part.rs` à côté de `part/mod.rs` donne `E0761` comme en natif, là où
  la réponse était jusqu'ici 200, pour les pages aussi depuis la 0.1.16, et la suppression de ce
  dossier est vue. Cargo lui-même ne voit pas un tel dossier, parce que les fichiers de ses
  empreintes sont des fichiers : `cargo run` sur une cible construite auparavant garde l'ancien
  programme, et une construction neuve donne `E0761`.
- **Un script de build qui apparaît plus tard.** L'existence de `build.rs` et de `src/lib.rs` dans
  le dossier du paquet de la page et de chaque bibliothèque locale est surveillée comme les
  manifestes, parce que cargo les trouve sans une ligne dans un manifeste. Un `build.rs` écrit
  pendant que le serveur tourne prépare de nouveau les dépendances et est refusé par 501 ; rien n'en
  s'exécute.
- **Un processus d'analyse arrêté ne laisse rien.** Les bibliothèques compilées d'un processus
  d'analyse se trouvent dans un dossier à lui dans le cache, et le serveur le supprime quand il
  arrête le processus. Chaque compilation y laisse une bibliothèque et un fichier de dépendances ;
  jusqu'ici le fichier de dépendances de chaque compilation précédente restait, parce que le
  compilateur le nomme `mylib-<name>.d` et que la suppression cherchait `libmylib-<name>.d`.
- **Un allocateur global n'importe où dans le programme.** La question de savoir si le programme a
  un `#[global_allocator]` est posée à chaque crate du programme, comme le compilateur la pose
  (`has_global_allocator` de chaque crate, lu dans `inject_allocator_crate` du compilateur épinglé),
  et non plus à la page seule. Un allocateur qui compte, dans une bibliothèque locale ou dans une
  crate de crates.io, s'exécute désormais comme un allocateur de la page. Jusqu'ici il était omis en
  silence : la page répondait `12345 0` là où `cargo run` donne `12345 1`, et pour une crate de
  crates.io cela valait depuis la 0.1.15. Deux allocateurs globaux dans le programme, ou un
  `#[alloc_error_handler]` à côté de celui de la bibliothèque standard, donnent l'erreur du
  compilateur avec ses mots, que le compilateur ne signale que là où il lie un programme, donc pas
  quand il compile une bibliothèque. Un allocateur d'une autre crate dont les fonctions arrivent
  sans MIR reçoit un 501 qui nomme la crate.
- **Une fonction que le chargeur exécute avant ou après `main` est refusée.** Un static qui place
  une fonction dans une section que le chargeur du système exécute, comme
  `#[used] #[link_section = ".init_array"]` tel que l'écrit la crate `ctor`, fait exécuter la
  fonction en natif avant `main`, ou après pour `.fini_array`. Rusterpret ne l'exécutait jamais :
  une sonde répondait `0` là où `cargo run` affiche `5`, en silence, depuis la 0.1.0. Désormais un
  tel static dans la page, dans une bibliothèque locale ou dans une crate de crates.io reçoit un 501
  à la préparation de la page, qui nomme la section, le static et la crate. Le compilateur est
  interrogé sur l'attribut (`link_section` de `codegen_fn_attrs`), non sur le texte. Les sections
  sont celles qu'exécute un programme natif de la toolchain épinglée, essayées une à une contre
  `cargo run` : `.preinit_array`, `.init_array` et `.init_array.<n>` avant `main`, `.fini_array` et
  `.fini_array.<n>` après, les tableaux que lit le chargeur (`DT_PREINIT_ARRAY`, `DT_INIT_ARRAY`,
  `DT_FINI_ARRAY` dans `elf.h`). `.ctors` et `.dtors` ne s'exécutent pas avec l'éditeur de liens de
  la toolchain (`rust-lld`), si bien qu'elles restent permises et répondent comme en natif, comme
  toute autre section, par exemple `.data.mine`. Sur macOS, `__mod_init_func` et `__mod_term_func`
  sont refusées ; cette liste n'est pas encore vérifiée sur un Mac. Les crates de la toolchain sont
  exclues, parce que la bibliothèque standard elle-même place sur Linux une fonction dans
  `.init_array` pour lire les arguments du processus.
- **L'assembleur, les fonctions nues et les noms de symbole fixes sont refusés.** Un `global_asm!`,
  une fonction nue (`#[unsafe(naked)]` avec `naked_asm!`) et un `asm!` où que ce soit dans le code
  de la page, d'une bibliothèque locale ou d'une crate de crates.io reçoivent un 501 à la
  préparation de la page, de même qu'une fonction ou un static exportés sous un nom de symbole fixe
  avec `#[no_mangle]` ou `#[export_name]`. Le texte de l'assembleur n'est pas lu : avec
  `.pushsection .init_array` il place une fonction devant `main` comme le fait un static, et le
  compilateur l'assemble aussi là où le code n'est jamais appelé ; la revue delta a trouvé une page
  qui répondait `1` là où `cargo run` affiche `51`. Un nom de symbole fixe prend en natif la place
  d'une fonction de la bibliothèque C : `#[no_mangle] pub extern "C" fn getpid() -> i32 { 4242 }`
  fait donner `4242` à `std::process::id()` sous `cargo run`, là où Rusterpret répondait avec le
  numéro de son processus, et `_init`, `_fini` ou `main` ne se lient même pas. Aucune liste de
  symboles ne décide, parce qu'une telle liste serait différente pour chaque plateforme et chaque
  bibliothèque C. Le compilateur est interrogé : le genre `GlobalAsm` d'une définition, l'indicateur
  des fonctions nues et le nom de symbole dans `codegen_fn_attrs`, et l'assembleur en ligne dans la
  MIR de chaque fonction ; les crates de la toolchain sont exclues. Un `asm!` que la page atteint
  est nommé avec sa ligne, comme auparavant. Tout cela était probablement ainsi depuis la 0.1.0 ; ce
  n'a pas été reproduit avec une version antérieure. Il en va de même pour une fonction ou un static
  marqués à la main avec `#[rustc_std_internal_symbol]`, comme `__rust_dealloc` seul, qui en natif
  arrête l'éditeur de liens sur un symbole en double et que l'interpréteur prenait pour une fonction
  de l'allocateur ; les fonctions que `#[global_allocator]` crée avec cette marque sont reconnues à
  leur expansion et restent permises.
- **Une bibliothèque native que la toolchain ne nomme pas est refusée.** Une bibliothèque que la
  page, une bibliothèque locale ou une crate de crates.io nomme avec `#[link(name = …)]` est chargée
  en natif, et le chargeur exécute ses initialiseurs avant `main`, ce que Rusterpret n'a jamais
  fait. Elle reçoit un 501 à la préparation de la page, qui nomme la bibliothèque et la crate, sauf
  si une crate de la toolchain nomme la même bibliothèque dans la même exécution
  (`native_libraries` du compilateur) ; la toolchain de cette version nomme sur Linux `gcc_s`,
  `util`, `rt`, `pthread`, `m`, `dl` et `c` (`rustc --print native-static-libs`), ce qui couvre les
  six que la crate `libc` y nomme. La crate `libc` elle-même a un script de build et est refusée
  pour cela depuis la 0.1.15.
  Seul est permis le genre qu'utilise la toolchain : aucun genre ou `dylib`, sur Apple aussi
  `framework` quand la toolchain nomme le même framework, et aucun modificateur.
  `kind = "static"`, `raw-dylib`, `link-arg` et tout modificateur, comme `+whole-archive` ou
  `+verbatim`, sont refusés avec le nom et le genre, aussi pour `c` : en natif `cargo run` s'arrête
  sur « could not find native static library `c` ».
- **Sous macOS, cette règle est plus stricte que le programme natif.** La toolchain de macOS ne
  nomme pas `util`, `pthread` et `dl`, qu'un Mac lie par sa bibliothèque système, si bien qu'une
  crate qui nomme l'une d'elles y reçoit un 501 ; `rt` n'existe pas du tout sur un Mac. Vu avec la
  bibliothèque standard de macOS interprétée sous Linux, pas sur un Mac.
- **Les avertissements d'une bibliothèque reprise.** Une bibliothèque compilée auparavant et reprise
  apporte ses avertissements à chaque préparation, dans `diagnostics` de la réponse et de `describe`
  et dans le journal du serveur, comme `cargo run` les montre à chaque fois. Jusqu'ici ils ne
  venaient qu'avec la compilation. Les limites de la 0.1.16 pour les diagnostics, 1,000 entrées et
  128 KiB de JSON, valent pour la page et ses bibliothèques ensemble, là où les 128 KiB valaient
  pour chaque compilation seule.

Ce qui répond 501, pas encore pris en charge : un workspace avec des membres, une bibliothèque
nommée par un chemin absolu, une bibliothèque atteinte par un lien à l'intérieur du dossier servi,
et une bibliothèque que ni le projet ni une autre bibliothèque locale n'utilise comme dépendance
normale.

### L'environnement que cargo donne à un paquet

Quand cargo compile un paquet, il définit des variables comme `CARGO_PKG_NAME`, `CARGO_PKG_VERSION`,
`CARGO_MANIFEST_DIR` et `CARGO_CRATE_NAME` (`fill_env` dans les sources du cargo épinglé), et les
variables de `[env]` de sa configuration. Jusqu'ici une page d'un projet ou une bibliothèque locale
qui en demandait une avec `option_env!` recevait `None`, et avec `env!` un diagnostic, là où
`cargo run` donne la valeur ; sous `cargo test` le serveur les héritait de cargo, si bien que les
tests ne le voyaient pas. Désormais l'analyse regarde après l'expansion des macros quelles variables
la page ou la bibliothèque a demandées, et une variable de cette liste, ou un nom que
`cargo config get env` donne pour la configuration en vigueur, reçoit un 501 qui la nomme. La liste
contient chaque variable que `cargo check -vv` montre pour une unité de bibliothèque, parmi elles le
chemin de recherche des bibliothèques dynamiques (`LD_LIBRARY_PATH` sur Linux, le nom de
`dylib_path_envvar` dans cargo), et `CARGO_MAKEFLAGS`, que définit le jobserver de cargo ; un test
lit les variables dans `cargo check -vv` et échoue sur chacune qui ne reçoit pas un 501. Jusqu'ici
ces deux-là répondaient avec la valeur du serveur. Une page sans `Cargo.toml` reçoit `None`, comme
avec `rustc` seul. Tant que l'interface pour les programmes est activée, les noms de `[env]` ne sont
pas demandés et une telle variable est absente, comme avec `rustc` seul : un 501 dirait à un
programme quels noms la configuration du développeur définit. Les serveurs des tests démarrent sans
aucune variable héritée de cargo. Cela vaut pour les pages depuis la 0.1.15.

### Les arguments de l'entrée pour le MCP Registry

Le propriétaire a ordonné le 2026-12-05 que Rusterpret soit inscrit au MCP Registry officiel, avec
les arguments qu'il a fixés. `server.json` donne maintenant trois arguments au programme : le mot
fixe `mcp`, le dossier comme argument positionnel avec la valeur par défaut `.`, c'est-à-dire le
dossier dans lequel le client démarre le serveur, et le port comme argument nommé `--port` avec la
valeur `0`. Jusqu'à la 0.1.16, le port était deux arguments positionnels.

- **Une option et sa valeur peuvent former un seul argument.** Le schéma du registre décrit un
  argument nommé comme `--flag={value}`, un client comme VS Code passe le nom et la valeur en deux
  arguments, et la documentation du registre écrit `--port 8080`. Rusterpret accepte donc les
  deux : chaque argument qui commence par `--` et contient un `=` est coupé au premier `=` en nom
  et valeur, de la même façon pour `serve`, `mcp` et `playground`. Jusqu'ici, `--port=0` se
  terminait par l'aide d'utilisation et le code de sortie 2. Une option sans valeur n'en prend
  pas : `--api=true` se termine toujours par l'aide d'utilisation.
- **Le test démarre le programme comme le dit l'entrée.** `registry_entry_and_plugin_stay_in_step`
  vérifie la forme des trois arguments et que l'entrée ne nomme aucun `runtimeHint`, et démarre le
  vrai programme deux fois avec la ligne de commande construite à partir de l'entrée : avec un
  dossier absolu et `--port` et `0` en deux arguments, et avec la valeur par défaut `.` dans le
  dossier du site et `--port=0` en un seul argument. Chaque fois, il demande à `about` le dossier
  et l'adresse, écrit une page et l'obtient. `an_option_and_its_value_may_be_one_argument` montre
  la coupure pour `--analysis-limit=30`, pour une valeur qui contient un `=`
  (`--host=first=second`), pour un dossier avec un `=` dans son nom, qui reste un seul argument, et
  pour `playground --sessions=1`.
- **Chaque partie du garde a été retirée une fois :** la version en haut de l'entrée et celle du
  paquet modifiées, la ligne `mcp-name:` modifiée dans un README, `--port` renommé dans l'entrée,
  la valeur par défaut du dossier supprimée, un `runtimeHint` ajouté, et la coupure retirée de
  l'analyseur, faite au dernier `=` ou faite pour chaque argument. Un test a échoué chaque fois
  (`research/2026-12-05-0.1.17/registry/mutations.txt`).
- **Vérifié, pas soumis.** `server.json` n'a aucune erreur face au schéma qu'il nomme, 2025-12-11,
  avec `jsonschema` 4.25.1, et `mcp-publisher validate` 1.8.21 du registre a répondu qu'il est
  valide (`research/2026-12-05-0.1.17/registry/validate.txt`). Pour la 0.1.17, rien n'a été soumis
  avant sa publication : une entrée décrit une version publiée. Le propriétaire a inscrit lui-même
  la 0.1.16, avec les arguments de cette version, le 2026-12-06.
- **Une règle pour chaque publication.** La `version` de `server.json` avance avec chaque
  publication, et après `cargo publish` viennent `mcp-publisher publish` et la vérification que le
  registre montre la nouvelle version. La procédure de publication de `CONTRIBUTING.md` contient
  maintenant cette étape.

### Pas encore pris en charge dans la 0.1.17

Tout ce qui est listé pour la 0.1.16 vaut toujours, sauf ce que cette version corrige. Trois choses
que cargo donne nativement à un paquet n'atteignent pas encore une page ni une bibliothèque locale,
et la version suivante prend les trois dans les propres appels du compilateur par cargo :

- **`[lints]` dans `Cargo.toml`.** Les niveaux ne sont pas appliqués : `dead_code = "deny"` donne
  une erreur en natif et ici une réponse.
- **Les rustflags d'une configuration et de l'environnement** sont omis en silence. Un `--cfg fast`
  dans les rustflags de `[build]` vaut en natif pour chaque unité et ici pour aucune, si bien que
  `cfg!(fast)` est faux, comme dans la 0.1.15.
- **L'environnement que cargo définit pour un paquet,** désormais répondu par 501 comme ci-dessus.

Une bibliothèque locale ne peut pas activer une fonctionnalité instable du compilateur avec
`#![feature]` : le compilateur répond `E0725`, comme pour une crate de crates.io, parce que les deux
sont compilées avec `-Zallow-features=`. Une page peut en activer une, comme en natif avec la
nightly épinglée.

La crate `libc` a un script de build et est refusée, et avec elle toute crate qui en dépend, ce
qui fait beaucoup. La 0.1.18 n'y change rien, parce que les scripts de build y restent fermés ; les
exécuter comme code natif déclaré relève de la série 0.4.x.

### Sécurité

Les refus de la 0.1.15 valent aussi pour les bibliothèques locales : un script de build, une macro
procédurale, une fonctionnalité instable de cargo que demande `cargo-features`, y compris dans le
`Cargo.toml` d'une bibliothèque locale, une fonctionnalité instable du compilateur activée avec
`#![feature]`, et toute source autre que crates.io et un chemin relatif sous le dossier servi. La
0.1.15 disait que cargo refuse tout `cargo-features` ; il ne refuse que les instables, et une qu'il
a stabilisée, comme `edition2024`, il l'accepte, comme en natif. Le chemin d'une bibliothèque est
résolu à travers ses liens et doit se trouver dans le dossier servi, et une bibliothèque vers
laquelle mène un lien à l'intérieur du dossier servi est refusée avant que cargo ne tourne. Tant que
l'interface pour les programmes est activée, une bibliothèque sous un nom commençant par un point
est refusée, le compilateur ne lit les fichiers d'une bibliothèque que là où l'interface parvient,
et un refus ne nomme aucun paquet d'une bibliothèque locale. Un paquet que `[patch]` ou `[replace]`
prend dans un dossier est refusé comme auparavant, même quand il se trouve dans le dossier servi :
une bibliothèque locale n'est qu'un paquet qu'un manifeste du projet nomme avec `path`.

### Tests

54 nouveaux tests :

- une option et sa valeur en un seul argument avec `=`, comme ci-dessus ;
- la réception du propriétaire : seul le corps de `Counter::next` change, trois fois, sous le même
  nom et la même signature, et chaque réponse est égale à `cargo run` ; la page reste intacte et
  cargo s'exécute une fois ;
- la même chose par l'API HTTP, MCP sur HTTP et MCP sur l'entrée standard, avec `write` de la
  bibliothèque et `run` ;
- un fichier d'une bibliothèque dont le contenu a changé et dont l'heure a reculé à l'an 2000 ;
- deux bibliothèques par le serveur et par `cargo run` : édition 2021 avec les features `loud` et
  `quiet` et `strsim` de crates.io, édition 2024, la feature activée et désactivée, un dépassement,
  une panique et la valeur temporaire d'un `if let` que les deux éditions libèrent à des moments
  différents (`213` et `123`), dix entrées chacune ;
- les arguments de chaque bibliothèque et les réglages de la page face à `cargo check -v`, comme
  ci-dessus ;
- une bibliothèque qu'une autre bibliothèque locale utilise avec une feature et avec `strsim`,
  modifiée trois fois seule, face à `cargo run`, et une page qui nomme la bibliothèque intérieure
  sans la déclarer, ce qui échoue avec `E0433` comme en natif ;
- un module d'une bibliothèque qui manque à la première requête et qui est écrit plus tard ;
- une bibliothèque extérieure dont le diagnostic nomme une fonction qui manque à l'intérieure, puis
  l'intérieure seule corrigée, face à `cargo run` ;
- une bibliothèque compilée avant qu'une configuration ne définisse un nom de `[env]` qu'elle
  demande, qui est compilée de nouveau et répond 501 ;
- un workspace avec des membres et un sans paquet, avec et sans l'interface ;
- une bibliothèque locale qui est une macro procédurale, dont le contrôle montre que `cargo check`
  l'exécute, et une dont le manifeste demande des `cargo-features` ;
- tant que l'interface est activée, une bibliothèque sous un nom commençant par un point et une
  derrière un lien qui sort du dossier servi ;
- une bibliothèque qui inclut un fichier commençant par un point : sans l'interface elle répond
  comme `cargo run`, avec l'interface le fichier n'est pas montré au compilateur et la réponse n'en
  contient rien ;
- une bibliothèque nommée par un chemin absolu ;
- une bibliothèque qui active `#![feature(rustc_attrs)]`, ce que `-Zallow-features=` refuse ;
- une page sous `#![deny(unused_crate_dependencies)]` et une bibliothèque sous `#![forbid(...)]` du
  même lint, chacune avec une dépendance qu'elle n'utilise pas, face à `cargo run`, sans diagnostic
  dans la réponse et sans avertissement dans le journal ;
- le dossier des bibliothèques d'un processus d'analyse que le serveur a arrêté à la limite d'une
  analyse pendant qu'une barrière retenue le bloquait ;
- une bibliothèque qui ajoute un module, le retire puis le remet avec un autre corps, le cas de la
  vérification indépendante, puis la même chose avec `#[path]`, avec `include_str!`, avec un
  fichier de module qui manque d'abord, et dans une bibliothèque intérieure sous une extérieure,
  chaque étape face à `cargo run` ;
- des modifications aléatoires des trois modules d'une bibliothèque (un corps, un module ajouté ou
  retiré, un fichier supprimé ou écrit, un état antérieur de nouveau), avec une graine fixe dans
  `quick` et une nouvelle dans `full`, chaque étape face à `cargo run` ;
- six modifications d'une bibliothèque, après lesquelles le processus d'analyse garde autant de
  fonctions de bibliothèque qu'après la deuxième préparation ;
- `mod a;` avec `a.rs` et `a/mod.rs`, puis `a/mod.rs` supprimé, dans une bibliothèque et à côté
  d'une page ;
- un `build.rs` écrit plus tard dans une bibliothèque et dans le paquet de la page, dont le fichier
  marqueur reste absent, et le contrôle que `cargo check` l'exécute ;
- une bibliothèque atteinte par un lien à l'intérieur du dossier servi, avec et sans l'interface ;
- `cargo-features = ["edition2024"]`, que cargo accepte ;
- `env!` et `option_env!` pour des variables de cargo dans une page et dans une bibliothèque, avec
  et sans l'interface, et une page sans `Cargo.toml` qui n'en voit aucune ;
- les limites connues de cette version : `[lints]` avec `dead_code = "deny"` et `--cfg fast` des
  rustflags de `[build]`, chacun en vigueur en natif et pas ici ;
- une page sous `overflow-checks = false` et une sous `debug-assertions = false` dans le profil, et
  deux sous un profil avec `opt-level`, où cargo laisse un réglage à la valeur par défaut du niveau
  et où la page le reçoit en toutes lettres, face à `cargo run` ; les deux bibliothèques du test
  ci-dessus tournent une fois de plus sous `opt-level = 2` sans vérifications de dépassement ;
- `panic = "abort"` dans le profil d'un projet avec une page seule et d'un projet avec une
  bibliothèque locale ;
- un nom de `[env]` de la configuration du dossier de cargo demandé par une page et par une
  bibliothèque : 501 sans l'interface, absent avec elle ;
- une page dont le paquet nomme sa bibliothèque un `cdylib`, qui s'exécute avec les features de
  cette unité, et le même paquet comme macro procédurale, qui est refusé ;
- tant que l'interface est activée, `env!` et `option_env!` pour un nom que `[env]` définit et pour
  un nom que rien ne définit, dans une page et dans une bibliothèque : le statut, le corps et les
  diagnostics sont identiques octet pour octet, au nom près ;
- deux pages dans deux processus d'analyse, retenues ensemble à la barrière, et deux modifications
  de leur bibliothèque, après chacune desquelles les deux répondent de nouveau ;
- une fonction générique, une méthode générique, un const, deux statics et un type avec `Drop` d'une
  bibliothèque, chacun modifié seul puis remis, face à `cargo run` ;
- une cible de bibliothèque du paquet de la page qu'un chemin avec `..` place hors de son dossier,
  ce qui répond 501 et n'écrit rien au-dehors ;
- un allocateur global qui compte, dans une bibliothèque locale et dans une crate de test de la
  source de répertoire, contre `cargo run`, et deux allocateurs globaux dans le programme, de la
  page et d'une bibliothèque et d'une bibliothèque et d'une crate de crates.io, et un
  `#[alloc_error_handler]` dans une page, dont chacun donne l'erreur du compilateur, comme en natif
  ;
- chaque variable que `cargo check -vv` montre pour une unité de bibliothèque, et `CARGO_MAKEFLAGS`,
  que demande chaque fois une page et qui reçoivent un 501 ;
- cinq compilations d'une bibliothèque, dont une avec une erreur, après lesquelles son dossier
  contient une bibliothèque et un fichier de dépendances ;
- un dossier `part.rs` à côté de `part/mod.rs` dans une bibliothèque et à côté d'une page, contre un
  compilateur fraîchement démarré, et le dossier supprimé de nouveau ;
- une bibliothèque avec un avertissement et trois changements de la seule page, chacun contre
  `cargo run`, avec la même entrée dans `run` et `describe` et l'avertissement dans le journal à
  chaque fois, et de même avec une bibliothèque intérieure avec un avertissement sous une extérieure
  sans ;
- 400 avertissements d'une bibliothèque et 400 de la page, qui se partagent l'espace de 128 KiB ;
- une fonction dans `.init_array` de la page, dans `.preinit_array` d'une bibliothèque locale, dans
  `.init_array.00200` d'une crate de test de la source de répertoire et dans `.fini_array` de la
  page, dont chacune s'exécute en natif et est refusée ici, et un static dans `.data.mine` et un
  dans `.ctors`, qui répondent comme `cargo run` ;
- un `global_asm!` qui place une fonction dans `.init_array`, une fonction nue qui fait de même avec
  `naked_asm!` et un `asm!` dans une fonction que personne n'appelle, chacun dans la page et dans
  une bibliothèque locale, les deux premiers aussi dans des crates de test de la source de
  répertoire, un `global_asm!` avec une section vide dans la page, et `getpid` sous `#[no_mangle]`
  dans la page, dans une bibliothèque locale et dans une crate de test, chacun contre `cargo run`,
  et `_init` sous `#[no_mangle]` et sous `#[export_name]` dans une page, qui ne se lient pas en
  natif ; tous reçoivent un 501 ;
- `#[link(name = "z")]` dans la page et dans une bibliothèque locale, qui reçoivent un 501, et une
  crate de test de la source de répertoire qui nomme les six bibliothèques de `libc` sur Linux et
  répond comme `cargo run` ;
- `c` du genre `static`, avec et sans `+whole-archive`, et `c` avec `+verbatim` dans une page, et
  `m` du genre `static` dans une bibliothèque locale, chacun refusé, et `c` comme `dylib` et sans
  genre, qui répondent comme `cargo run` ;
- `__rust_dealloc` seul sous `#[rustc_std_internal_symbol]` dans une page, un symbole en double en
  natif et refusé ici ;
- un nom de symbole fixe qui apparaît dans une bibliothèque locale, reste après un changement de la
  page et disparaît de nouveau, et un dans une crate de crates.io sur trois changements de la page,
  que la vérification gardée de cette crate retrouve à chaque fois ;
- une page qui écrit elle-même `__rust_alloc` de la bibliothèque standard sous
  `#[rustc_std_internal_symbol]`, qui ne se lie pas en natif et reçoit un 501 ;
- tant que l'interface est activée, une bibliothèque qui inclut un fichier d'une crate de crates.io
  par son chemin, après quoi la configuration prend cette crate dans une copie de la source de
  répertoire : le premier dossier n'est plus un dossier dont les sources peuvent être montrées,
  tandis que les arguments de la bibliothèque restent les mêmes, si bien que la bibliothèque n'est
  compilée de nouveau qu'à cause de cette comparaison et que le fichier ne lui est pas montré ;
- une bibliothèque extérieure au-dessus d'une intérieure dont le nom reste le même à chaque
  compilation, grâce à un interrupteur des tests, avec trois changements de l'intérieure, contre
  `cargo run` ;
- les treize pages de la revue delta (tableaux et tranches, pointeurs de fonction et pointeurs
  bruts, `dyn`, closures, constantes, statics, une valeur locale au thread, `#[track_caller]`,
  `Drop`, `Clone`, une crate de crates.io, un enum) sur les états d'une bibliothèque dont les types
  changent de taille et de disposition, chaque page contre `cargo run`, une fois avec un nouveau nom
  à chaque compilation et une fois avec un nom fixe : six états dans `quick`, les onze dans `full`.

Modifié : les deux tests d'une dépendance de chemin à l'intérieur du dossier servi rencontrent
désormais le refus du script de build de leur bibliothèque, qu'ils nomment ; le test de `[patch]`
depuis un dossier attend le nouveau message. Sans sa protection, le test de la dépendance inutilisée
échoue (la réponse est 500), le test du processus d'analyse arrêté échoue (le dossier reste), et les
tests des constats A et B échouent sur la 0.1.16, qui refuse la bibliothèque. La comparaison avec
`cargo check -v` a trouvé les deux réglages de cargo pour les dépendances inutilisées. Les
corrections faites après la vérification indépendante ont chacune été omises dans un build à part,
et le test de chacune a échoué : dix protections dans
`research/2026-12-05-local-library/results/mutations-delta.txt`, et les deux du nouveau nom dans
`mutations-f1.txt` à côté. Là, l'ancienne façon de nommer ne change à elle seule aucune réponse,
parce que rien d'une bibliothèque n'est gardé ; sans les deux protections les cinq tests échouent,
dont quatre tests de réponses, et le compte des fonctions gardées échoue quand seule la seconde
manque. Les corrections de la revue delta ont été omises de la même façon, chacune dans une
construction à elle : `research/2026-12-05-local-library/results/mutations-delta2.txt`.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py` le 2026-12-05 de 21:27 à
22:11, sur le commit `14eee82`, avec une charge de 0.12 à 1.96, après le redémarrage de la machine à
05:31 ce jour-là ; chaque attente d'une machine calme a atteint son seuil. Le benchmark, les
premiers démarrages et les phases `pause` et `pages` ont tourné en alternance contre `rusterpret`
0.1.16 tel qu'installé depuis crates.io, et les phases `interface` et `crates` ont ensuite tourné en
alternance contre lui. Après la mesure, le commit `1ab95cf` a changé la façon dont la ligne de
commande est lue, une fois au démarrage du programme ; aucune phase n'a été répétée pour cela. Les
chiffres sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode, et la sortie brute est dans
`research/2026-12-05-0.1.17/measurement/`.

- **Les pages répondent comme dans la 0.1.16.** Chaque ligne du benchmark sauf deux a recoupé la
  plage de la 0.1.16 : la réponse avec un diagnostic se situait juste en dessous, de 10.29 à 10.35
  ms contre 10.36 à 10.56 ms, et la comparaison native du processus de test juste au-dessus. Cinq
  des onze programmes de test ont répondu en dessous de la plage de la 0.1.16 comme pages préparées,
  et les six autres l'ont recoupée.
- **La première requête après une modification d'une petite page prend de 0.1 à 0.2 ms de plus,** de
  6.805 à 7.335 ms contre 6.650 à 7.231 ms sur les quatre voies de l'interface, avec les deux
  programmes en alternance : chaque préparation vérifie désormais la page à la recherche de ce que
  l'interpréteur n'exécuterait pas comme le fait le programme natif. Une page de 196 lignes a
  recoupé la plage de la 0.1.16 par chaque voie.
- **Un démarrage sur un projet avec `strsim` et une modification de son `Cargo.toml` prennent
  environ 10 ms de plus,** de 3 à 4 pour cent : de 273.82 à 285.10 ms contre 267.21 à 272.82 ms pour
  un démarrage suivant, et de 273.18 à 276.23 ms contre 263.63 à 264.40 ms pour une modification de
  `Cargo.toml`, avec trois programmes en alternance le 2026-12-06 à 04:21. Un serveur sans
  l'interface demande désormais à cargo la table `env` de sa configuration, un processus de cargo de
  plus à chaque préparation des dépendances. Une construction du même code sans cet appel a pris de
  263.32 à 271.56 ms et de 262.06 à 265.42 ms (`measurement/crates-three-04-21/`). L'appel reste
  dans la 0.1.17, parce que sans lui une page qui demande un nom de `[env]` recevrait une autre
  valeur qu'avec `cargo run` ; une modification de la page ne le paie pas.
- **Une installation neuve sous Linux** a pris de 45.8 à 48.2 secondes d'installation unique, contre
  46.0 à 48.4 secondes pour la 0.1.16, dont le téléchargement de la toolchain de 19.4 à 21.0 s ; le
  premier démarrage a pris de 14.4 à 14.6 s. C'est la troisième passe de cette phase, le 2026-12-06
  de 04:12 à 04:16 : la première a rencontré un téléchargement lent et avait son dossier des
  résultats dans le checkout, où la toolchain est sortie plus grande de 24.7 MB, et la deuxième a
  tourné à côté de la compilation d'un autre projet avec une charge allant jusqu'à 7.46.
  `measure.py` s'arrête désormais quand son dossier des résultats se trouve dans le checkout.
- **Le programme est plus grand de 201,040 octets,** 2,146,264 octets contre 1,945,224 octets de la
  0.1.16 telle qu'installée, 10.3 pour cent ; la construction qui a été mesurée, avant le dernier
  changement du code, faisait 2,141,872 octets.

La bibliothèque locale, que la 0.1.16 ne sert pas, a été mesurée à part. Sur la machine Linux (AMD
Ryzen 9 3950X, 16 cœurs, 32 threads, 60 GiB de mémoire) le 2026-12-05 de 21:14 à 21:16 avec une
charge de 0.7 à 1.2, constructions release, 40 requêtes de chaque sorte, l'une après l'autre, chaque
changement écrit juste avant sa requête, avec `research/2026-12-05-local-library/probe.py`. Le code
de la 0.1.17 tel que mesuré est placé à côté de `e8ab26d`, la même version avant les refus de
l'assembleur, des noms de symbole fixes, des bibliothèques natives et des marques de la bibliothèque
standard (`results/*-0.1.17.txt` et `results/*-e8ab26d.txt`) :

| Du changement à la réponse | 0.1.17 médiane | p95 | `e8ab26d` médiane | p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, requête inchangée | 0.5 ms | 0.7 ms | 0.4 ms | 0.6 ms |
| `project/`, changement d'une fonction de la bibliothèque | 16.3 ms | 18.3 ms | 16.4 ms | 20.2 ms |
| `project/`, changement de la page | 10.0 ms | 10.3 ms | 9.8 ms | 10.3 ms |
| `project/`, changement de `Cargo.toml`, avec cargo | 202.0 ms | 210.6 ms | 202.2 ms | 208.0 ms |
| une bibliothèque de 400 fonctions, la page en appelle 200 : changement d'une fonction | 100.6 ms | 112.5 ms | 100.1 ms | 111.1 ms |
| la même, changement de la page | 18.5 ms | 19.2 ms | 18.5 ms | 19.6 ms |
| une page avec `pxfm` 0.1.30 (3,715 KiB de Rust), changement de la page | 9.0 ms | 12.7 ms | 8.9 ms | 9.9 ms |
| une page avec `linux-raw-sys` 0.12.1 (16,495 KiB), changement de la page | 8.4 ms | 9.3 ms | 9.1 ms | 9.9 ms |

- **Ce qui a changé depuis la mesure d'avant F1.** Mesuré sur `9c837b1`, un changement de la
  bibliothèque prenait 12.5 ms et un changement de la page 5.2 ms. Ils prennent maintenant environ
  16 et 10 ms, parce que depuis la correction de F1 rien d'une bibliothèque locale n'est gardé :
  chaque préparation retraduit ce que la page utilise de la bibliothèque, même quand seule la page a
  changé. Avec une bibliothèque de 400 fonctions dont la page en appelle 200, cela fait environ
  100 ms pour un changement de la bibliothèque et 18.5 ms pour un changement de la page. `e8ab26d`
  donne déjà ces chiffres, donc les vérifications ajoutées ensuite ne coûtent rien de mesurable.
- **La vérification de chaque crate est gardée par crate.** La première version des vérifications
  demandait à chaque préparation la MIR de chaque fonction de chaque crate hors de la toolchain : un
  changement de la page avec `pxfm` prenait 39.6 ms au lieu de 9.0 ms, et avec `linux-raw-sys` 18.0
  ms au lieu de 8.9 ms (`results/check-without-cache.txt`). Depuis, le processus d'analyse garde le
  résultat de chaque crate sous son hash de crate et ne revérifie une crate que quand le hash
  change, ce que fait une bibliothèque locale à chaque compilation ; la page est vérifiée à chaque
  fois. `pxfm` et `linux-raw-sys` sont les plus grandes crates du cache local de cargo sans script
  de build et sans dépendances.
- **La première requête après un démarrage paie cette vérification une fois.** Avec `pxfm`, elle a
  pris 315.8 et 317.3 ms contre 276.9 et 277.4 ms avant les vérifications, la médiane de 15
  démarrages en deux tours, et avec `linux-raw-sys` 265.7 et 265.9 ms contre 260.6 et 260.0 ms
  (`results/start-*.txt`).
- **Mémoire** sur 1,000 changements d'une fonction de la bibliothèque de 400 fonctions, sur la même
  construction (`results/memory.txt`) : le serveur est passé de 33,780 à 34,756 KiB, le processus
  d'analyse de 105,348 KiB à 133,768 KiB après 100 changements et à 135,212 KiB après 1,000. Il
  croît d'environ 28 MB dans les 100 premiers changements et à peine ensuite ; la cause de cette
  hausse n'a pas été examinée. Les fonctions de bibliothèque que garde le processus d'analyse sont
  restées à 980, et aucune réponse n'était fausse. Le même scénario sur 100 changements, exécuté
  l'un après l'autre avec la construction release de `e8ab26d`, l'état d'avant les vérifications de
  la revue delta, et avec la 0.1.17 (`results/memory-e8ab26d.txt`, `results/memory-0.1.17.txt`,
  charge de 0.4 à 1.1) : le processus d'analyse est passé de 104,264 à 135,296 KiB avec `e8ab26d`
  et de 98,492 à 134,236 KiB avec la 0.1.17. La hausse existait avant les vérifications et leur
  cache, et la 0.1.17 ne la change pas.

### Vérification de la 0.1.17

- 224 tests dans `tests/acceptance.rs`, tous sous Linux, et 2 qui y sont ignorés et que lance
  `measure.py` : le benchmark et l'exécution d'endurance. 54 des 224 sont nouveaux.
- `uv run --no-project testctl.py full` est passé sur une copie isolée du commit `b5f6c3d`, avec
  `RUSTERPRET_REFERENCE` défini et le dossier de cache de la copie vidé auparavant, si bien que
  chaque test a rencontré un premier démarrage. Exécuté : format et lint du programme, du paquet de
  fuzzing et du paquet de l'invité, les 224 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (222 passés, 2 laissés de côté, chacun avec sa raison), le test de la
  page dans Node (40 vérifications), la vérification avec le client TypeScript officiel pour MCP (33
  vérifications par transport), l'exécution aléatoire profonde avec la nouvelle graine 1797364875 et
  20,000 tours, dans laquelle les treize pages de la revue delta ont tourné dans onze états, trois
  minutes de fuzzing pour chacune des quatre cibles (rien trouvé dans ce budget) et `cargo package`.
  Repris d'une exécution antérieure : rien. Sauté : Miri et Loom, parce que le script n'a trouvé
  aucun `unsafe`, aucun atomique et aucun `UnsafeCell` dans `src/`. Incomplet : rien. Aucune
  planification n'est configurée, et l'exécution le dit. Elle a tourné le 2026-12-15, après la
  fusion de `main` avec l'enregistrement du playground du propriétaire ; une exécution sur `30823ad`
  était passée le 2026-12-06. Depuis `b5f6c3d`, seuls les changelogs et le rapport de `research/`
  ont changé.
- Une première exécution de `full`, sur `9e20259`, a échoué dans le domaine de la bibliothèque
  standard de macOS : trois des nouveaux tests ne valaient que pour Linux. Deux y exécutent
  désormais un pendant pour macOS, un static dans `__DATA,__mod_init_func` ou
  `__DATA,__mod_term_func`, qui est refusé, et la bibliothèque `rt`, que la toolchain de macOS ne
  nomme pas ; le troisième compare avec `cargo check -v` pour la cible et y est laissé de côté avec
  sa raison. Avec la règle pour les sections de macOS retirée du programme, le premier d'entre eux
  échoue. Tous les autres domaines de cette exécution sont passés.
- Une revue indépendante a lu les candidats de la bibliothèque locale en plusieurs tours, avec ses
  propres cas et sans changer le code, et le fil coordinateur a lu ensuite chaque correction ; ce
  qu'ils ont trouvé est nommé dans les sections ci-dessus, chaque chose avec son test. Les treize
  pages de la revue delta sont gardées comme tests dans `tests/lab/`.
- Chaque protection que nomment « Tests » et la section de l'entrée pour le MCP Registry a été
  retirée une fois à la main, et un test a échoué à chaque fois (`mutations-*.txt` dans
  `research/2026-12-05-local-library/results/`, et `research/2026-12-05-0.1.17/registry/`).
- La mesure a tourné comme décrit ci-dessus ; toutes ses exécutions sont dans
  `research/2026-12-05-0.1.17/measurement/` et `research/2026-12-05-local-library/results/`.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a tourné le 2026-12-06
  avec le programme du commit `e222cae`, dont le code est le code final, et a donné le résultat que
  nomme le tableau (`research/2026-12-05-0.1.17/readme/`). Hormis les champs `libraries` et `page`
  que `describe` porte désormais, les réponses des pages, des formulaires, de l'interface et du
  playground sont égales à celles de la 0.1.16.
- Le fil coordinateur a démarré à la main par MCP la construction release du code final le
  2026-12-06, avec la ligne de commande de l'entrée dans les deux écritures et ses propres ports à
  la place de `0` : `mcp <folder> --port <port>`, et `mcp . --port=<port>` dans le dossier du site.
  Chaque fois, le serveur a nommé la 0.1.17, `about` a nommé le dossier, `write` a créé une page et
  `GET /?x=21` a répondu 200 avec `42` ; `mcp . --api=true` s'est terminé par l'aide d'utilisation
  et le code de sortie 2.
- Pas exécuté : quoi que ce soit sur un Mac, dont la recette de la première crate externe là-bas,
  que l'ordre du 2026-12-05 place en premier ; un client sous Linux ; le plugin installé depuis
  GitHub.
- Le propriétaire a écrit le 2026-12-15 qu'aucune version n'attend plus son autorisation. La 0.1.17
  l'attendait depuis le 2026-12-05 et a été publiée ce jour-là ; l'entrée dans le MCP Registry suit
  la publication.

### Publication de la 0.1.17

Publié le 2026-12-15 : le commit `58c0f9d` avec l'étiquette `v0.1.17` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.17 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux (`research/2026-12-05-0.1.17/publication/`) :

- L'installateur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.17 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 13.4 secondes, la compilation 12.5 secondes. Le premier démarrage de la commande installée a pris 15.3 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le remplacement de `6 * 7` par `6 * 8`. La commande installée fait 2,146,520 octets, 256 de plus que la compilation dans le checkout. Cela n'a pas été examiné.
- Une bibliothèque locale, avec la commande installée : une copie de `research/2026-12-05-local-library/project/` du clone neuf ci-dessous. `rusterpret serve` a préparé les dépendances en 214 ms avant d'afficher son adresse et a répondu `1` ; après que `self.start + 1` est devenu `self.start + 2` dans `mylib/src/lib.rs`, la page restant intacte et sans redémarrage, il a répondu `2`. `cargo run` du même projet a affiché `2`, et `1` avec la bibliothèque comme avant.
- La ligne de commande de l'entrée pour le MCP Registry, avec la commande installée : `rusterpret mcp . --port=0` dans ce projet, interrogé par son entrée standard, a nommé la version 0.1.17, et `about` a nommé le dossier et une adresse avec un port choisi par le système. `run` de `/` a répondu 200 avec `1` ; après `write` de `mylib/src/lib.rs` avec `self.start + 2`, `run` a répondu 200 avec `2`, `describe` a nommé les dépendances `ready` avec la bibliothèque `mylib`, et un `GET` à l'adresse de `about` a répondu `2`. `rusterpret serve` avec `--api=true` s'est terminé par l'aide d'utilisation et le code de sortie 2.
- Une page avec un static dans `.init_array`, servie par la commande installée : 501 avec "a function the loader runs before main (`.init_array`), placed there by the static `START` of the page".
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.16, l'a remplacé par la 0.1.17 en 15.1 secondes, la compilation 14.1 secondes. Le premier démarrage suivant a de nouveau préparé la bibliothèque standard et affiché son adresse après 23.0 secondes, alors que la machine était sous une charge allant jusqu'à 18, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.16 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande ainsi installée fait 2,146,520 octets, autant que celle installée dans un répertoire vide.
- Sur une machine sans Rust, simulée avec un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.17. 58.4 secondes au total, 12.6 secondes pour la compilation. L'installateur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 14.7 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 2,150,344 octets, 3,824 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné non plus.
- Un clone neuf du dépôt, à `58c0f9d` avec l'étiquette `v0.1.17` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 224 réussis et 2 ignorés, en 102.9 secondes. Il a tourné une fois.
- Le README que crates.io a rendu pour la 0.1.17 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois, suivi de `<`.

En dehors du stockage propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

### Erreurs de la 0.1.17 et leurs enseignements

- **Une marque faite de ce qui a été lu la fois précédente est une prédiction.** Le premier candidat
  nommait une bibliothèque d'après ses arguments, son premier fichier et les fichiers qu'elle avait
  lus lors de la compilation précédente. La vérification indépendante a ajouté un module, l'a retiré
  puis l'a remis avec un autre corps : la troisième compilation n'avait pas lu le module, donc la
  quatrième a reçu le nom de la deuxième, et la page a répondu `10` là où `cargo run` donne `20`.
  Règle : un nom qui doit représenter un contenu ne se déduit jamais d'une supposition sur ce qui
  sera lu ; il est nouveau à chaque compilation, et ce qui a été lu décide seulement s'il faut
  compiler.
- **Un nom pris pour une identité.** Les traductions qu'un processus d'analyse garde sont trouvées
  par nom de symbole, et le nom de symbole d'un paquet de chemin ne change pas avec son contenu. Une
  bibliothèque de crates.io ne pouvait pas le montrer, parce qu'une autre version change son nom.
  Règle : ce qu'un cache trouve par nom doit avoir un nom qui change avec ce qu'il contient.
- **Un réglage compté dans le format qui n'était pas que du format.** La première comparaison avec
  `cargo check -v` laissait `--force-warn=unused_crate_dependencies` de côté comme partie du format
  des messages. La vérification indépendante a demandé un test avec
  `#![deny(unused_crate_dependencies)]`, et il a échoué : le réglage décide si une crate compile, et
  il le faisait pour les pages depuis la 0.1.15. Règle : ce que cargo passe au compilateur peut
  changer le comportement aussi là où cela ressemble à un format de la sortie, donc un réglage ne
  reste hors d'une comparaison que si un test montre que l'omettre ne change rien d'observable.
- **« Pris dans un dossier » n'est pas « nommé avec `path` ».** La première version prenait pour
  bibliothèque locale tout paquet sans source dans `cargo metadata`, y compris un que `[patch]` prend
  dans un dossier, et le test de `[patch]` répondait avec le code patché. Règle : ce que le projet
  déclare décide, non ce qui manque aux métadonnées.
- **Une question sur le programme posée à la page.** La question de savoir si le programme a un
  allocateur à lui était posée aux seules fonctions de la page, si bien que l'allocateur d'une
  bibliothèque était omis en silence. Règle : une propriété du programme entier se demande à chaque
  crate du programme, comme le compilateur la demande.
- **Ce qu'une étape donne, elle le donne aussi quand son résultat est repris.** Une bibliothèque
  reprise rendait son fichier et ses sources, mais pas ses avertissements, si bien que ce qu'un
  programme apprenait de son code dépendait de la recompilation ou non d'une bibliothèque. Règle :
  un résultat repris apporte tout ce que la première compilation apportait, ses messages aussi.
- **Personne n'a demandé ce qui s'exécute avant `main`.** Depuis la 0.1.0 une page s'exécute à
  partir de son point d'entrée, et personne n'a demandé ce qu'un programme natif exécute avant
  `main` ou après. Un static dans `.init_array` donnait une réponse fausse en silence, dans une page
  comme dans une bibliothèque. Règle : tout ce qu'un programme natif fait hors des fonctions
  appelées fait partie des questions devant un nouveau genre de code, le chargeur comme
  l'allocateur.
- **Un chemin a été fermé, la question n'a pas reçu de réponse.** Pour la fonction dans
  `.init_array`, le seul chemin connu pour exécuter du code avant `main`, un static, a été refusé,
  et la question de savoir ce qui peut encore y placer du code est restée sans réponse : la revue
  delta a trouvé `global_asm!`, les fonctions nues et les noms de symbole fixes en moins d'une
  heure. Règle : quand on trouve un genre de différence silencieuse, on énumère depuis les sources
  tous les chemins qui y mènent avant de fermer le premier.
- **Une sonde après un `cd` échoué tourne dans le dossier partagé.** Trois fois une sonde a tourné
  dans le dossier que partagent les threads au lieu du sien : une page du thread de revue, le
  fichier qu'écrit `rustc -Zls` quand il plante, et un `cargo run` qui y a construit le projet.
  Chaque fois un `cd` devant avait échoué, et le shell lance chaque commande dans le dossier
  partagé. Règle : une sonde nomme chaque chemin de façon absolue et donne `--manifest-path` à
  cargo, jamais un `cd` devant.
- **Le dossier des résultats se trouvait dans le checkout.** `CONTRIBUTING.md` dit que les résultats
  de `measure.py` vont en dehors ; la passe de la 0.1.17 les a écrits directement dans `research/`.
  L'installation neuve y est sortie avec deux composants de plus, 24.7 MB, et les phases `install`
  et `crates` ont tourné de nouveau. Règle : `measure.py` s'arrête quand son dossier des résultats
  se trouve dans le checkout, et la sortie brute est copiée ensuite dans `research/`.
- **Un nouveau test n'avait jamais tourné pour macOS avant `full`.** `quick` exécute les tests pour
  Linux seulement, si bien que trois tests qui nomment une section d'ELF, les bibliothèques de Linux
  ou un contrôle natif n'ont rencontré la bibliothèque standard de macOS que dans l'exécution de
  `full` sur le candidat, et la règle pour les sections de macOS n'avait aucun test. Règle : un test
  qui nomme quelque chose de la plateforme, une section, une bibliothèque native ou un contrôle
  natif, tourne une fois avec `RUSTERPRET_TARGET=aarch64-apple-darwin` au moment où il est écrit.
- **Une protection a caché la perte d'une autre.** Avec le nouveau nom à chaque compilation, tous
  les tests sont restés verts quand la règle pour les arguments de type dans ce que garde un
  processus d'analyse a été retirée ; ce n'est qu'avec un nom fixe que 17 des 143 comparaisons de la
  revue delta ont échoué. Règle : chaque couche d'une défense reçoit un test qui l'exécute seule.

## 0.1.16 (2026-12-05)

La 0.1.16 donne à un agent trois choses dont il a besoin pour piloter Rusterpret par l'interface, la
première priorité que le propriétaire a fixée le 2026-12-04. Les avertissements et les diagnostics du
compilateur arrivent sous forme de données, chacun avec son fichier, sa ligne, sa colonne, son niveau,
son code et son texte, et avec la version préparée de la page à laquelle il appartient. Les types
qu'un paramètre d'une page peut avoir sont dits avant la première page, dans les instructions du
serveur MCP, dans le prompt `new-page` et dans les descriptions de `describe` et `run`. Et un lien
qu'une page crée ne contient pas `..` dans sa cible, si bien qu'aucun déplacement ne le fait sortir
du dossier servi, ce qui ferme le cas S3 de la revue de la 0.1.15. Une revue indépendante du premier
candidat a trouvé quatre autres choses, corrigées ici : un lien physique qu'une page créait d'un lien
pouvait contenir `..`, la règle des paramètres promettait des entiers de 128 bits que le point
d'entrée refusait, le compilateur écrivait un fichier pour un type long dans son dossier de travail,
dans la 0.1.15 aussi, et les données avaient une limite en nombre mais aucune en taille. La 0.1.16 a
été développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), à partir de la
0.1.15.

### Avertissements et diagnostics sous forme de données

Jusqu'à la 0.1.15, les avertissements d'une page que le compilateur acceptait allaient sur la sortie
d'erreur standard du serveur et n'atteignaient aucune réponse, et le diagnostic d'une page qui ne
compilait pas était un texte. Désormais `run`, `get` et `evaluate` portent un membre `diagnostics` à
côté de `body`, et `describe` le porte aussi, par l'API HTTP, par MCP sur HTTP et par MCP sur
l'entrée standard de la même façon :

```json
{"version":1,"items":[{"level":"warning","code":"unused_variables","message":"unused variable: `unused`","file":"index.rs","line":2,"column":9,"end_line":2,"end_column":15,"notes":[{"level":"note","message":"`#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default"},{"level":"help","message":"if this is intentional, prefix it with an underscore"}]}],"truncated":false,"omitted":0}
```

- **Ce que contient une entrée :** le niveau (`error` ou `warning`), le code (le lint, comme
  `unused_variables`, ou le code de l'erreur, comme `E0308`), le message, l'endroit du premier
  intervalle principal avec ligne et colonne comptées à partir de 1 comme les compte
  `rustc --error-format=json`, et les notes et l'aide du compilateur sous forme de texte. Aucun champ
  ne contient une ligne de source.
- **Quelle version :** `version` est le compteur que portent `X-Rusterpret-Version` et la `version`
  de `describe`. Une requête qui trouve la page préparée, ou qui attend une préparation qu'une autre
  requête a commencée, reçoit les mêmes entrées sans seconde analyse. `evaluate` n'a pas d'état
  préparé, ses entrées viennent donc sans version.
- **Combien :** au plus 1,000, avec au plus 128 KiB en tout tels qu'ils sont écrits en JSON, comptés
  avec l'encodeur qui écrit la réponse, et chaque message et chaque note au plus 4,096 octets de
  JSON, coupés à un caractère avec le nombre d'octets laissés de côté à la fin. Puis `truncated`, et
  `omitted` compte les entrées laissées de côté. Une page avec 10,000 avertissements répond avec les
  premiers en moins de 1 MB ; une page avec 1,000 avertissements de 100,000 caractères chacun, que la
  revue a écrite et qui donnait 100 MB en une seule réponse du premier candidat, répond avec 127,879
  octets. Avec `"`, `\`, un caractère de contrôle ou `é` à la place des lettres, que JSON écrit plus
  longs, une réponse de l'API HTTP a pris au plus 259,050 octets et une de MCP sur HTTP, qui écrit le
  résultat deux fois, au plus 772,073 octets. Les limites s'appliquent là où les entrées naissent,
  dans le processus d'analyse. La première correction comptait les octets du texte, et la nouvelle
  revue a obtenu avec des caractères de contrôle des réponses de 1.8 MB par l'API HTTP et de 3.8 MB
  par MCP.
- **Endroits hors du dossier servi :** un fichier qui s'y trouve est nommé par son chemin là-dedans.
  Un fichier extérieur est nommé par un marqueur, `<toolchain>` pour les sources de la bibliothèque
  standard, `<cache>`, `<copy>` et `<cargo-home>` comme dans les messages de cargo depuis la 0.1.15,
  et `<outside>` pour tout autre.
- **Le texte reste.** Le compilateur écrit son texte comme avant, et le texte de `body`, du
  navigateur et de la sortie d'erreur standard du serveur est le texte de la 0.1.15, octet pour
  octet, sauf pour un texte de plus de 256 KiB et un type long, plus bas. Le processus d'analyse remet chaque diagnostic à l'émetteur d'avant et note les données à
  côté, si bien que le compilateur tourne une seule fois.
- **L'ordre** est celui dans lequel le compilateur a signalé les entrées. Entre des fonctions
  différentes, il peut changer d'une préparation à l'autre, comme en natif : sur six exécutions de
  `rustc` sur les deux mêmes fichiers, une a donné les avertissements de deux fonctions dans un autre
  ordre.
- **Une macro d'une autre crate :** pour une erreur en elle, les entrées nomment l'endroit dans la
  macro, comme le fait `rustc --error-format=json`, et le texte nomme l'endroit de l'appel.

### Le texte d'un diagnostic

- **Au plus 128 KiB tels que JSON les compte.** Le processus d'analyse garde le texte des
  diagnostics d'une préparation jusqu'à 128 KiB tels que JSON l'écrit, échappements compris, et le
  termine par une ligne qui dit combien d'octets ont été laissés de côté.
  Cela vaut pour `body`, pour `report` et pour la sortie d'erreur standard du serveur. Jusqu'à la
  0.1.15, le texte n'avait pas de limite : la page de la revue en écrivait 100 MB. Avec le premier
  candidat, qui donnait aussi les entrées sans limite de taille, la revue a mesuré jusqu'à 805 MB de
  mémoire pour le serveur et ses processus d'analyse ; avec les deux limites, la même page a pris au
  plus 141 MB dans une construction de débogage.
- **Pas de fichier pour un type long.** Quand un type est trop long pour une ligne, le compilateur
  l'écrivait en entier dans un fichier `rusterpret_source.long-type-<hash>.txt` dans le dossier de
  travail du processus d'analyse, qui est le dossier servi quand le serveur y est lancé, aussi avec
  l'interface, et nommait le fichier dans une note. C'était ainsi dans la 0.1.15. L'analyse tourne
  désormais avec `-Zwrite-long-types-to-disk=no`, n'écrit aucun fichier, et le diagnostic donne le
  type en entier. Le rapport que le compilateur écrit sur une erreur interne à lui,
  `rustc-ice-<time>-<process>.txt` : le hook qui l'écrit lors d'une panique du compilateur n'est
  installé que par `rustc_driver::main`, que Rusterpret n'appelle pas, mais le rapport des bugs
  différés prend son chemin dans `compiler_entrypoint`, que Rusterpret appelle, dans le dossier de
  travail si `RUSTC_ICE=0` n'est pas fixé. Le processus d'analyse démarre avec. Lu dans le code
  source, et aucune erreur interne n'a été provoquée.

Les lints s'exécutent dans la requête `analysis` du compilateur, avant que Rusterpret ne reçoive le
programme, comme on le lit dans le code source du compilateur fixé, commit `5f4effd57`. Le nom d'un
lint est privé dans la crate du compilateur qui contient les diagnostics ; Rusterpret le prend dans la
forme JSON que le compilateur produit lui-même pour le diagnostic.

### Les types des paramètres avant la première page

`run` et `post` acceptent des entiers jusqu'à 64 bits, `bool`, `&str` et `Option<&str>`. Jusqu'à la
0.1.15, un agent
l'apprenait par le 501 de sa première page avec un autre type : lors de la recette du 2026-12-04,
Claude Code a écrit `Option<String>` et l'a corrigé après la réponse. Désormais les instructions du
serveur MCP, le prompt `new-page` et les descriptions de `describe` et `run` portent la règle, faite
du même texte que la réponse 501, si bien que les deux ne peuvent pas différer. Le skill du plugin
ne la répète pas, parce qu'il n'atteint que Claude Code avec le plugin. Le premier candidat disait
« integer types », et la revue a trouvé que `u128` et `i128` répondent par un 501 ; la règle dit
désormais « up to 64 bits », et un test parcourt chaque bord : les types entiers jusqu'à 64 bits,
`bool`, `&str`, `&'static str` et `Option<&str>` s'exécutent, tandis que `u128`, `i128`, `String`,
`Option<String>`, `Option<u8>`, `char`, `f64` et `&mut str` répondent par un 501. `&mut str` était
accepté avant, et rien ne montrait qu'un changement de l'argument agit comme en natif.

### Un lien qu'une page crée ne contient pas `..`

Un lien qu'une page crée doit mener dans le dossier servi au moment où il est créé. Une cible avec
`..` menait au-dehors dès que la page déplaçait le lien, ou qu'une page ou l'interface déplaçait le
dossier qui le contenait, et seul le mur à chaque accès refusait ce qui se trouvait dehors. Désormais
une page ne peut pas créer un lien dont la cible contient `..`, dans aucune écriture que le système
lit de la même façon : `x/../y`, `./..`, `..` à la fin, plusieurs barres obliques. La requête se
termine par un 501, là où Rust natif crée le lien. Une cible relative sans `..` descend depuis le
dossier du lien, et une cible absolue nomme un seul endroit, si bien qu'un lien d'une page ne mène
hors du dossier servi après aucun déplacement. Un lien physique qu'une page crée d'un lien reçoit la
même vérification, parce qu'il copie le lien avec sa cible : la revue a créé un lien physique du lien
du développeur `a/up → ../c` à la racine du dossier, où il menait au-dehors tout de suite. Rusterpret
refuse un nom qui existe déjà par `EEXIST`, comme Rust natif, avant de lier quoi que ce soit. Quand
la source est un lien, il lit et vérifie sa cible avant de créer quoi que ce soit, si bien qu'un lien
avec `..` ne laisse aucune entrée. Il lie ensuite la source sous un nom à lui qui commence par un point, dans le même dossier, qu'avec
l'interface active ni une page ni l'interface n'atteignent, vérifie cette entrée, dont la cible ne
peut pas changer, et seulement alors la lie sous le nom que la page a demandé. La première correction
vérifiait l'entrée sous son nom définitif après l'avoir créée, et la nouvelle revue l'a fait
renommer à ce moment par une page : une tentative sur 1,000 a passé la vérification. Un deuxième tour
de cette revue a changé les permissions du dossier en boucle, si bien que le nom avec un point
pouvait être créé mais pas supprimé, et en a trouvé de 92 à 108 laissés sur place, dont des liens
avec `..` ; désormais aucun tel lien n'est créé, et un nom avec un point qui ne peut pas être
supprimé est nommé dans le journal du serveur avec l'erreur du système. Un lien du
développeur qu'une page déplace peut mener au-dehors ensuite, et le mur refuse chaque accès par lui.

- **Fermé aussi :** une cible avec `..` à travers un dossier qui n'existe pas encore. Une page créait
  `x/../..` avant que `x` n'existe, ce qui passait la vérification parce que la cible ne menait nulle
  part, créait `x`, et le lien menait au-dehors sans aucun déplacement. Un test de la 0.1.15 faisait
  exactement cela, et l'attendait.
- **Ce qui reste :** un lien que le développeur ou un autre programme pose peut contenir `..`, et un
  lien d'une page peut passer par lui. Un test pose `a/b/d → ../../c`, laisse une page créer
  `a/b/p → d/x.txt` et déplacer `a/b` à la racine du dossier ; `p` mène alors au-dehors par `d`, et
  chaque accès par lui est refusé, par la page, par l'interface et par une requête, comme avant.
- **Non retenu :** refuser qu'une page déplace un lien, comme le fait `move` de l'interface. Avec la
  règle, cela ne protège rien de plus, et cela casserait ce qui fonctionne en natif : un lien remplacé
  d'un coup avec `fs::rename`. Refuser aussi le déplacement d'un dossier qui contient un lien avec
  `..` demanderait de parcourir tout le dossier avant chaque déplacement, et une deuxième requête
  pourrait quand même y créer un lien entre le parcours et le déplacement.

### La première crate par l'interface

La recette de la première crate externe par l'interface, `write` de la page modifiée et `run` avec
`1` puis `3` par l'API HTTP, par MCP sur HTTP et par MCP sur l'entrée standard, tourne comme test
depuis la 0.1.15. Son `describe` vérifie désormais aussi les diagnostics de la version préparée.

### Tests

170 tests. Nouveaux :

- les avertissements et les diagnostics sous forme de données par l'API HTTP, par MCP sur HTTP et par
  MCP sur l'entrée standard, comparés chaque fois avec `rustc --error-format=json` des mêmes
  fichiers : un avertissement, trois avertissements dans deux fichiers après une modification, deux
  exécutions et un `get` qui réutilisent la préparation avec les mêmes entrées et la même version, une
  erreur de type, deux erreurs avec des notes sur la bibliothèque standard, et `evaluate` sans
  version ;
- une deuxième requête qui attend la préparation que la première a commencée, avec les mêmes entrées
  et la même version ;
- le texte d'un diagnostic et d'un avertissement face au texte que la 0.1.15 donnait pour les mêmes
  fichiers ;
- une page avec 10,000 avertissements ;
- un module pris avec `#[path]` dans une source de la bibliothèque standard, dont les endroits sont
  nommés par `<toolchain>`, et, dans le test de la source d'une dépendance, un module pris dans
  `strsim`, dont les 25 avertissements nomment `<outside>` ;
- la règle des paramètres dans les instructions, dans le prompt `new-page` et dans les descriptions
  de `describe` et `run`, par les trois voies, face au texte de la réponse 501 ;
- des liens avec `..` dans huit écritures, deux noms qui finissent par deux points, et un lien d'une
  page à travers un lien du développeur qu'un déplacement tourne vers le dehors ;
- des liens physiques qu'une page crée de liens du développeur : avec `..` à la racine du dossier et
  dans un sous-dossier, avec une cible absolue au-dehors, et avec une cible à l'intérieur sans `..`,
  qui fonctionne ;
- chaque type de paramètre que la règle nomme ou qui se trouve juste au-delà, chacun exécuté ou
  refusé ;
- un type long dans un diagnostic, avec et sans l'interface, après quoi le dossier servi ne contient
  aucun nouveau fichier ;
- la page de la revue avec 1,000 avertissements de 100,000 caractères par les trois voies, et une
  erreur de 400,000 caractères, chaque réponse sous 1 MiB ;
- un message qui nomme un fichier du dossier de cache, que les données donnent comme `<cache>/…` ;
- `"`, `\`, un caractère de contrôle et `é` dans une note de 30,000 caractères, 300 fois, par les
  trois voies, chaque réponse sous 1 MiB avec ses entrées comptées ;
- 1,000 liens physiques d'un lien avec `..` pendant qu'une page renomme leur nom en boucle, dont aucun
  n'est créé, et sept liens physiques sur des noms qui existent ou non, répondus comme en natif ;
- un lien physique qui suit un lien (`AT_SYMLINK_FOLLOW`), qui lie le fichier, comparé avec Rust
  natif ;
- 300 liens physiques d'un lien avec `..` et 300 d'un fichier pendant qu'une page change les
  permissions de leur dossier en boucle, après quoi aucun nom avec un point n'est un lien et chaque
  nom restant est dans le journal.

Modifié : le test de S3 de la 0.1.15 pose ses liens comme le développeur et vérifie qu'une page reçoit
un 501 pour eux ; le test d'un lien qu'une page crée pendant qu'une lecture est retenue attend le
501 ; `files.rs` reçoit du test le lien vers le haut de son cas 27, comme lien du développeur, et
utilise des cibles absolues dans son cas 28. Le test d'un `Cargo.toml` créé, modifié et supprimé
comptait les lignes du journal juste après une réponse, alors que la ligne qu'il comptait est écrite
après que l'état a été libéré ; il attend désormais la ligne. Il a échoué une fois dans `quick`
pendant la construction de la 0.1.16, sans modification du code qu'il teste.

Chaque nouveau test échoue face à une construction à laquelle manque sa protection : des entrées
seulement pour la requête qui a préparé, pas de version, pas de limite, pas de marqueurs, le chemin
d'un fichier extérieur à la place de `<outside>`, pas de marqueurs dans un message, un émetteur de
texte qui omet la ligne sur `--explain`, une ancienne copie de la règle dans les instructions, pas de
règle dans le prompt, la vérification de `..` sur la première partie de la cible seulement, pas de
vérification d'un lien physique, `&mut str` accepté, des entiers de 128 bits acceptés, les types
longs écrits dans un fichier, chacune des trois limites en octets relevée, les limites comptées en
octets du texte au lieu de JSON, la vérification d'un lien physique après qu'il a reçu son nom, la
vérification de la source d'un lien physique avant toute création, et la ligne du journal sur un
reste.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py` le 2026-12-05 de 16:42 à
17:34, sur le commit `a97e2db`, dont le programme est celui qui est publié, avec une charge de 1.17
à 4.47, après un redémarrage de la machine à 05:31 ce jour-là. Le benchmark, les premiers démarrages
et les phases `pause` et `pages` ont tourné en alternance contre `rusterpret` 0.1.15 tel qu'installé
depuis crates.io. Pendant le benchmark, une exécution de Miri d'un autre agent a pris environ un
processeur. Les chiffres sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode, et la sortie
brute est dans `research/2026-12-05-0.1.16/measurement/`.

- **Les pages répondent comme dans la 0.1.15.** Chaque ligne du benchmark a recoupé la plage de la
  0.1.15 ; la réponse avec un diagnostic se situait en haut de celle-ci, de 10.45 à 10.64 ms contre
  10.34 à 10.47 ms.
- **Les quatre voies de l'interface :** dans la passe, de 17:15 à 17:20, la première requête après
  une modification de la petite page a pris de 20.3 à 25.8 ms ; chaque exécution suivante, et les
  deux programmes côte à côte, ont pris environ 7 ms. La phase a mesuré l'enregistrement et la
  requête ensemble. Dans la phase `install` de la même passe, l'enregistrement d'un petit fichier a
  pris 19.7 ms en médiane dans sa première exécution et 0.15 ms dans les deux suivantes ; la phase
  `interface` elle-même ne les séparait pas. Elle le fait maintenant, et une exécution avec la
  séparation a donné de 6.7 à 7.6 ms pour la petite page, dont 0.1 à 0.5 ms pour l'enregistrement.
  Pourquoi un enregistrement a pris environ 20 ms dans cette fenêtre n'est pas déterminé.
- **Un projet avec `strsim` :** dans une exécution de la phase seule à 19:20, les démarrages
  suivants ont pris de 259 à 265 ms et une modification de `Cargo.toml` de 260 à 263 ms, comme dans
  la 0.1.15, et une modification de la page de 6.88 à 7.23 ms, contre 7.03 à 7.08 ms. Dans la passe,
  dans la fenêtre de l'enregistrement lent, une modification de la page a pris de 22.0 à 24.8 ms.
- **Une installation neuve sous Linux** a pris de 46.0 à 48.4 secondes d'installation unique, contre
  42.9 à 44.3 secondes pour la 0.1.15, dont le téléchargement de la toolchain de 20.6 à 22.6 s ; le
  premier démarrage a pris de 14.3 à 14.6 s.
- **Le programme est plus grand de 63,760 octets,** 1,945,056 octets contre 1,881,296 octets pour la
  0.1.15 telle qu'installée, 3.4 pour cent.

### Vérification de la 0.1.16

- 170 tests dans `tests/acceptance.rs`, tous sous Linux, et 2 qui y sont ignorés et que lance
  `measure.py` : le benchmark et l'exécution d'endurance.
- `uv run --no-project testctl.py full` est passé sur une copie isolée du commit `2c629d6`, avec
  `RUSTERPRET_REFERENCE` défini et le dossier de cache de la copie vidé auparavant, si bien que
  chaque test a rencontré un premier démarrage. Exécuté : format et lint du programme, du paquet de
  fuzzing et du paquet de l'invité, les 170 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (169 passés, un laissé de côté avec sa raison), le test de la page
  dans Node (40 vérifications), la vérification avec le client TypeScript officiel pour MCP (33
  vérifications par transport), l'exécution aléatoire profonde avec la nouvelle graine 1796492104 et
  20,000 tours, trois minutes de fuzzing pour chacune des quatre cibles (rien trouvé dans ce budget)
  et `cargo package`. Repris d'une exécution antérieure : rien. Sauté : Miri et Loom, parce que le
  script n'a trouvé aucun `unsafe`, aucun atomique et aucun `UnsafeCell` dans `src/`. Incomplet :
  rien. Aucune planification n'est configurée, et l'exécution le dit. Depuis `2c629d6`, seuls des
  documents et les données brutes de `research/` ont changé.
- Une revue indépendante a lu le premier candidat `d3216c1` avec ses propres cas et a trouvé les
  quatre choses que cette section nomme comme constats de la revue ; un deuxième tour a lu `92bf313`
  et a trouvé que les limites comptaient des octets du texte et qu'un lien physique pouvait être
  renommé avant sa vérification ; un troisième tour a lu `79098f4` et a trouvé les noms avec un point
  laissés sur place pendant que les permissions d'un dossier changeaient. Chacun est corrigé avec un
  test ; le fil coordinateur a lu la dernière correction, `9c4356e`. Les cas de la revue ont servi de
  modèles aux tests.
- Chaque protection que nomme « Tests » a été retirée une fois à la main, et son test a échoué à
  chaque fois.
- Les limites de ce que cargo donne à une crate, que nomme le README, ont été exécutées contre
  `cargo run` des mêmes projets avec le programme de la 0.1.16 et avec la 0.1.15 telle qu'installée,
  avec les mêmes réponses dans les deux (`research/2026-12-05-0.1.16/probes/`).
- La mesure a tourné avec `measure.py` le 2026-12-05 de 16:42 à 17:34, comme décrit ci-dessus, et
  la phase `interface` a tourné quatre fois de plus jusqu'à 18:31 pour trouver ce qui la rendait
  lente, et la phase `crates` encore une fois seule à 19:20 ; toutes les exécutions sont dans
  `research/2026-12-05-0.1.16/measurement/`.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a tourné avec le
  programme du commit `a97e2db`, dont le code est le code final, et a donné le résultat que nomme le
  tableau ; `cargo package` et l'installation de la crate empaquetée ont tourné sur les documents du
  candidat final. Les durées du tableau nomment la charge là où elle était élevée. Non répété sur la
  machine Linux : ouvrir une page dans un navigateur, pour lequel elle n'a pas de navigateur, et les
  deux commandes de la section pour les assistants, pour lesquelles aucun des deux clients n'y est
  connecté.
- Sur le Mac, rien de la 0.1.16 n'a tourné, parce que la machine de vérification n'était pas
  disponible. Reste à vérifier là-bas : les 170 tests, dont le lien physique qui suit un lien, dont
  la page utilise les constantes de macOS, et les liens physiques de liens, dont macOS suit la source
  quand elle se termine par une barre oblique ; les diagnostics sous forme de données par les trois
  voies ; l'installateur en une ligne et le premier démarrage. Les vérifications de la 0.1.13 à la
  0.1.15 sur le Mac telles qu'un utilisateur les installe, et la recette de la première crate externe
  là-bas, sont toujours en attente, cette dernière d'abord selon l'ordre du 2026-12-05.
- Pas exécuté : un client sous Linux, le plugin installé depuis GitHub, une soumission à un annuaire,
  et rien sur le Mac.

### Publication de la 0.1.16

Publié le 2026-12-05 : le commit `379af67` avec l'étiquette `v0.1.16` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.16 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux (`research/2026-12-05-0.1.16/publication/`) :

- L'installateur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.16 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 12.2 secondes, la compilation 10.9 secondes. Le premier démarrage de la commande installée a pris 14.8 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le remplacement de `6 * 7` par `6 * 8`. La commande installée fait 1,945,224 octets, 168 de plus que la compilation dans le checkout. Cela n'a pas été examiné.
- Le projet avec `strsim`, avec la commande installée : une copie de `research/2026-12-04-first-crate/project/` du clone neuf ci-dessous, avec un dossier de cargo qui prend crates.io dans `tests/crates/` du clone. `rusterpret serve` a préparé les dépendances en 473 ms avant d'afficher son adresse, a répondu `1`, et `3` après la copie de `index-two.rs` sur `index.rs`, sans redémarrage. `rusterpret mcp` sur le même projet, par son entrée standard : `run` de `/` a répondu 200 avec `1` ; après `write` de `index.rs` avec le contenu de `index-two.rs`, `run` a répondu 200 avec `3`, et `describe` a nommé les dépendances `ready` avec `strsim 0.11.1` et a porté `diagnostics` sans entrée, pour la version 2 de la page.
- Une page avec une variable inutilisée, servie par la commande installée avec `--api` : `run` par l'API HTTP a répondu 200 avec le corps `42` et une entrée dans `diagnostics`, l'avertissement `unused_variables` dans `warn.rs` à la ligne 2, colonne 9, et `GET` a répondu `42`. La 0.1.15 installée a répondu au même `run` avec le corps `42` et sans `diagnostics`.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.15, l'a remplacé par la 0.1.16 en 11.1 secondes, la compilation 10.5 secondes. Le premier démarrage suivant a de nouveau préparé la bibliothèque standard et affiché son adresse après 14.6 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.15 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande ainsi installée fait 1,945,224 octets, autant que celle installée dans un répertoire vide.
- Sur une machine sans Rust, simulée avec un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.16. 32.3 secondes au total, 11.0 secondes pour la compilation. L'installateur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 14.5 secondes, et `hello.rs` a répondu `42`, puis `48`. La commande installée là fait 1,949,112 octets, 3,888 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné non plus.
- Un clone neuf du dépôt, à `379af67` avec l'étiquette `v0.1.16` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 170 réussis et 2 ignorés, en 83.8 secondes. Il a tourné une fois.
- Avant que l'entrée pour le MCP Registry ne soit soumise : le README que crates.io a rendu pour la 0.1.16 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois, suivi de `<`, et `mcp-publisher validate` 1.8.21 a trouvé valide le `server.json` de l'étiquette `v0.1.16`, avec la version 0.1.16. Rien n'a été soumis.

En dehors du stockage propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

### Pas encore pris en charge dans la 0.1.16

Tout ce qui est listé pour la 0.1.15 vaut toujours. En plus :

- **Un lien avec `..` dans sa cible, créé par une page,** aussi comme lien physique d'un lien. Il
  répond par un 501.
- **Des paramètres de types entiers de 128 bits et de type `&mut str`.** Ils répondent par un 501.
- **Ce que cargo donne à une crate et que la page ne reçoit pas,** comme dans la 0.1.15 : les
  variables de cargo, les `rustflags` et l'`[env]` d'une configuration, un profil et les `[lints]` ;
  trois d'entre eux répondent 200 avec une autre valeur que `cargo run`. En outre, un diagnostic qui
  reste après un module trouvé deux fois, un `build.rs` qui apparaît après le démarrage, et une
  crate qui interdit `unused_crate_dependencies`. Le README les énumère.
- **Un `#[global_allocator]` que déclare une dépendance,** comme dans la 0.1.15 : la page répond
  200 avec une autre valeur que `cargo run`.
- **Le navigateur ne montre rien d'un avertissement.** Ce qu'il devrait montrer n'est pas décidé.
- **Les constats d'un 501** (une construction que l'interpréteur ne peut pas exécuter, avec ligne et
  colonne) sont un texte, pas des données.
- **Des noms de types abrégés dans les diagnostics.** Rusterpret nomme `std::string::String` là où
  `rustc` écrit `String`, parce que son compilateur est lancé sans le réglage qui les abrège, et le
  changer changerait le texte.

### Erreurs de la 0.1.16 et leurs enseignements

- **Une vérification au moment où un lien est créé valait pour ce moment.** Une cible qui ne menait
  nulle part passait la vérification, et `x/../..` menait au-dehors dès que la page créait `x` ; un
  test de la 0.1.15 l'attendait même comme comportement natif. Règle : une propriété d'un lien qui
  doit valoir plus tard est une propriété de son texte, ici pas de `..`, pas de l'endroit où il mène
  quand il est créé.
- **Un point ouvert qui était fait.** « Open work » nommait comme ouverte la deuxième recette de la
  première crate par l'interface, alors que la 0.1.15 avait livré son test ; le travail a commencé par
  la lecture des tests, et l'a trouvé. Règle : avant de construire un point ouvert, on le cherche dans
  les tests.
- **Un test lisait tout de suite le journal d'un autre fil.** Le test d'un `Cargo.toml` comptait une
  ligne que le fil de cargo écrit après avoir libéré le nouvel état, si bien qu'une requête pouvait
  recevoir sa réponse avant que la ligne ne soit dans le journal. Règle : un test qui lit ce qu'écrit
  un autre fil l'attend, avec une limite.
- **La comparaison avec Rust natif a montré un réglage de notre propre pilote.** Les diagnostics de
  Rusterpret nomment les types avec leur chemin complet, parce que ses callbacks ne fixent pas
  `trimmed_def_paths` comme le fait le pilote de `rustc` ; on ne l'a remarqué qu'en comparant les
  données avec `rustc --error-format=json`. Règle : un format que produit le compilateur est comparé
  au même format de `rustc`, champ par champ.
- **Un ordre pris pour stable.** La première comparaison a échoué parce que `rustc` lui-même a donné
  les avertissements de deux fonctions dans un autre ordre lors d'une autre exécution. Règle : ce que
  le compilateur ne promet pas, un test ne le compare pas.
- **Une règle à une porte sur deux.** La vérification de `..` se trouvait dans `symlink`, et
  `hard_link` crée aussi un lien quand sa source en est un ; la revue est passée par là tout de suite.
  Règle : une règle sur ce qui peut exister est vérifiée sur ce qui a été créé, à chaque appel qui
  peut le créer, par une seule fonction.
- **Un texte promettait plus que la vérification n'acceptait.** La règle disait « integer types », le
  point d'entrée acceptait au plus 64 bits, et `&mut str` était accepté sans un mot. Règle : le texte
  d'une règle et la vérification viennent d'un seul endroit, et un test parcourt les bords des deux.
- **Le compilateur écrivait dans le dossier servi, dans une version publiée.** Un type long allait
  dans un fichier du dossier de travail du processus d'analyse ; la 0.1.15 et les versions d'avant le
  faisaient, la revue l'a trouvé. Règle : chaque fichier qu'un outil lancé par le serveur peut écrire
  est cherché dans le code source de l'outil, et un test liste le dossier après l'exécution.
- **Une limite du nombre n'est pas une limite de la taille.** Le premier candidat donnait au plus
  1,000 entrées, chacune aussi longue que le compilateur la faisait, et la revue a mis 100 MB dans
  une réponse. Règle : ce qui est limité pour un programme est limité en octets, là où cela naît.
- **Une limite comptée en d'autres octets que la réponse.** La première correction comptait les octets
  du texte, alors que la réponse les écrit échappés, et MCP deux fois ; les guillemets et les
  caractères de contrôle rendaient une réponse trois fois plus longue que la limite. Règle : une
  limite d'une réponse est comptée avec l'encodeur qui écrit la réponse, pour chaque voie qu'elle
  prend.
- **Une vérification après la création, sous le nom définitif.** La première correction créait le
  lien physique sous le nom que la page demandait et le vérifiait là, et une deuxième page le
  renommait à ce moment. Règle : ce qu'une page peut atteindre est vérifié avant de recevoir un nom
  que la page peut atteindre.

## 0.1.15 (2026-12-04)

La 0.1.15 exécute des pages qui appellent une bibliothèque de crates.io. Un dossier servi avec un
`Cargo.toml` et un `Cargo.lock` est un projet : cargo prépare ses dépendances avec leur MIR, hors
ligne et sans rien exécuter de leur code, et l'interpréteur les exécute comme il exécute la page. La
page du projet du débogueur appelle `strsim` 0.11.1, répond `1`, et `3` après une modification,
comme le même projet en natif, sans redémarrage. Une revue indépendante du premier candidat a trouvé
cinq façons de contourner ses vérifications, dont deux par l'écriture de `Cargo.toml` et de
`Cargo.lock` ; les vérifications de texte ont disparu, et ce qui est construit est désormais ce que
cargo lui-même planifie. Deux autres tours de la revue ont lu les corrections et ont trouvé que la
première d'entre elles écrivait hors du dossier de cache. La 0.1.15 a été développée et testée sous
Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sur la base de la 0.1.14.

### Une bibliothèque de crates.io

La commande du propriétaire du 2026-12-04 nommait le test : un projet avec un `Cargo.toml`, un
`Cargo.lock` et une bibliothèque ordinaire, servi une fois, une page qui appelle la bibliothèque,
une modification, un rechargement, et la deuxième valeur de la bibliothèque sans redémarrage. Le
projet est celui du débogueur, dans `research/2026-12-04-first-crate/project/`, inchangé. Sa page
renvoie `strsim::hamming("café", "cafe")` en `i32`, `1`, et après la modification
`strsim::hamming("café", "Kanu")`, `3`. Un test exécute le même projet en natif avec `cargo run` et
compare, par HTTP, par l'API HTTP, par MCP sur HTTP et par MCP sur l'entrée standard (`write` et
`run`).

- **Quand le serveur démarre sur un projet,** il prépare les dépendances après avoir ouvert le port
  et avant d'afficher son adresse, comme il prépare la bibliothèque standard. La première requête ne
  les attend pas.
- **Ce que fait cargo :** `cargo metadata`, `cargo check --unit-graph` et `cargo check` de la
  toolchain de Rusterpret, avec `-Zalways-encode-mir` et `--sysroot` de la bibliothèque standard
  préparée, pour que le `.rmeta` de chaque dépendance porte le MIR de ses fonctions. Une page est
  analysée avec `--extern` pour chaque dépendance directe, `-L dependency=` pour les leurs,
  l'édition de son paquet et ses features. L'interpréteur traite les fonctions d'une dépendance
  comme des fonctions de bibliothèque, les garde pour la préparation suivante comme celles de la
  bibliothèque standard et exécute leur MIR tel quel : le profil dev les compile avec
  `mir-opt-level` 1 sans inlining, la forme d'une page, avec les vérifications de débordement d'un
  `cargo run` natif.
- **Une modification d'une page ne prépare que la page ;** cargo ne s'exécute pas. Une modification
  de `Cargo.toml`, de `Cargo.lock` ou d'un fichier de configuration de cargo prépare de nouveau les
  dépendances, et la requête suivante les attend dans la limite d'une analyse (`--analysis-limit`) ;
  à la limite, elle reçoit un 503 avec la raison, et la préparation continue pour une requête
  ultérieure. Un `Cargo.toml` supprimé refait du dossier un dossier sans dépendances. Une
  préparation qui a échoué est conservée jusqu'à ce que l'un de ces fichiers change ou que le
  serveur démarre, et son message le dit.
- **`describe`** nomme l'état des dépendances (`none`, `preparing`, `ready` ou le type de problème)
  et leurs paquets.
- **Hors ligne.** Chaque appel de cargo tourne avec `--frozen`. Rusterpret ne télécharge rien ; une
  source qui manque dans le dossier de cargo reçoit 500 et le conseil d'exécuter `cargo fetch`.

### Ce qui décide de ce qui est construit

Cargo ne tourne que sur une copie privée exactement du `Cargo.toml` et du `Cargo.lock` que
Rusterpret a lus, dans son dossier de cache, sans autre fichier qu'un `src/lib.rs` vide à un chemin
fixe, et le résultat est conservé sous une marque de ces octets. Pour un projet, un seul cargo
tourne au plus ; un état plus récent arrête le groupe de processus d'une exécution plus ancienne.
Avant `cargo check`, `cargo check --unit-graph` sur la même copie énumère chaque unité qu'il
construirait, sans en construire aucune, et Rusterpret refuse avec 501 :

- une unité qui exécute un script de build, une macro procédurale et toute unité construite pour la
  machine elle-même, parce que `cargo check` les exécuterait en natif ;
- une source autre que crates.io : git, un autre registre, une dépendance de chemin, y compris à
  l'intérieur du dossier servi, et un paquet que `[patch]` ou `[replace]` prend dans un dossier ;
- un projet à l'intérieur du workspace d'un dossier parent et un workspace avec d'autres membres.

Chaque appel commence par `-Zallow-features=`, de sorte que cargo refuse chaque `cargo-features`
d'un manifeste quelle que soit son écriture et passe la liste vide à rustc, et met à false avec
`--config` treize champs de `[unstable]`, dont `codegen-backend`, `profile-rustflags`, `host-config`
et `target-applies-to-host`, qu'une configuration pourrait sinon activer : un profil pourrait faire
charger à rustc une bibliothèque de code natif alors qu'il ne fait que vérifier, et un hôte pourrait
recevoir un autre éditeur de liens. `RUSTC_WRAPPER` et `RUSTC_WORKSPACE_WRAPPER` sont vides,
`RUST_TARGET_PATH` nomme un dossier vide de Rusterpret, et l'éditeur de liens de l'hôte est un
programme qui n'existe pas, de sorte qu'aucun script de build et aucune macro procédurale ne peut
être lié même si une vérification en laissait passer un. Tant que l'interface est active, cargo ne
reçoit pas d'autre environnement que `PATH`, `HOME` et `TMPDIR`, et `cargo config get unstable`
refuse un réglage qui n'est ni vrai ni faux, comme `build-std`. Les sources dans cargo `ede6cefea`
et rustc `5f4effd57` pour chacun de ces points se trouvent dans `CONTRIBUTING.md`, sous « Decisions
so far ».

Sans l'interface, Rusterpret fait confiance à la configuration et à l'environnement du développeur
comme le fait son propre `cargo build`. Avec l'interface, il protège contre ce que peut écrire un
programme ou une page : les fichiers sans point du dossier servi. Le message de cargo n'atteint
alors ni la réponse ni le journal que fournit l'interface, parce que cargo cite les fichiers qu'il
lit, et une dépendance de chemin peut lui faire lire un `Cargo.toml` hors du dossier servi ; la
réponse nomme le type d'échec, le conseil et le fichier du dossier de cache qui contient le message.
Le serveur ne démarre pas quand le dossier servi se trouve dans le dossier de cache, ou le dossier
de cache dans le dossier servi sous un premier nom sans point ; sous un premier nom avec point,
comme `~/.cache/rusterpret` quand on sert son dossier personnel, ni l'interface ni une page ne
l'atteignent. La règle vaut pour le chemin avec ses liens résolus ; quand un lien sur le chemin ne
mène encore nulle part ou que `..` suit un dossier qui n'existe pas encore, le serveur ne démarre
pas, et une fois le dossier de cache créé, il compare de nouveau. Quand un autre serveur crée le
dossier de cache pendant que la vérification regarde son chemin, la vérification regarde de nouveau
; un chemin qui change encore à son dernier regard termine le démarrage avec le code de sortie 1 et
le conseil de redémarrer. Le dossier de cache qui a été vérifié est celui qui est utilisé : après la
vérification, son chemin est résolu une fois, et le processus n'utilise que ce chemin. Un chemin
écrit qui passe par un dossier ou un lien de la partie visible du dossier servi est refusé, parce
qu'un programme pourrait sinon décider où le prochain démarrage place le cache. Un lien sur le
chemin est suivi par chaque étape de sa cible, et des liens qui mènent l'un à l'autre terminent le
démarrage. Une réponse et le journal de l'interface nomment le cache, la copie et le dossier de
cargo par des marqueurs, et un refus ne nomme aucun paquet qui est une dépendance de chemin, dans le
dossier servi ou en dehors. Le type d'un échec dit encore à un programme si un chemin qu'il a choisi
contient un `Cargo.toml` que cargo peut lire, un qu'il ne peut pas lire, ou aucun.

### Le playground et un seul fichier

Une session du playground ne prépare pas de dépendances, parce que cargo tournerait sur la machine
du playground, et répond à un `Cargo.toml` avec 501. Un serveur qui sert un seul fichier ne lit
aucun `Cargo.toml`. L'invité de la machine virtuelle d'une session fixe la même marque de session
(`RUSTERPRET_SESSION`).

### Documents

Le README arabe marque désormais la direction autour de `mcp-name: io.github.LEVOGNE/rusterpret`,
comme autour de tout autre code en ligne. Une ligne du changelog anglais de la 0.1.14 commençait par
un nombre et un point, et la vérification des traductions la comptait comme un élément de liste ;
elle est désormais coupée autrement.

Le README disait qu'un lien qu'une page crée doit mener dans le dossier. Cela vaut au moment où le
lien est créé : un lien dont la cible contient `..` mène au-dehors dès qu'une page le déplace, ou
qu'une page ou l'interface déplace le dossier qui le contient, comme l'a montré la revue, dans la
0.1.14 aussi. Chaque accès par un tel lien est refusé, ce qu'un test consigne désormais, et le
README le dit ainsi.

### Tests

153 tests. Nouveaux pour le premier crate externe, tous dans `tests/acceptance.rs`, avec
`strsim` 0.11.1 de crates.io inchangé et cinq paquets des tests comme source de répertoire de cargo
dans `tests/crates/`, pour qu'aucun test n'ait besoin du réseau :

- l'acceptation par HTTP et par l'interface, chacune contre `cargo run` du même projet ;
- un script de build, une macro procédurale, une dépendance de chemin hors du dossier et dans le
  dossier et un patch par un dossier, chacun refusé, et chacun avec un contrôle dans lequel cargo
  lui-même exécute le script de build ou la macro et écrit un fichier ;
- cinq écritures de `cargo-features`, et la table `[unstable]` d'un dossier de cargo qui active un
  backend ou `rustflags`, chacune sans que rustc charge quoi que ce soit, avec un contrôle dans
  lequel cargo fait tenter à rustc de charger le fichier ;
- git par une clé échappée et deux autres registres, chacun contre un serveur de remplacement
  qu'aucune connexion n'atteint, avec un contrôle dans lequel `cargo metadata` sans `--frozen`
  l'atteint ; une dépendance de git que le dossier de cargo contient déjà, refusée par sa source ;
  une source qui manque dans le dossier de cargo ;
- l'environnement de cargo tant que l'interface est active, un wrapper de rustc dans une
  configuration, `build-std` d'une configuration avec l'interface active et inactive, un workspace
  d'un dossier parent de deux façons ;
- un `Cargo.toml` créé, modifié et supprimé sans redémarrage, le 503 à la limite, une erreur dans le
  code d'une dépendance, la source d'une dépendance dans un diagnostic tant que l'interface est
  active, et une session du playground ;
- la marque d'une préparation, et deux courses dans lesquelles l'interface ou une page en cours
  d'exécution écrit un manifeste pendant que cargo attend à une porte avant `cargo check`, avec une
  feature qui ferait venir une dépendance avec un script de build ; et `cargo check` avec l'éditeur
  de liens que lui donne Rusterpret, qui n'exécute aucun script de build ;
- un manifeste dont les cibles nomment des chemins hors du dossier servi, qui n'y modifie aucun
  fichier ; le dossier de cache dans le dossier servi, où le serveur avec l'interface active ne
  démarre que sous un premier nom avec point, que l'interface n'atteint alors pas, aussi dans les
  cas de démarrage de la revue avec des liens, `..` et un lien qui ne mène nulle part, et le dossier
  servi dans le dossier de cache, où il ne démarre pas ; le dossier de cache sous un workspace, avec
  les marqueurs de la réponse ; et une dépendance de chemin dont le `Cargo.toml` extérieur n'est pas
  du TOML valide, dont la ligne n'atteint ni la réponse ni le journal tant que l'interface est
  active ; et une dépendance de chemin extérieure avec un script de build, dont aucun refus ne nomme
  le nom et la version.
- un démarrage avec l'interface active, retenu à une porte entre les deux regards de la vérification
  du dossier de cache pendant que le dossier y est créé, comme le crée un second serveur qui démarre
  au même moment. En dehors des tests : 32 serveurs démarrés en même temps sur un dossier de cache
  qui n'existe pas encore, en 300 tours aucun ne s'est terminé au démarrage, là où le programme de
  `e1536ad` en terminait un dans 2 tours sur 100
  (`research/2026-12-04-first-crate/review/start-race/`).
- le démarrage avec un chemin de cache qui passe par un dossier visible ou un lien du dossier servi,
  qui est refusé ; un dossier échangé sur le chemin écrit du cache après le démarrage, ce qui ne
  déplace pas le cache ; un chemin de cache que le système ne peut pas suivre, qui reçoit l'erreur
  du système ; une dépendance de chemin par un lien qui mène au-dehors, dont aucun refus ne nomme le
  paquet ; et un lien qui mène au-dehors après que lui ou son dossier a été déplacé, refusé à chaque
  accès.
- un chemin de cache par un lien dont la cible passe par un dossier visible, depuis l'extérieur du
  dossier servi, par un nom avec point et par une chaîne de deux liens, chacun refusé, et des liens
  qui mènent l'un à l'autre ; et une dépendance de chemin à l'intérieur du dossier servi, dont aucun
  refus ne nomme le paquet tant que l'interface est active.

Dix des nouveaux tests échouent contre le programme de `ca998c4`, le premier candidat que la revue a
lu, chacun sur sa constatation (`research/2026-12-04-first-crate/review/new-tests-with-ca998c4.txt`)
; le test des chemins des cibles vide le fichier extérieur avec le programme de `d5ff16a`, et le
test du message de cargo montre la ligne extérieure avec le programme de `27971df`. Les compilations
auxquelles il manque une couche font échouer leur test : sans la copie et l'éditeur de liens
ensemble, le script de build de la course s'exécute, et sans les refus du graphe de
`cargo metadata`, le plan d'unités refuse toujours un script de build, une macro procédurale et git
(`review/race-mutants-*.txt`, `review/layers-*.txt`). Les trois tests des dernières corrections
échouent de la même façon sans les leurs.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py` le 2026-12-04 de 21:49 à
22:30, après le même démarrage de la machine que les chiffres de la 0.1.1 à la 0.1.14, sur le commit
`cf1472e`, dont le programme est celui qui est publié à part la vérification au démarrage du dossier
de cache de `7d48808`, avec une charge de 0.07 à 3.26 et de 0.02 à 0.09 processeurs d'autres
processus dans les exécutions conservées. Le benchmark, les premiers démarrages et les phases
`pause` et `pages` ont tourné en alternance contre `rusterpret` 0.1.14 tel qu'installé depuis
crates.io. Les chiffres se trouvent dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode, et la
sortie brute dans `research/2026-12-04-first-crate/measurement/`.

- **Un projet avec `strsim` :** une modification de la page a pris de 7.03 à 7.08 ms de
  l'enregistrement à la réponse, comme dans un dossier sans `Cargo.toml`. Un démarrage suivant sur
  le projet a pris de 265 à 279 ms jusqu'à l'adresse, dont 257 à 261 ms pour la préparation des
  dépendances, et une modification de `Cargo.toml` de 262 à 265 ms jusqu'à la réponse.
- **Les pages répondent comme dans la 0.1.14.** Chaque ligne du benchmark a chevauché la plage de la
  0.1.14 sauf `fib(27)` en Rust natif ; dans la troisième exécution de la 0.1.15, `fib(27)` et la
  limite de pas étaient plus hauts, ce qui n'a pas été examiné. `collections.rs` a répondu plus haut
  dans chaque exécution, de 1.056 à 1.065 ms contre 1.045 à 1.055 ms, avec les mêmes pas.
- **Les quatre voies de l'interface :** la première requête après une modification a chevauché la
  plage de la 0.1.14 sur chaque ligne. Pour une page inchangée, l'API HTTP et MCP sur HTTP étaient
  de 0.003 à 0.007 ms plus hauts pour la grande page.
- **Le playground,** mesuré pour la première fois depuis la 0.1.13 : une session a démarré en 7.7 à
  8.4 ms et son premier aperçu a pris de 72.4 à 73.4 ms, comme dans la 0.1.13.
- **Une installation neuve sous Linux** a pris de 42.9 à 44.3 secondes d'installation unique, contre
  43.9 à 44.7 secondes pour la 0.1.14, et le premier démarrage de 14.3 à 14.6 s. Les premiers
  démarrages en alternance avec la 0.1.14 se chevauchent : de 14.64 à 14.83 s contre 14.03 à 14.71
  s.
- **Le programme est plus grand de 130,216 octets,** 1,864,200 octets contre 1,733,984 octets de la
  0.1.14 telle qu'installée, 7.5 pour cent ; avec la vérification au démarrage, le programme publié
  a 1,881,248 octets.
- **La vérification du port de `measure.py` a arrêté la phase `crates` deux fois :** un serveur
  arrêté et attendu peut laisser son port lié pendant moins d'une milliseconde. Les phases `crates`
  et `install` ont tourné à travers une enveloppe dont la vérification attend jusqu'à 2 secondes, et
  `measure.py` fait de même depuis `e1536ad`.
- **La vérification au démarrage a changé après la mesure et a été mesurée de nouveau sur `7d48808`
  le 2026-12-05,** avec les phases `interface` et `playground`, après un redémarrage de la machine :
  aucune requête n'a été plus lente que dans les tableaux, et le démarrage d'une session a pris de
  8.37 à 8.42 ms contre 7.72 à 8.35 ms.

### Vérification de la 0.1.15

- 153 tests dans `tests/acceptance.rs`, tous sous Linux, et 2 qui y sont ignorés et que `measure.py`
  exécute : le benchmark et l'exécution d'endurance.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `0666975`, avec
  `RUSTERPRET_REFERENCE` défini et avec le dossier de cache de la copie vidé auparavant, pour que
  chaque test rencontre un premier démarrage. Exécuté : format et lint du programme, du paquet de
  fuzzing et du paquet de l'invité, les 153 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (152 réussis, un laissé de côté avec sa raison), le test de la page
  dans Node (40 vérifications), la vérification avec le client TypeScript officiel pour MCP (33
  vérifications sur chaque transport), l'exécution aléatoire profonde avec la nouvelle graine
  1796474365 et 20,000 tours, trois minutes de fuzzing pour chacune des quatre cibles (rien trouvé
  dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien. Sauté : Miri et
  Loom, parce que le script n'a trouvé ni `unsafe`, ni atomics, ni `UnsafeCell` dans `src/`.
  Incomplet : rien. Aucune planification n'est en place, et l'exécution le dit.
- La revue indépendante a lu le premier candidat `ca998c4` et chaque correction qui a suivi, et a
  vérifié `e1536ad`, `cd608a3`, `5f3eec3` et `7d48808`. Ce qu'elle y a trouvé est corrigé et décrit
  plus haut : le dossier de cache utilisé par son chemin écrit, le paquet nommé à travers un lien et
  les liens du chemin du cache suivis d'un seul coup. Sa dernière vérification sur `7d48808` n'a
  rien trouvé (`research/2026-12-04-first-crate/review/7d48808/`).
- Les couches ont été vérifiées par des compilations auxquelles il manque une couche
  (`research/2026-12-04-first-crate/review/layers-*.txt`), et la vérification au démarrage du
  dossier de cache et l'emplacement d'un paquet par treize mutants, dont douze font échouer un test
  ; sans la seconde comparaison après la création du dossier de cache, aucun test n'échoue
  (`research/2026-12-04-first-crate/review/dot-mutants.txt`).
- 32 serveurs démarrés en même temps avec l'interface active sur un dossier de cache qui n'existait
  pas encore : en 300 tours, aucun ne s'est terminé au démarrage, là où le programme de `e1536ad` en
  terminait un dans 2 tours sur 100, et dans 3 tours menés jusqu'au bout, les 32 serveurs ont
  préparé la bibliothèque standard derrière son verrou et chacun a répondu `1`
  (`research/2026-12-04-first-crate/review/start-race/`).
- Sur le Mac, rien de la 0.1.15 n'a tourné, parce que la machine de vérification n'était pas
  disponible. Reste à y vérifier : les 153 tests ; le projet avec `strsim` par `serve` et par
  l'interface ; la vérification au démarrage du dossier de cache sur un système de fichiers qui ne
  distingue pas majuscules et minuscules ; l'installateur en une ligne et le premier démarrage. La
  vérification de la 0.1.13 et de la 0.1.14 sur le Mac telles qu'un utilisateur les installe est
  toujours en attente.
- Les mesures ont tourné avec `measure.py` le 2026-12-04 de 21:49 à 22:30, et les phases `interface`
  et `playground` de nouveau le 2026-12-05 de 13:27 à 13:31 sur `7d48808`, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le
  commit `0666975`, dont le programme est le programme final, et a donné le résultat que nomme le
  tableau. Non répété sur la machine Linux : l'ouverture d'une page dans un navigateur, pour
  laquelle elle n'a pas de navigateur, et les deux commandes de la section pour les assistants, pour
  lesquelles aucun des deux clients n'y a de connexion.
- Non exécuté : un client sous Linux, le plugin installé depuis GitHub, une soumission à un annuaire
  et rien sur le Mac.

### Publication de la 0.1.15

Publié le 2026-12-05 : le commit `bf6f54f` avec l'étiquette `v0.1.15` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.15 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux (`research/2026-12-04-first-crate/publication/`) :

- L'installateur en une ligne du README, récupéré depuis GitHub, a installé `rusterpret` 0.1.15 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 13.2 secondes, la compilation 11.8 secondes. Le premier démarrage de la commande installée a pris 14.8 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, et `48` après le remplacement de `6 * 7` par `6 * 8`. La commande installée fait 1,881,296 octets, 48 de plus que la compilation dans le checkout. Cela n'a pas été examiné.
- Le projet avec `strsim`, avec la commande installée : une copie de `research/2026-12-04-first-crate/project/` du clone neuf ci-dessous, avec un dossier de cargo qui prend crates.io dans `tests/crates/` du clone. `rusterpret serve` a préparé les dépendances en 457 ms avant d'afficher son adresse, a répondu `1`, et `3` après la copie de `index-two.rs` sur `index.rs`, sans redémarrage. `rusterpret mcp` sur le même projet, par son entrée standard : `run` de `/` a répondu 200 avec `1` ; après `write` de `index.rs` avec le contenu de `index-two.rs`, `run` a répondu 200 avec `3`, et `describe` a nommé les dépendances `ready` avec `strsim 0.11.1`.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.14, l'a remplacé par la 0.1.15 en 10.3 secondes, la compilation 9.7 secondes. Le premier démarrage suivant a de nouveau préparé la bibliothèque standard et affiché son adresse après 14.7 secondes, et il a servi `hello.rs` avec `42`. Le dossier de la 0.1.14 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB. La commande ainsi installée fait 1,885,408 octets, 4,112 de plus que celle installée dans un répertoire vide ; cela n'a pas été examiné non plus.
- Sur une machine sans Rust, simulée avec un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.15. 33.5 secondes au total, 11.9 secondes pour la compilation. L'installateur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 18.3 secondes, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, à `bf6f54f` avec l'étiquette `v0.1.15` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 153 réussis et 2 ignorés, en 85.8 secondes. Il a tourné une fois.
- Avant que l'entrée pour le MCP Registry ne soit soumise : le README que crates.io a rendu pour la 0.1.15 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois, suivi de `<`, et `mcp-publisher validate` 1.8.21 a trouvé valide le `server.json` de l'étiquette `v0.1.15`, avec la version 0.1.15. Rien n'a été soumis.

En dehors du stockage propre à cargo pour les crates téléchargés, rien n'a été modifié sur la machine hors des répertoires de cette vérification.

### Pas encore pris en charge dans la 0.1.15

Tout ce qui est listé pour la 0.1.14 reste valable. En plus :

- **Une dépendance avec un script de build ou une macro procédurale.** En exécuter un est une
  exécution native et viendra comme une étape à part.
- **Une bibliothèque locale, un crate de git ou d'un autre registre,** et un workspace avec des
  membres.
- **`#![feature]` dans une dépendance,** que rustc refuse, parce que cargo lui passe la liste vide
  de `-Zallow-features=`.
- **Télécharger.** Rusterpret exécute cargo hors ligne ; `cargo fetch` vous revient.
- **Le dossier de cache dans le dossier servi sous un premier nom sans point tant que l'interface
  est active,** comme `~/Library/Caches/rusterpret` sur macOS quand on sert son dossier personnel :
  le serveur ne démarre pas, et `RUSTERPRET_CACHE` nomme un autre dossier.
- **Un projet sur un Mac.** Rien du premier crate externe n'y a tourné.

### Erreurs de la 0.1.15 et leurs enseignements

- **Une vérification du texte d'un fichier au lieu de la vérification de l'outil qui le lit.** Le
  premier candidat cherchait des lignes commençant par `cargo-features` ou nommant `git`. Cargo lit
  aussi une marque d'ordre des octets, une clé entre guillemets et une clé échappée, et la revue a
  contourné les deux vérifications. Règle : une décision de sécurité repose sur ce que l'outil
  lui-même rapporte ou impose, ici `-Zallow-features=`, `--frozen` et le plan de
  `cargo check --unit-graph`, jamais sur une lecture faite à la main de son format d'entrée.
- **Une protection contre le réseau qui agit après le réseau.** `--locked` compare le fichier de
  verrouillage après que cargo a résolu, et `cargo metadata` téléchargeait auparavant une source de
  git et l'index d'un autre registre. Règle : une protection contre le réseau est l'interrupteur qui
  garde cargo hors ligne, et son test écoute la connexion.
- **Ce qui était vérifié et ce qui était construit étaient lus à des moments différents.** Le graphe
  venait de `cargo metadata`, et `cargo check` relisait `Cargo.toml` et `Cargo.lock` ; un manifeste
  écrit entre-temps par l'interface ou par une page en cours d'exécution aurait été construit sans
  vérification. Le résultat était aussi conservé sous une marque d'autres octets que ceux avec
  lesquels il avait été construit. Règle : ce qui est vérifié et ce qui est utilisé sont les mêmes
  octets, lus une fois, et la clé d'un résultat conservé est prise exactement de ces octets.
- **Un interrupteur s'est vu attribuer plus de portée qu'il n'en a.** Le plan attendait que
  `-Zallow-features=` arrête aussi `[unstable]` d'une configuration ; la source montre que cargo lit
  cette table entière et ne vérifie que la ligne de commande et les manifestes. Règle : avant de
  nommer un interrupteur comme protection, on lit sa portée dans la source, et ce qu'il n'atteint
  pas est fermé ou nommé.
- **Un test d'une course qui ne pouvait pas échouer.** Le premier test de la course utilisait
  `[replace]`, et sans aucune protection cargo s'arrêtait avec un panic à lui avant de construire
  quoi que ce soit, de sorte que le test ne prouvait rien ; un test avec l'interface active perdait
  en outre sa preuve, parce que le script de build rendait compte par une variable de
  l'environnement que l'interface retire. Règle : un test d'une protection ne compte qu'après qu'une
  compilation sans la protection l'a fait échouer avec l'effet contre lequel elle protège, et sa
  preuve survit à l'environnement de la protection.
- **Un chemin de la sortie d'un outil est une entrée de l'agent.** La reconstruction `d5ff16a`
  plaçait dans la copie des remplaçants vides pour les cibles du paquet, aux chemins que nommait
  `cargo metadata`. Cargo garde un `..` initial dans le chemin d'une cible, de sorte qu'un manifeste
  écrit par l'interface avec `[[bin]] path = "../../…"` faisait vider ou créer par Rusterpret
  n'importe quel fichier que l'utilisateur du serveur peut écrire ; la revue l'a trouvé avec un cas.
  La copie ne contient plus que `Cargo.toml`, `Cargo.lock` et un fichier vide au chemin fixe
  `src/lib.rs`, et chaque chemin écrit dedans est vérifié pour être formé de noms simples. Règle :
  un chemin qui vient de la sortie d'un outil ayant lu les fichiers de l'agent est traité comme une
  entrée de l'agent, et n'est jamais écrit ni lu sans une vérification qui le garde à l'intérieur.
- **Le message d'un outil cite ce que l'outil a lu.** La première reconstruction passait le message
  de cargo à la réponse et au journal, et cargo lit le `Cargo.toml` d'une dépendance de chemin avant
  que Rusterpret puisse refuser le chemin ; un manifeste écrit par l'interface montrait ainsi une
  ligne d'un fichier hors du dossier servi. Règle : tant que l'interface est active, la sortie d'un
  outil qui a lu des chemins choisis par l'agent va dans un fichier du développeur, et la réponse en
  nomme le type.
- **Un refus nommait ce qu'il refusait.** Le refus d'un script de build nommait le paquet, y compris
  quand le paquet venait d'un chemin hors du dossier servi ; un programme qui avait deviné un nom et
  une version dans `Cargo.lock` les voyait confirmés. Règle : un refus ne nomme que ce que le
  demandeur peut savoir, et la source d'une chose est vérifiée avant de dire quoi que ce soit
  d'autre à son sujet.
- **Une mesure commencée sur un candidat en revue.** La mesure de la 0.1.15 a commencé avant la
  revue, et la reconstruction du code l'a rendue caduque au bout de huit minutes. Règle : la mesure
  d'une version commence après la revue de son code.
- **Un script d'aide a écrit dans la copie de travail mesurée.** L'enveloppe autour de `measure.py`
  l'a importé depuis la copie de travail, et Python y a laissé un dossier `__pycache__`, que la
  phase `install` a enregistré comme des modifications non validées ; la phase a tourné de nouveau.
  Règle : un script d'aide qui charge un script de la copie de travail tourne avec
  `PYTHONDONTWRITEBYTECODE=1`, et l'état de la copie de travail est regardé avant une exécution qui
  l'enregistre.
- **Une vérification qui regardait deux fois a pris son voisin pour une attaque.** La vérification
  au démarrage du dossier de cache résolvait la partie du chemin qui existe, puis regardait si la
  première partie manquante manquait vraiment, pour reconnaître un lien qui ne mène nulle part. Un
  second serveur qui créait le dossier entre les deux regards était pris pour un tel lien, et son
  démarrage se terminait avec le code de sortie 2 et un conseil sur les liens. `testctl.py full` l'a
  rencontré dans une copie neuve, où chaque test démarre sur un cache vide. La vérification regarde
  désormais de nouveau quand la partie est là au second regard. Règle : une vérification qui regarde
  deux fois le système de fichiers s'attend à ce que l'usage ordinaire l'ait changé entre-temps, et
  le dit quand c'est le cas.
- **Les tests n'avaient tourné que sur un cache préparé.** `quick` tourne dans le dossier de
  travail, dont le dossier de cache contient la bibliothèque standard ; le candidat est donc allé à
  la revue et à la mesure avec des tests qui n'avaient jamais démarré sur un cache vide, et la copie
  neuve de `full` a été le premier endroit où ils l'ont fait. Règle : avant qu'un candidat aille à
  la revue, ses tests tournent une fois avec un dossier de cache vide, tel qu'un premier démarrage
  le trouve.
- **Une aide des tests s'appuyait sur ce que d'autres tests avaient préparé, et liait ce qu'un
  serveur écrit.** L'aide qui place un dossier de cache à un endroit choisi copiait le premier
  dossier de la version depuis le cache des tests. Sur un cache vide il n'y en avait pas, et avec la
  bibliothèque standard d'une autre cible elle prenait le dossier de l'hôte, de sorte que le serveur
  préparait sa bibliothèque sous le workspace que le test avait créé, et cargo refusait. Elle créait
  aussi des liens physiques vers des fichiers du cache partagé qu'un serveur écrit, son verrou et
  ses fonctions conservées. Règle : un test prépare lui-même ce dont il a besoin, et ne partage avec
  les autres tests que ce que rien n'écrit.
- **Un serveur qui se terminait au démarrage ne disait rien.** Les tests ne donnaient la sortie
  d'erreur du serveur à personne ; l'échec dans `full` disait donc « rusterpret ended during startup
  », et sa cause a dû être trouvée par reproduction. Règle : un test qui démarre un programme garde
  sa sortie et la montre, avec le statut de sortie, quand le démarrage échoue.
- **Une exécution qui a survécu à son tour.** `testctl.py full` a été lancé à la fin d'un tour de
  travail de l'agent et s'est terminé avec lui, avec trois tests échoués dans ses journaux, sans que
  personne le remarque pendant une demi-journée ; la même chose était arrivée à une mesure plus tôt,
  le 2026-12-04. Règle : l'agent ne termine aucun tour tant qu'une exécution à lui est en attente,
  et l'attend à l'intérieur du tour.
- **La vérification regardait où finit le chemin, et c'est le trajet qui était utilisé.** La
  vérification au démarrage décidait d'après l'endroit où menait le chemin du dossier de cache,
  liens résolus, et le cache était ensuite utilisé par le chemin tel qu'il était écrit. Avec
  `RUSTERPRET_CACHE` écrit à travers un dossier visible du dossier servi, une page écartait ce
  dossier et en mettait un autre à sa place, et le message de cargo se trouvait là où l'interface
  lit ; la revue l'a trouvé avec un cas. Désormais le chemin est résolu une fois après la
  vérification et seul ce chemin est utilisé, et un chemin écrit qui passe par la partie qu'un
  programme peut modifier est refusé. Règle : ce qu'une vérification a résolu est ce qui est utilisé
  ensuite, et un chemin que l'autre partie peut modifier en route n'est pas accepté.
- **Un endroit était comparé tel que l'outil l'écrivait.** Le refus d'une dépendance de chemin hors
  du dossier servi comparait le dossier de son manifeste tel que cargo le nomme ; une dépendance par
  un lien qui mène au-dehors comptait donc comme intérieure, et le refus nommait son paquet. Règle :
  un chemin est résolu avant d'être comparé à une frontière.
- **Une phrase du README ne valait que pour un moment.** Elle disait qu'un lien qu'une page crée
  doit mener dans le dossier, et les tests le montraient pour le moment où le lien est créé ; un
  lien déplacé ensuite peut mener au-dehors. Chaque accès par ce lien est refusé, mais la phrase en
  disait plus. Règle : une phrase sur une frontière nomme le moment pour lequel elle vaut, et un
  test consigne l'état après les autres moments.
- **La vérification pas à pas suivait les parties telles qu'elles étaient écrites, pas le trajet que
  suit le système.** La vérification du chemin écrit du dossier de cache résolvait chaque partie
  écrite d'un seul coup, et ne voyait donc pas les étapes entre un lien et sa cible : un lien hors
  du dossier servi qui menait à un lien d'un dossier visible passait, et un programme qui modifiait
  le lien visible choisissait où le démarrage suivant plaçait le cache. La revue l'a trouvé avec un
  cas. La vérification déplie désormais chaque lien à la main et regarde chaque étape. Règle : une
  vérification d'un chemin le parcourt comme le fait le système, un nom et un lien à la fois.

## 0.1.14 (2026-12-04)

La 0.1.14 place en tête du README une section pour les assistants : les commandes qui lancent Codex
ou Claude Code avec Rusterpret comme serveur MCP, un prompt qui crée une page avec une erreur de
type et la corrige, et ce que les deux clients ont fait avec exactement ces commandes et ce prompt
sur un Mac. Elle apporte une entrée pour le MCP Registry officiel et un plugin pour Claude Code, et
elle corrige deux erreurs de l'interface pour les programmes que le travail sur eux a trouvées : de
la 0.1.2 à la 0.1.13, MCP décrivait les outils qui exécutent une page comme des outils qui ne font
que lire, et un serveur avec l'interface active répondait à une requête pour une page ou un fichier
sous n'importe quel nom d'hôte. La 0.1.14 a été développée et testée sous Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sur la base de la 0.1.13 ; les clients ont tourné sur le
MacBook du propriétaire, avec le code de cette version avant que le playground de la 0.1.13 n'y soit
fusionné.

### Une section pour les assistants

Le README commence par « Utiliser avec Codex ou Claude Code ». Il imprime une commande pour chaque
client,

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

qui donnent le serveur au client pour une session et n'écrivent rien dans sa configuration, et un
prompt : écrire `index.rs` avec `let total: i32 = "42";` à la ligne 2, demander `/`, montrer le
diagnostic, changer la ligne en `6 * 7`, redemander et donner l'adresse pour le navigateur. Le port
est 0, le système en choisit donc un libre, et l'assistant reçoit l'adresse de l'outil `about`. Un
port fixe peut être pris sur la machine d'un utilisateur, et le serveur ne démarre alors pas.

Un test, `the_steps_of_the_section_for_assistants_run_through_every_way`, parcourt les étapes du
prompt par MCP sur l'entrée standard, MCP sur HTTP et l'API HTTP, avec une requête par HTTP après
chaque état, et compare la dernière réponse avec la page compilée nativement. Un autre,
`the_commands_of_the_section_start_the_server_on_a_free_port`, fixe les deux commandes, lance le
serveur avec leurs arguments et vérifie que les six README les impriment à l'identique.

### Codex et Claude Code sur un Mac

L'agent « Rusterpret Debugger » a exécuté les commandes et le prompt à la main sur le MacBook
(Mac17,6, Apple M5 Max, macOS 27.0.1), dans l'interface interactive de Codex CLI 0.174.0 et de
Claude Code 2.1.336, avec une compilation du candidat
(`research/2026-12-04-clients/mac-acceptance.txt`). L'enregistreur qui tenait la place du programme
a fixé le port à 29480, car la machine n'autorisait à cette exécution qu'une plage fixe de ports.
Chaque client a écrit `index.rs`, a reçu 500 avec `error[E0308]: mismatched types` à
`index.rs:2:22`, a modifié la ligne 2, a reçu 200 et a donné l'adresse, et Chromium y a affiché le
diagnostic, puis « Total: 42 ».

Ce que les clients ont demandé diffère, et la section le dit pour chacun :

- Codex a demandé avant chaque appel de `write` et de `get`, « Allow the rusterpret MCP server to
  run tool "write"? », et pas avant `about`. Pendant le démarrage du serveur, il a parcouru le
  dossier avec son propre shell, sans demander.
- Claude Code demande selon le mode de permissions que son utilisateur a réglé. Dans son mode
  automatique, il n'a rien demandé. Avec `--permission-mode default`, ajouté à la commande imprimée
  pour cette exécution, il a demandé « Do you want to proceed? » avant chacun des cinq appels,
  `about` compris.

Avec un dossier de cache vide, les outils sont arrivés à Codex 14.9 s et à Claude Code 12.1 s après
le démarrage du client, et les deux les ont attendus. Les deux clients ouvrent avec
`server/discover` et envoient aussi `initialize` quand aucune réponse n'est venue. Codex 0.174.0 a
alors terminé le premier processus du serveur et en a démarré un second, qui a trouvé la
bibliothèque que le premier avait préparée. Dans un modèle qui retenait chaque réponse du serveur
pendant 15 s, le temps que prend la préparation sous Linux, les deux clients ont attendu, et Codex a
reçu les outils de son second processus. Aucun client n'a encore tourné sous Linux.

Une exécution précoce avec la 0.1.12 publiée, Codex 0.172.0 et Claude Code 2.1.336 avait montré la
même attente avec un cache vide (`research/2026-12-04-clients/mac-0.1.12-start.txt`). Le démarrage
du serveur reste donc tel qu'il était : il ne répond rien avant que la bibliothèque standard soit
préparée.

Le plugin, installé depuis une copie de travail avec `--scope local`, a donné à Claude Code les 11
outils. À « Create a page that greets a visitor by the name in the address », Claude Code a écrit
`pub fn run(name: Option<String>) -> String`, a reçu 501 avec le constat qui nomme les types qu'un
paramètre peut avoir, l'a changé en `Option<&str>` et a donné l'adresse, où Chromium a affiché «
Hallo, Lena! ». Ensuite, le profil listait les mêmes plugins et marketplaces qu'avant.

Les tests du candidat sur le Mac : 87 réussis, aucun échoué, 2 ignorés et 11 laissés de côté : les
sept qui modifient un dossier pendant qu'un appel ou une lecture tourne, les deux dans lesquels une
page tente de contourner la frontière du dossier servi pendant que l'interface est active, et les
deux qui lancent le serveur sur un port que le système choisit, ce que cette machine n'autorisait
pas.

### Les outils qui exécutent une page peuvent modifier des fichiers

Une page est du Rust ordinaire et peut écrire, déplacer et supprimer des fichiers dans le dossier
servi. De la 0.1.2 à la 0.1.13, MCP marquait `run`, `get` et `evaluate`, qui exécutent une page,
avec `readOnlyHint` true et `destructiveHint` false, parce que les indications dépendaient de ce que
l'opération elle-même modifie des fichiers ou non. Un client décide d'après ces indications s'il
demande à une personne : avec la 0.1.12, Codex a exécuté `get` sans demander. Ces trois outils
indiquent maintenant `readOnlyHint` false et `destructiveHint` true, et `GET /.rusterpret/api` les
liste avec `runs_pages`. Qu'une opération de l'API HTTP accepte `GET` dépend toujours de ce qu'elle
fait elle-même (`changes_files`), si bien que rien ne change pour un script. Chaque outil indique
`openWorldHint` false, car une page n'atteint aucun autre ordinateur : `TcpStream`, `UdpSocket` et
la résolution d'un nom terminent la requête par 501.
`tools_say_that_running_a_page_can_change_files` montre une page qui écrit et supprime un fichier
par `get`, le 501 des trois appels réseau, et les indications par les deux voies de MCP et dans la
liste de l'API HTTP.

### Un serveur avec l'interface ne répond qu'à ses propres noms

Jusqu'à la 0.1.13, seuls l'interface et les formulaires vérifiaient le nom auquel une requête
s'adressait. Un `GET` pour une page ou pour tout fichier dont le nom ne commence pas par un point
recevait une réponse sous n'importe quel nom dans l'en-tête `Host`
(`research/2026-12-04-clients/tower/expose/result.txt`). Un serveur qu'un assistant ou un plugin
lance avec un port sert un dossier que personne n'a choisi de publier, et une page web dont le
propre nom a été amené à mener à `127.0.0.1` envoie ce nom. Désormais, un serveur avec l'interface
active, avec `--api` ou `rusterpret mcp --port`, ne répond à une requête venue du réseau que si son
en-tête `Host` est `127.0.0.1` ou `localhost` avec le port du serveur, ou un nom donné avec
`--host`, comparé à l'en-tête entier comme le playground le compare. Toute autre requête reçoit 403
avec le nom qu'elle a demandé et l'option qui l'autoriserait. Aucun navigateur n'a été essayé contre
cela. `rusterpret serve` sans l'interface répond comme avant à tous les noms, car un développeur y
sert son propre site, aussi à travers un tunnel. L'interface elle-même ne répond toujours qu'à
`127.0.0.1` et à `localhost`, aussi avec `--host`. Les opérations atteignent les pages sans le
réseau et ne sont pas concernées. `a_server_with_the_interface_answers_only_its_own_names` le montre
pour un fichier et une page, avec et sans `--host`, via `rusterpret mcp --port` et avec `--api`, et
montre que `serve` est inchangé.

### Une entrée pour le MCP Registry

`server.json` à la racine est l'entrée de Rusterpret pour le MCP Registry officiel,
`io.github.LEVOGNE/rusterpret`, un paquet du type `cargo` sur crates.io qui lance
`rusterpret mcp <folder> --port 0`. Le registre relie l'entrée à la crate par la ligne
`mcp-name: io.github.LEVOGNE/rusterpret` dans le README que crates.io affiche, et le README la porte
désormais en six langues. Sa vérification, lue dans le code source du registre au commit `0a04a16`,
veut qu'aucune lettre, aucun chiffre, ni `.`, `_`, `/` ou `-` ne suive directement le nom ; la ligne
figure donc comme code à part. Le port est formé de deux arguments positionnels, parce que le schéma
décrit un argument nommé comme `--flag={value}` et que `rusterpret` n'accepte pas `--port=8787`.
`server.json` a été vérifié contre le schéma qu'il nomme, 2025-12-11, avec `jsonschema` 4.25.1, et
avec `mcp-publisher validate` 1.8.21 du registre : aucune erreur.
`registry_entry_and_plugin_stay_in_step` garde son nom, les deux versions, le paquet, le dépôt et la
ligne des six README en accord avec `Cargo.toml`, et lance le serveur avec exactement ses arguments.
Rien n'a été soumis : une entrée décrit une version publiée, et c'est le propriétaire qui se
connecte au registre.

### Un plugin pour Claude Code

`claude-plugin/` contient un plugin pour Claude Code et pour l'annuaire d'Anthropic, et
`.claude-plugin/marketplace.json` fait du dépôt une marketplace pour lui. Il lance `rusterpret mcp`
sur le dossier dans lequel Claude Code travaille, avec `--port 0`, ne demande rien, et a un skill
qui guide un assistant à travers `about`, `pages`, `write` et `get`. Il ne contient aucun programme,
donc `rusterpret` doit se trouver dans le `PATH`. L'annuaire d'Anthropic n'accepte un serveur local
qu'à l'intérieur d'un tel plugin, lu depuis un dossier d'un dépôt GitHub. `claude plugin validate` a
réussi pour le plugin et pour la marketplace avec Claude Code 2.1.332 sous Linux et 2.1.336 sur le
Mac. Le même test garde son nom, sa version, son dépôt et sa licence en accord avec `Cargo.toml` et
lance le serveur avec ses arguments. Pour OpenAI, rien n'a été construit : un plugin pour le bureau
a besoin du programme dans le paquet, et un programme de Rusterpret qu'on puisse déplacer n'existe
pas.

### Tests

111 tests, cinq de plus que dans la 0.1.13 : les cinq nommés plus haut.
`command_line_rejects_bad_invocations` vérifie aussi `--host` sans l'interface, sans valeur, vide et
avec une espace. La page de la section est `tests/programs/total.rs`, compilée nativement dans le
programme de test.

- **Le test de la durée de vie la plus longue d'une session** a échoué dans une des six exécutions
  de `cargo test` dans un clone neuf de la 0.1.13 publiée. Avec 64 boucles de shell à côté, le
  premier aperçu d'une session d'une durée de vie de 2 secondes a pris plus de 2 secondes, et la
  session s'est terminée pendant celui-ci, comme il se doit, avec 500 et « the session has ended ».
  Ainsi, le test de la 0.1.13 a échoué 64 fois sur 64, et le nouveau a réussi 64 fois sur 64, dont
  24 dans sa forme finale. Le test n'accepte plus cette réponse, ou le 404 d'un aperçu terminé, que
  si l'aperçu a pris toute la durée de vie, et il borne la fin des deux côtés : pas avant 2 secondes
  après la demande de la session, et pas plus tard que 3.5 secondes après son ouverture. Contre deux
  serveurs construits pour la vérification, qui terminent une session à la moitié et au double de sa
  durée de vie, le test de la 0.1.13 a réussi 6 exécutions sur 6 et le nouveau en a échoué 6 sur 6.
  Un test qui échoue affiche maintenant tout le journal du serveur qu'il a lancé. `src/` est
  inchangé (`research/2026-12-04-playground/lifetime/`).

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py` le 2026-12-04 de 18:27 à
18:55, après le même démarrage de la machine que les chiffres de la 0.1.1 à la 0.1.13, sur le commit
`9311720`, dont le programme est celui qui est publié à part le numéro de version, avec une charge
de 0.40 à 2.30 et 0.02 à 0.06 processeurs d'autres processus dans les exécutions conservées. Le
benchmark, les premiers démarrages et les phases `pause` et `pages` ont tourné en alternance contre
`rusterpret` 0.1.13 installé depuis crates.io. Les chiffres sont dans
[`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode, et la sortie brute dans
`research/2026-12-04-clients/measure/`.

- **Les pages répondent comme dans la 0.1.13.** Chaque ligne du benchmark a chevauché la plage de la
  0.1.13 sauf `fib(27)`, plus bas de 0.02 à 0.28 ms ; `waiting.rs` et `details.rs` ont répondu plus
  vite dans chaque exécution avec les mêmes pas. L'interpréteur n'a pas changé, et pourquoi n'a pas
  été examiné.
- **Les quatre voies de l'interface, avec la comparaison de l'en-tête `Host` :** la première requête
  après une modification a pris de 6.66 à 7.49 ms pour la petite page et de 36.46 à 37.78 ms pour la
  grande, chaque ligne chevauchant la plage de la 0.1.13 ou restant en dessous. Pour une page
  inchangée, la première de trois exécutions était plus haute pour un `GET` et pour MCP sur HTTP, de
  jusqu'à 0.066 ms en médiane.
- **Une installation neuve sous Linux** a pris de 43.9 à 44.7 secondes d'installation unique, contre
  52.2 à 62.2 secondes pour la 0.1.13 sur une machine occupée, et le premier démarrage de 13.9 à
  14.4 s. Les premiers démarrages en alternance avec la 0.1.13 se chevauchent : de 14.32 à 14.89 s
  contre 14.61 à 14.77 s.
- **Le programme est plus grand de 6,432 octets,** 1,733,920 octets contre 1,727,488 octets de la
  0.1.13 installée.

### Vérification de la 0.1.14

- 111 tests dans `tests/acceptance.rs`, tous sous Linux, et 2 qui y sont ignorés et que `measure.py`
  exécute : le benchmark et l'exécution d'endurance. 110 d'entre eux démarrent le vrai programme et
  lui parlent en HTTP, par son entrée standard ou à travers un playground, et un garde les six
  langues et l'installateur en phase.
- Les nouveaux tests ont tourné contre le code de la 0.1.13 : son `src/` dans une copie du commit
  `593c101` avec les tests de cette version
  (`research/2026-12-04-clients/tests-against-0.1.13.txt`). Le test des indications a échoué, parce
  que la 0.1.13 marque `run` comme en lecture seule. Le test des commandes de la section a échoué,
  parce que la 0.1.13 a répondu 200 avec la page à une requête pour `rebound.example`. Le test de la
  règle de l'hôte a échoué avant d'atteindre la règle, parce que la 0.1.13 ne connaît pas `--host`
  pour `mcp`. Le test de l'entrée du registre et du plugin, le test des étapes de la section et
  `command_line_rejects_bad_invocations` y ont réussi.
- La recette de la section sur le MacBook du propriétaire est décrite plus haut
  (`research/2026-12-04-clients/mac-acceptance.txt`). Elle a tourné avec une compilation de
  `45d925e`, dont le code et les tests sont ceux de `62d6de6` ; le playground de la 0.1.13 est entré
  dans la branche après elle.
- `e033f8b`, le candidat à la publication, qui réunit la section pour les assistants et le
  playground de la 0.1.13 : sous Linux seulement, dans `quick` et `full`. Sa vérification sur le Mac
  n'a pas eu lieu, parce que la machine de vérification n'était pas disponible. Sur le Mac, les deux
  parties ont été vérifiées séparément : la section sur `45d925e`, plus haut, et le code du
  playground sur `aa1e014`, qui est le code de la 0.1.13. Le test de la durée de vie maximale d'une
  session n'a pas encore tourné sur le Mac. Une vérification de la 0.1.13 et de la 0.1.14 sur le Mac
  telles qu'un utilisateur les installe est en attente ; son résultat ira dans une version
  ultérieure.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `e033f8b`, avec
  `RUSTERPRET_REFERENCE` défini. Exécuté : le format et le lint du programme, du paquet de fuzzing
  et du paquet de l'invité, les 111 tests, les mêmes tests avec la bibliothèque standard de macOS
  interprétée sous Linux (110 réussis, un laissé de côté avec sa raison), le test de la page dans
  Node (40 vérifications), la vérification avec le client officiel TypeScript pour MCP (33
  vérifications par transport), l'exécution aléatoire profonde avec la nouvelle graine 1796408727 et
  20,000 tours, trois minutes de fuzzing pour chacune des quatre cibles (rien trouvé dans ce budget)
  et `cargo package`. Repris d'une exécution antérieure : rien. Sauté : Miri et Loom, parce que le
  script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`. Incomplet : rien. Aucun
  calendrier n'est configuré, et l'exécution le dit.
- Les mesures ont été faites avec `measure.py` de 18:27 à 18:55, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le
  code final et a donné le résultat que le tableau nomme. Non répété sur la machine Linux :
  l'ouverture d'une page dans un navigateur, pour laquelle elle n'a pas de navigateur, et les deux
  commandes de la section, pour lesquelles aucun des deux clients n'y est connecté à un compte.
- Non exécuté : un client sous Linux, deux préparations de la bibliothèque standard en même temps,
  le plugin installé depuis GitHub, une soumission à un annuaire, et sur le Mac les 11 tests nommés
  plus haut, qui ont tourné sous Linux.

### Publication de la 0.1.14

Publié le 2026-12-04 : le commit `72ba3d5` avec l'étiquette `v0.1.14` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.14 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux (`research/2026-12-04-clients/publication/`) :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.14 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 10.5 secondes, la compilation 9.3 secondes. Le premier démarrage de la commande installée a pris 14.7 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. La commande installée fait 1,733,984 octets, 88 de plus que le build dans le checkout. Cela n'a pas été examiné.
- Les étapes de la section pour les assistants avec la commande installée, par son entrée standard : `rusterpret mcp . --port 0` dans un dossier vide, avec le cache de ce premier démarrage. Elle a répondu à `initialize` aussitôt en tant que 0.1.14 et a listé les 11 outils, avec `run`, `get` et `evaluate` parmi ceux qui ne font pas que lire, et `about` a nommé une adresse sur un port choisi par le système. Après `write` de `index.rs` avec `let total: i32 = "42";`, `get` de `/` a répondu 500 avec `error[E0308]: mismatched types` à `index.rs:2:22`, de même qu'une requête en HTTP. Après le `write` corrigé, les deux ont répondu 200 avec `<h1>Rusterpret</h1><p>Total: 42</p>`, et une requête avec `Host: rebound.example` a reçu 403.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.13, l'a remplacé par la 0.1.14 en 9.6 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard et a affiché son adresse au bout de 14.9 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.13 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.14. 29.3 secondes au total, 9.3 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 14.6 secondes, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `72ba3d5` avec l'étiquette `v0.1.14` : la commande installée a servi son `examples/vorgaenge/` avec A-101 et A-103 pour `/vorgaenge?status=offen`, et `cargo test` a réussi à sa première exécution, avec 111 réussis et 2 ignorés, en 87.3 secondes, parmi eux le test de la durée de vie maximale d'une session. Il a tourné une fois.
- Avant que l'entrée pour le MCP Registry soit soumise : le README que crates.io a rendu pour la 0.1.14 contient `mcp-name: io.github.LEVOGNE/rusterpret` une fois, suivi de `<`, et `mcp-publisher validate` 1.8.21 a jugé valide le `server.json` de l'étiquette `v0.1.14`. Rien n'a été soumis.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Pas encore pris en charge dans la 0.1.14

Tout ce qui est listé pour la 0.1.13 reste valable. En plus :

- **Un agent n'apprend les types qu'un paramètre peut avoir que par un 501.** Les instructions de
  MCP, le prompt `new-page` et les descriptions des outils ne les nomment pas.
- **Un démarrage qui attend la préparation d'un autre processus attend sans limite** et n'écrit rien
  dans son journal tant qu'il n'a pas le verrou.
- **Aucun client n'a encore tourné sous Linux,** où la préparation prend environ 15 s, et sur le Mac
  Codex 0.174.0 a terminé son premier processus 2.7 s après son `initialize`.
- **Le plugin n'a été installé ni depuis GitHub ni dans Cowork,** et rien n'a été soumis à un
  annuaire.
- **Sur un Mac,** les onze tests ci-dessus n'ont pas tourné, et un port choisi par macOS n'a pas été
  essayé.

### Erreurs de la 0.1.14 et leurs enseignements

- **Une indication décrivait l'opération, pas ce à quoi elle mène.** Depuis la 0.1.2, `readOnlyHint`
  était true pour toute opération qui n'écrit elle-même aucun fichier, aussi pour `run`, `get` et
  `evaluate`, qui exécutent une page qui peut écrire. Rien ne l'a montré jusqu'à ce qu'un client
  décide d'après l'indication et exécute `get` sans demander à une personne. Règle : une indication
  pour un client dit ce qu'un appel peut causer, le code qu'il exécute compris, et elle est vérifiée
  avec un vrai client.
- **Une vérification du nom protégeait l'interface et les formulaires, pas le reste.** Depuis
  l'arrivée de l'interface dans la 0.1.2, les requêtes ordinaires d'un serveur avec l'interface
  active recevaient une réponse sous n'importe quel nom. C'est apparu quand un port par défaut pour
  le registre et le plugin a été envisagé : une valeur par défaut aurait ouvert le dossier à
  quiconque atteint le port. Règle : avant qu'une valeur par défaut ouvre quelque chose que personne
  n'a choisi, on vérifie qui peut l'atteindre, sous quel nom et par chaque voie d'entrée.
- **Une phrase sur un client écrite avant que le client ait tourné.** Le premier brouillon de la
  section demandait au lecteur d'approuver les écritures quand on le lui demanderait. Claude Code,
  dans son mode automatique, n'a rien demandé. Règle : ce que fait un client n'est écrit qu'à partir
  d'une exécution enregistrée de ce client, dans le mode où il a tourné, et pour chaque client à
  part.
- **Un port fixe dans une commande imprimée pour d'autres.** Le brouillon utilisait 8787, qui peut
  être pris et que la machine de la recette n'autorisait pas. Règle : une commande imprimée pour
  d'autres ne prend aucune ressource fixe de la machine.
- **Un modèle de démarrage lent qui retenait un seul message.** Le premier modèle ne retardait que
  la réponse à `initialize`, et Claude Code ouvre avec `server/discover`, il n'a donc vu aucun
  retard. Règle : un modèle de serveur lent retient chaque réponse depuis le premier message du
  client, sur chaque processus que le client lance.
- **Les enregistrements d'un profil en usage portent ce profil.** Des fichiers de la recette
  venaient du profil de Claude Code du propriétaire, et ses propres instructions se voyaient dans la
  réponse de l'assistant, dans le source et le HTML de la page et dans son image. Une recherche de
  noms et de chemins ne l'a pas trouvé. Règle : un enregistrement d'un profil en usage est lu pour
  ce qu'il montre, pas seulement fouillé à la recherche de noms, avant d'entrer dans le dépôt.
- **Un test d'une limite de temps qui vérifiait seulement que la limite était atteinte.** Le test de
  la durée de vie la plus longue d'une session attendait la ligne indiquant que la session avait
  pris fin et vérifiait qu'elle avait disparu. Il ne vérifiait pas quand elle prenait fin, si bien
  que des serveurs qui terminaient une session à la moitié ou au double de sa durée de vie le
  réussissaient, et il attendait le premier aperçu dans la durée de vie, ce qu'une machine occupée
  n'accorde pas. Règle : un test d'une limite de temps borne le moment de l'événement des deux
  côtés, et accepte chaque réponse que la limite permet pendant qu'elle court.

## 0.1.13 (2026-12-04)

La 0.1.13 apporte le playground : `rusterpret playground` sert une page avec un éditeur
pour `index.rs`, un aperçu et le diagnostic du compilateur, et donne à chaque visiteur une session
à lui. Le propriétaire l'a commandé le 2026-12-04, avant toute autre commande ouverte, comme un
playground qu'un lien atteint. Cette version est la partie de cette commande dont on peut montrer
aujourd'hui qu'elle est vraie : le playground sur la machine de la personne qui le démarre. Il
n'écoute que sur `127.0.0.1`, le système d'exploitation ne sépare aucune session d'une autre, et
**il n'existe ni playground public ni lien**. Une machine virtuelle pour chaque session est écrite
et n'a jamais tourné, parce que la machine de test Linux ne peut pas en démarrer. Elle a été développée et testée sous Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Le playground

```console
$ rusterpret playground
rusterpret 0.1.13 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

La page à cette adresse a la source de `index.rs` à gauche et l'aperçu à droite. **Save**, ou
Ctrl+S (Cmd+S sur un Mac), écrit le fichier et recharge l'aperçu. Une page qui ne compile pas, qui
atteint quelque chose que Rusterpret ne sait pas exécuter ou qui échoue à l'exécution affiche ce que
le serveur a répondu à la place de l'aperçu, sous l'un de quatre titres. **Reset** demande une fois,
puis termine la session et en démarre une nouvelle. Une session qui s'était terminée est remplacée
au prochain enregistrement, avec la source que le visiteur a à l'écran, et la page dit que la
session s'était terminée et que ce qui était stocké est perdu. Elle ne donne aucune raison, parce
qu'elle apprend seulement que la session n'est plus là ; le playground écrit la raison dans son
journal.

La page avec laquelle une session commence est `examples/playground/index.rs` : trois dossiers à
traiter, chacun avec un bouton qui le marque comme fait par un formulaire, conservé dans un fichier
de la session. Le libellé du bouton est une constante de la page. Un test et le README parcourent
avec elle la commande du 2026-12-04 : un dossier clos dans une session reste clos quand le libellé
est changé et enregistré, et un deuxième visiteur commence sans rien de clos.

La page est construite à partir des fichiers par lesquels commence chaque projet du propriétaire,
et n'apporte rien de l'extérieur : aucune bibliothèque, aucune police, aucune requête vers une autre
machine. Son script et sa feuille de style ont été réduits à ce que cette page utilise.

### Une session est un Rusterpret à elle

- **Une session est un processus : `rusterpret mcp` sur un dossier à elle.** Le playground le
  démarre et appelle ses opérations avec `tools/call` par son entrée et sa sortie standard. L'autre
  choix était un serveur avec un port et un jeton pour chaque session. L'entrée standard n'a besoin
  ni de l'un ni de l'autre, la session se termine quand le playground se termine, parce que son
  entrée se ferme, et ce qui passe du playground à une session est une paire de flux d'octets. Un
  processus enfant est une telle paire, une connexion vers une machine virtuelle aussi, donc le
  même code parle aux deux. Une session répond à un appel à la fois.
- **Le playground construit lui-même chaque réponse.** D'une session, il prend des données, le
  résultat d'une opération, et jamais une réponse toute faite. Il transmet le statut, le corps, un
  type de média seulement s'il fait partie de la liste que le serveur utilise lui-même, et sept
  en-têtes par leur nom : `Location`, `Allow` et les cinq en-têtes `X-Rusterpret-`. Un `Location`
  n'est transmis que s'il est un chemin sur la session, précédé du préfixe de l'aperçu. Une session
  dont quelqu'un aurait pris le contrôle ne peut donc envoyer ni un en-tête de son choix ni un
  script à l'adresse de l'éditeur.
- **Un visiteur est un jeton dans un en-tête.** `POST /.rusterpret/playground/session` ouvre une
  session et renvoie son jeton, 16 octets de la source aléatoire du système, et
  `POST /.rusterpret/playground/reset` la termine et en ouvre une nouvelle. La page garde le jeton
  dans le stockage de session de son onglet et l'envoie comme `Authorization: Bearer`. Il n'y a pas
  de cookie, donc aucune requête ne porte une session sans la connaître, et un deuxième onglet est
  un deuxième visiteur.
- **Les opérations d'une session sont l'interface qui existe.** Avec le jeton,
  `/.rusterpret/api/<operation>` répond comme l'API HTTP d'un serveur, avec les mêmes onze
  opérations, arguments, résultats et types d'erreurs, et `/.rusterpret/mcp` parle MCP en HTTP
  pour la session. La page du playground utilise `read`, `write` et `describe` de cette façon et
  n'a aucun accès propre. Dans le programme, le serveur MCP ne contient plus de serveur : il
  contient quelque chose qui répond à une opération et nomme le dossier servi, et un serveur et une
  session en sont chacun un.

### L'aperçu

- **Un aperçu est nommé par une clé à lui,** pas par le jeton :
  `/.rusterpret/preview/<key>/<address of the page>`. Qui voit l'adresse d'un aperçu, dans un
  journal ou dans un `Referer`, n'a pas la session. Le journal du playground montre quatre
  caractères d'une clé.
- **Chaque réponse d'un aperçu est en sandbox.** Elle porte
  `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'` et un
  `frame-ancestors` qui nomme l'éditeur, et le cadre de la page a le même `sandbox`. Le navigateur
  donne à un tel document une origine à lui, quelle que soit l'adresse d'où il vient, donc le
  script de la page d'un visiteur ne peut pas lire le stockage de l'éditeur, où se trouve le jeton.
  Chaque réponse du port des aperçus la porte, aussi une 404 hors des aperçus et la réponse à une
  requête qui n'a pas pu être lue, comme un formulaire de plus de 64 KiB (413) ou un en-tête trop
  grand (431). À une seule adresse, un chemin sous `/.rusterpret/preview/` la reçoit, dans la
  mesure où la ligne de requête est arrivée.
- **Deux origines, ou une seule adresse.** Par défaut, les aperçus viennent d'un deuxième port, une
  deuxième origine : le port de l'éditeur ne répond à aucun aperçu, et le port des aperçus ne
  répond à rien d'autre. `--one-address` sert les deux sur un seul port, pour un endroit qui n'offre
  qu'un seul port. Alors seule la sandbox sépare un aperçu de l'éditeur, et le playground le dit au
  démarrage.
- **Une page dans un aperçu fait des liens relatifs.** L'aperçu se trouve sous un préfixe, donc
  `href="/x"` le quitte et reçoit 404. Le playground réécrit un `Location` et rien dans un corps.
  Un nom d'hôte pour chaque session laisserait une page faire ses liens comme elle veut. Cela
  demande un nom et un certificat génériques et se décide avec un hébergeur.

### Qui reçoit une réponse, et pendant combien de temps

- **Le playground écoute sur `127.0.0.1` et n'a aucune option pour une autre adresse.** `Host` doit
  être `127.0.0.1` ou `localhost` avec le port, ou un nom donné avec `--host`, prévu pour un proxy
  sur la même machine. Un autre nom reçoit 403 et une phrase qui nomme `--host`.
- **Une requête qui ouvre, réinitialise ou utilise une session ne nomme aucune origine
  étrangère :** pas de `Origin`, l'un des noms connus, ou n'importe quelle origine quand le
  navigateur dit lui-même que la requête est de même origine (`Sec-Fetch-Site: same-origin`), ce
  qu'un proxy qui réécrit `Host` laisse de l'adresse que le visiteur a tapée. `cross-site` et
  `same-site` sont refusés. Un aperçu reçoit sa réponse par sa seule clé, parce qu'un document en
  sandbox n'a pas d'origine à nommer.
- **Limites :** 8 sessions à la fois (`--sessions`), et un visiteur au-delà reçoit 503 avec le type
  `busy`. Une session se termine après 600 secondes sans usage (`--idle`), après 3,600 secondes
  dans tous les cas (`--lifetime`), et quand un appel à elle prend plus de 120 secondes
  (`--call-limit`), ce qui est plus qu'une analyse et l'attente d'un verrou ne peuvent prendre
  ensemble. Pour terminer une session, le playground tue son processus, ferme lui-même la connexion
  vers elle et supprime son dossier, donc une session qui garde son extrémité ouverte ne peut pas
  faire attendre une requête. Un seul fil termine les sessions. Il dort jusqu'à la première
  échéance qu'il connaît et jamais plus longtemps que la limite d'appel, donc un appel qui commence
  pendant qu'il dort est terminé à sa propre échéance.
- **Dans une session s'appliquent les limites d'une requête et d'une analyse,** comme dans tout
  Rusterpret avec l'interface active : 100,000,000 pas, 1,000 appels imbriqués, 4 MiB de pile et
  64 MiB de tas pour une exécution, 30 secondes pour une analyse, des fichiers seulement sous le
  dossier de la session, un environnement vide pour le compilateur. Un test écrit onze tentatives
  de sortir dans la page d'un visiteur alors qu'existent un deuxième visiteur et un fichier
  extérieur : un fichier extérieur et la source de la voisine, chacun à la compilation et à
  l'exécution, un module extérieur, un lien qui mène dehors, l'environnement à la compilation et à
  l'exécution, une connexion sortante, une boucle sans fin et de la mémoire sans fin. Dix reçoivent
  le statut et le type d'erreur qu'elles ont dans un serveur avec `--api`, `option_env!("HOME")` ne
  trouve rien, et ensuite les deux sessions montrent l'exemple intact et le fichier extérieur est
  inchangé.

### La frontière qui est écrite et n'a pas tourné

La commande nomme ce dont un playground derrière un lien a besoin : une isolation par le système
d'exploitation, un environnement d'exécution préparé et en lecture seule, une session en mémoire,
des ressources bornées et aucun réseau sortant. Les vérifications ci-dessus ne sont rien de cela.
Elles ont été faites pour qu'un programme qui écrit des pages pour vous ne puisse pas lire ce que
vous ne lui avez pas montré, et une erreur dans l'interpréteur ou dans le front-end du compilateur
serait une erreur avec les droits de l'utilisateur qui a démarré le playground. L'analyse d'une
page est bornée en temps et en rien d'autre.

Une deuxième frontière est donc écrite. Avec `--machine`, `--kernel` et `--image`, et `--memory` et
`--processors`, chaque session est une machine virtuelle : le playground écrit un plan pour
Firecracker avec le noyau, l'image comme périphérique racine en lecture seule, la taille de la
mémoire, le nombre de processeurs, un périphérique vsock et aucun périphérique réseau, démarre un
Firecracker par session avec `--no-api` et ce plan, et atteint la session en se connectant au
socket Unix de la machine et en envoyant `CONNECT 1024`. Son interface a été lue dans les documents
de Firecracker 1.18.0 et non écrite de mémoire. Dans l'invité, un premier processus de 79 lignes
(`guest/`, un paquet à lui avec les crates `vsock` et `nix`, parce que la bibliothèque standard n'a
ni socket vsock ni `mount`) monte `/proc` et deux systèmes de fichiers en mémoire de 64 MiB chacun,
attend l'unique connexion et la donne à `rusterpret mcp` comme entrée et sortie standard, en tant
qu'utilisateur sans droits. Quand la session se termine, il termine la machine. `guest/image.py`
construit l'image à partir du programme, des bibliothèques auxquelles il est lié, des sources de la
bibliothèque standard et de la bibliothèque préparée : 559 MB de fichiers dans un squashfs de
167 MB, construit en 12 secondes.

**Rien de cela n'a tourné dans une machine virtuelle.** L'utilisateur sous lequel les agents
travaillent sur la machine de test Linux n'a pas le droit d'ouvrir `/dev/kvm`. Ce qui a tourné : le
premier processus a été construit, l'image a été construite et listée, et un test démarre le
playground avec un substitut de Firecracker, un script qui ne fait que rester en vie, pendant que le
test écoute là où Firecracker écouterait, répond `OK` et transmet les octets à une vraie session.
Cela montre que le plan, la connexion et la fin d'une session s'accordent. Cela ne montre pas que
Firecracker fait ce que disent ses documents, que l'invité démarre, ce que coûte une machine, ni
qu'elle arrête une seule attaque. `research/2026-12-04-playground/border.txt` contient chaque
fichier téléchargé avec sa somme de contrôle, ce qui a été lu et ce qui n'est pas vérifié.

### Tests

106 tests, treize de plus que dans la 0.1.12 :

- `a_session_of_the_playground_keeps_what_its_page_stored_and_runs_a_changed_page` parcourt la
  commande : un dossier clos par le formulaire, le libellé du bouton changé, le dossier toujours
  clos, un deuxième visiteur avec la page intacte. Les fonctions de l'exemple sont aussi compilées
  dans le test et répondent de même en natif.
- `the_playground_shows_the_diagnostic_of_a_page_and_runs_it_again_after_the_correction`.
- `a_reset_ends_a_session_and_starts_a_fresh_one`,
  `a_session_ends_when_it_was_not_used_for_the_idle_time`, `a_session_ends_at_its_longest_lifetime`
  et `the_playground_takes_no_more_sessions_than_it_was_started_for`.
- `the_playground_keeps_the_application_and_the_previews_apart` et
  `a_playground_at_one_address_serves_the_previews_there_and_sandboxes_them` : quel port répond à
  quoi, les en-têtes de chaque type de réponse, les noms et les origines qui sont refusés.
- `an_agent_drives_a_session_of_the_playground_through_the_api_and_both_ways_of_mcp`.
- `a_request_that_cannot_be_read_gets_the_headers_of_the_door_it_reached` : 40 requêtes que le
  serveur ne peut pas lire, sur les deux ports et à une seule adresse, chacune vérifiée pour son
  statut et sa `Content-Security-Policy` entière.
- `a_session_behind_a_machine_starts_from_a_plan_without_a_network_device_and_is_reached_over_its_socket`
  et `a_call_that_hangs_ends_its_session_at_the_call_limit_also_when_the_idle_time_is_longer`, avec
  le substitut décrit plus haut. Ils sont ignorés sur tout système autre que Linux. Le second donne
  à deux sessions un invité qui cesse de répondre, avec un temps sans usage de 60 secondes et une
  limite d'appel de 2 secondes, et exige que chaque session se termine entre la limite d'appel et
  1.5 seconde après elle, une fois pour le premier appel d'une session et une fois pour un appel qui
  commence après que le fil qui termine les sessions s'est endormi.
- `a_page_of_a_visitor_reaches_nothing_outside_its_session`, les onze tentatives décrites plus
  haut.

`command_line_rejects_bad_invocations` a reçu les options du playground. Un nouveau domaine du
pilotage des tests, `playground-page`, exécute le script de la page dans Node contre un vrai
playground et un substitut du document qui compte les entrées de l'historique de l'onglet, et dans
un deuxième playground avec une durée de vie de 3 secondes : 40 vérifications. Avec le script du
premier modèle, 9 des 35 vérifications qu'il avait alors échouent, et avec le script de `d8a8cfd`
les 2 qui vérifient le texte de l'avis après la fin d'une session, comme décrit dans les erreurs
plus bas. Deux domaines de plus vérifient le format et le lint du paquet de l'invité.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py` le 2026-12-04, après le
même démarrage de la machine que les chiffres de la 0.1.1 à la 0.1.12, sur le commit `aa1e014`, dont
le code est le code publié à part le numéro de version, en deux passages : de 14:08 à 15:27,
pendant qu'un autre projet de la machine compilait et testait avec une charge allant jusqu'à 54, et
de 15:40 à 16:15, à une charge de 0.4 à 3.5, pour les quatre phases dont les premières exécutions ne
permettaient pas de comparaison. Le benchmark, les premiers démarrages et les phases `pause` et
`pages` ont tourné en alternance contre `rusterpret` 0.1.12 tel qu'installé depuis crates.io. Les
chiffres se trouvent dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode et les deux passages,
et la sortie brute des deux passages est dans `research/2026-12-04-playground/measure/`.

- **Le playground :** une session démarre en 8 ms environ, et son premier aperçu, qui prépare la
  page dans un processus d'analyse neuf de la session, prend 71 à 74 ms. Un aperçu inchangé prend
  0.51 ms en médiane, 0.12 à 0.13 ms de plus que la même page depuis `serve`, et un enregistrement
  jusqu'à ce que l'aperçu le montre 24.2 à 29.5 ms, 0.6 à 2.3 ms de plus qu'un enregistrement et un
  `GET` depuis `serve` dans la même exécution. Une session occupe 128 MiB dans ses deux processus
  après son premier aperçu et 142 MiB après 200 enregistrements, donc les 8 sessions qu'un
  playground tient par défaut occupent environ 1.0 GiB.
- **Les pages répondent comme dans la 0.1.12.** Chaque ligne du benchmark a chevauché la plage de la
  0.1.12 ; dans une exécution de la 0.1.13, avec 0.75 processeurs d'autres processus, trois lignes
  après une modification étaient plus hautes. `examples/vorgaenge`, `collections.rs` et
  `integers.rs` étaient plus bas à chaque exécution avec les mêmes pas, ce qui n'a pas été examiné.
  Les quatre voies de l'interface étaient dans les plages de la section de la 0.1.12 ou en dessous.
- **Une installation neuve sous Linux** a pris 52.2 à 62.2 secondes de mise en place unique, contre
  44.9 et 47.5 secondes pour la 0.1.12 dans deux de ses exécutions, avec 25.0 à 30.1 s pour la
  toolchain et 16.6 à 16.9 s pour le premier démarrage. Les premiers démarrages du deuxième passage,
  en alternance avec la 0.1.12, se chevauchent : 13.85 à 14.62 s contre 14.41 à 14.77 s.
- **Le programme est 13.9 pour cent plus grand :** 1,727,504 octets contre 1,516,368 octets pour la
  0.1.12 telle qu'installée. Les fichiers de la page du playground et de son exemple en font 58,721
  octets.
- **Dans le premier passage, la première requête après une modification de la petite page de
  l'interface a pris 22.7 à 33.2 ms en médiane** au lieu de 7 ms environ, dans les trois exécutions
  et par les quatre voies. Côte à côte, les deux programmes ont pris 7.0 à 7.6 ms, et le deuxième
  passage a donné 6.8 à 7.6 ms. Ce qui a ralenti le premier passage n'a pas été trouvé.

### Vérification de la 0.1.13

- 106 tests dans `tests/acceptance.rs`, tous sous Linux, et 2 qui y sont ignorés et que
  `measure.py` exécute : le benchmark et l'exécution d'endurance. 105 d'entre eux démarrent le vrai
  programme et lui parlent en HTTP, par son entrée standard ou à travers un playground, et un garde
  les six langues et l'installateur en phase.
- Chaque nouveau test a été exécuté contre le code qu'il corrige : le test de la page dans Node avec
  le script du premier modèle `b2edcb2`, où 9 de ses 35 vérifications ont échoué, et avec le script
  de `d8a8cfd`, où les 2 vérifications de l'avis ont échoué ; le test des requêtes qui ne peuvent pas
  être lues et celui d'un appel bloqué contre le code de `d8a8cfd`, où les deux ont échoué, le
  second dans 4 exécutions sur 4 (`research/2026-12-04-playground/corrections-with-d8a8cfd.txt`).
- Vérifications indépendantes par l'agent « Rusterpret Debugger » sur le MacBook avec Apple M5 Max
  et macOS 27.0.1, avec Chromium 158.0.8127.108, de l'extérieur comme visiteur et en lisant le code
  (`research/2026-12-04-playground/probe.txt` et `mac/`) :
  - `b2edcb2`, le premier modèle : 18 des 19 vérifications d'un visiteur ont réussi ; le cadre
    revenait à un aperçu terminé après une réinitialisation et après un pas en arrière (la première
    erreur plus bas).
  - `fba5524`, la correction : 19 vérifications sur 19 et les deux tests de l'historique ont réussi.
  - `d8a8cfd`, la première version candidate : 19 vérifications sur 19 et les deux tests de
    l'historique, douze paires d'images contre `fba5524`, les limites en tant que visiteur, trois
    sortes d'erreurs d'une page par l'éditeur, et les 18 réponses de l'interface d'un serveur égales
    à celles de `v0.1.12`. La suite : 94 réussis, 0 échoué, 2 ignorés et 10 laissés de côté par leur
    nom, que l'agent n'exécute pas : les sept qui remplacent un dossier pendant qu'un appel ou une
    lecture s'exécute et trois qui tentent de lire hors du dossier servi ou dans la session d'un
    autre visiteur, parmi lesquels les attaques d'un visiteur. Il a trouvé les trois erreurs plus
    bas que corrige `aa1e014`.
  - `aa1e014`, la vérification de ces corrections : 19 vérifications sur 19 et les deux tests de
    l'historique, un formulaire de 65,537 octets qui a reçu 413 avec la sandbox aux deux portes et à
    une seule adresse, l'avis sans raison après la durée de vie la plus longue, le gardien dans un
    modèle des temps, le test de la page dans Node avec 40 vérifications, et la suite : 94 réussis,
    0 échoué, 4 ignorés, les mêmes 10 laissés de côté.
  - `6a6f779`, la version candidate, dont le code est le code publié : non vérifiée sur le Mac,
    parce que la machine de vérification n'était pas disponible avant la publication. Le dernier état
    vérifié là-bas est `aa1e014` ci-dessus, dont le code ne diffère que par le numéro de version ;
    le test des documents a tourné dans `full` sous Linux.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `6a6f779`, dont le
  code est le code publié, avec `RUSTERPRET_REFERENCE` défini. Exécuté : le format et le lint du
  programme, du paquet de fuzzing et du paquet de l'invité, les 106 tests, les mêmes tests avec la
  bibliothèque standard de macOS interprétée sous Linux (105 réussis, un laissé de côté avec sa
  raison), le test de la page dans Node (40 vérifications), la vérification avec le client officiel
  TypeScript pour MCP (33 vérifications par transport), l'exécution aléatoire profonde avec la
  nouvelle graine 1796398725 et 20,000 tours, trois minutes de fuzzing pour chacune des quatre
  cibles (rien trouvé dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien.
  Sauté : Miri et Loom, parce que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell`
  dans `src/`. Incomplet : rien. Aucun calendrier n'est configuré, et l'exécution le dit.
- Les mesures ont été faites avec `measure.py`, en deux passages, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le
  code final et a donné le résultat que le tableau nomme, parmi elles les 13 lignes du playground.
  Non répété : l'ouverture d'une page dans un navigateur sur la machine Linux, qui n'a pas de
  navigateur pour cela.
- Non exécuté : une session dans une machine virtuelle, sur aucune machine, et sur le Mac les 10
  tests nommés plus haut, qui ont tourné sous Linux.

### Publication de la 0.1.13

Publié le 2026-12-04 : le commit `f11be59` avec l'étiquette `v0.1.13` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.13 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.13 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 10.4 secondes, la compilation 9.1 secondes. Le premier démarrage de la commande installée a pris 14.8 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` depuis un clone neuf : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,727,488 octets, 256 de plus que le build dans le checkout. Cela n'a pas été examiné.
- Le playground de la commande installée, avec deux ports et le cache de ce premier démarrage : sa page a répondu 200. Une nouvelle session a montré dans son aperçu l'exemple avec le bouton `Erledigt`, et sa réponse portait `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors http://127.0.0.1:20015 http://localhost:20015` ; le journal a indiqué 76 ms pour la première préparation de la page dans la session. Après un enregistrement par l'interface de la session qui a changé le libellé du bouton en `Abhaken`, l'aperçu a montré `Abhaken`. Après un enregistrement avec une erreur de type, il a répondu 500 avec `error[E0308]: mismatched types`, puis de nouveau 200 après l'enregistrement qui l'a corrigée. Une deuxième session a montré `Erledigt`. Une réinitialisation a donné un nouveau jeton à la session, et son ancien aperçu a répondu 404.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.12, l'a remplacé par la 0.1.13 en 9.5 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard et a affiché son adresse au bout de 14.5 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.12 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.13. 31.7 secondes au total, 9.4 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 14.7 secondes, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `f11be59` avec l'étiquette `v0.1.13`, n'a pas passé `cargo test` à sa première exécution : 105 réussis, 1 échoué, 2 ignorés, en 80.6 secondes. Le test qui a échoué, `a_session_ends_at_its_longest_lifetime`, démarre un playground dont les sessions durent 2 secondes et attend que le premier aperçu d'une session réponde 200 dans ce délai ; il a répondu autre chose. Ce qu'il a répondu n'est pas connu, parce que le test supprime son dossier avec le journal et que le script de cette vérification n'a gardé que les lignes qui nommaient l'échec. Le même test a ensuite réussi seul 5 fois sur 5, et la suite entière a réussi 5 autres fois sur 5 avec 106 réussis et 2 ignorés, en 64.3 à 64.5 secondes. Dans le build de débogage qu'utilise `cargo test`, la première préparation de la page d'une session a pris de 408 à 571 ms dans un playground démarré seul. Le test passe en premier dans la 0.1.14.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Pas encore pris en charge dans la 0.1.13

Tout ce qui est listé pour la 0.1.12 reste valable. En plus :

- **Un playground pour les autres.** Aucune frontière du système d'exploitation n'a tourné, donc il
  n'existe pas de playground public, et le programme ne peut écouter sur aucune autre adresse que
  `127.0.0.1`.
- **Une session dans une machine virtuelle** est écrite et non vérifiée, comme décrit plus haut.
  N'a pas tourné non plus, nulle part : une source qui fait utiliser à l'analyse de la mémoire ou du
  temps sans fin, parce que sans frontière elle les prendrait à la machine elle-même. Il manque une
  limite du temps processeur sur l'hôte et le jailer de Firecracker, qui demande des droits.
- **Navigateurs.** La page a été ouverte dans Chromium 158 sur macOS. Firefox et Safari ne l'ont
  pas affichée.
- **L'éditeur** est un champ de texte pour l'unique fichier `index.rs`, sans coloration. Une
  indentation faite avec la touche de tabulation n'est pas annulée par l'annulation du navigateur
  dans tous les navigateurs.
- **Une page dans un aperçu qui fait des liens depuis la racine** quitte l'aperçu.
- **Un playground qu'on tue** laisse les dossiers de ses sessions jusqu'à ce que le suivant démarre
  sur le même port. Les sessions elles-mêmes se terminent, parce que leur entrée se ferme.
- **`about` indique à une session le chemin de son dossier** sur la machine du playground.

### Erreurs de la 0.1.13 et leurs enseignements

- **Une boîte de dialogue et un cadre partageaient l'historique de l'onglet.** La page du
  playground fermait une boîte de dialogue en reculant d'un pas dans l'historique, ce qui est la
  façon dont la page dont elle est partie laisse le geste de retour fermer une boîte de dialogue,
  et elle affichait un nouvel aperçu en donnant une nouvelle adresse à son cadre. Un cadre qui
  navigue ajoute une entrée à l'historique de son onglet. Après une réinitialisation, le pas en
  arrière de la boîte de dialogue prenait cette entrée au lieu de la sienne, et le cadre revenait
  à l'aperçu qui venait de se terminer. Après la fin d'une session pour inactivité, le bouton de
  retour du navigateur faisait de même. La machine Linux n'a pas de navigateur : la page avait donc
  été vérifiée en HTTP et en exécutant son script dans Node contre un substitut du document, et ce
  substitut n'avait pas d'historique. L'agent « Rusterpret Debugger » a trouvé les deux dans
  Chromium sur un Mac à la première visite. Règle : une page qui contient un cadre avec des
  documents d'autrui ne construit rien sur l'historique de l'onglet. Un aperçu reçoit un cadre
  neuf pour chaque adresse, une boîte de dialogue n'ajoute aucune entrée, et le substitut du
  document compte les entrées de l'historique, de sorte que le test échoue avec le script tel
  qu'il était. Ce qu'une page fait de l'historique, du focus ou d'un cadre se regarde dans un
  navigateur avant de la montrer à qui que ce soit. La page corrigée a réussi la même visite
  dans Chromium 158 sous macOS, y compris des pas en arrière sur les entrées qu'un formulaire
  avait laissées dans un cadre remplacé. Firefox et Safari restent ouverts.
- **Une session au travail comptait comme inactive.** Le temps sans utilisation était compté à
  partir du début du dernier appel à une session. Un appel plus long que ce temps, une analyse par
  exemple, aurait mis fin à sa propre session. Cela a été trouvé en écrivant un test avec un temps
  d'inactivité d'une seconde, avant qu'une exécution ne le montre. Règle : un temps sans
  utilisation commence quand le travail se termine, et ce qui travaille n'est pas inactif.
- **Un test attendait des fils qui ne pouvaient pas se terminer.** Un test de la seconde
  frontière faisait passer des octets entre un socket et une session dans deux fils à
  l'intérieur de `thread::scope`. Quand une assertion a échoué, le scope a attendu ces fils, qui
  attendaient l'autre extrémité, et l'exécution est restée bloquée au lieu d'échouer. Elle a
  retenu la machine Linux pendant dix minutes peu avant la mesure d'un autre fil de travail et a
  dû être arrêtée à la main. Règle : un fil qui ne se termine que lorsque l'autre côté se
  termine n'est pas lancé dans un scope dont les assertions peuvent échouer, et un nouveau test
  qui lance des processus s'exécute d'abord seul et avec une limite de temps.
- **`std::io::copy` entre un socket et un tube.** Le même test se bloquait pour une seconde
  raison. `std::io::copy` d'un socket Unix vers un tube utilise `splice` sous Linux, et sur la
  machine Linux (noyau 7.0.0-44) le processus qui lisait le tube ne recevait rien tant que la
  copie attendait davantage du socket : il restait dans un sommeil non interruptible, ce que
  montre un programme de 60 lignes (`research/2026-12-04-playground/splice/`). Avec une boucle
  de `read` et `write`, le test réussit. Règle : là où un processus lit un tube alimenté depuis
  un socket, les octets sont transmis avec `read` et `write`, ou bien le processus reçoit le
  socket lui-même, comme le fait le premier processus d'un invité.
- **Une réponse qui ne portait pas les en-têtes de sa porte.** Toute réponse d'un aperçu porte
  une `Content-Security-Policy` avec `sandbox`, et le playground la posait là où il répond à une
  requête. Une requête que le serveur ne peut pas lire, comme un formulaire de plus de 64 Kio, un
  en-tête trop grand ou mal formé, ou une requête qui n'arrive pas à temps, reçoit sa réponse plus
  tôt, là où la connexion est lue, et cette réponse partait avec la politique que tout serveur
  donne à ses propres textes, sans `sandbox`. Un visiteur voyait un cadre bloqué au lieu du 413.
  L'agent « Rusterpret Debugger » l'a trouvé avec un formulaire de 65,537 octets, aux deux portes
  et avec `--one-address`. Règle : ce qui est promis pour toute réponse d'une porte est posé là où
  la porte répond, aussi pour une réponse qui vient avant que la requête ait pu être lue, et un
  test envoie chaque sorte de requête illisible à chaque porte.
- **Un avis nommait une raison que la page ne connaissait pas.** Quand un enregistrement trouvait
  sa session terminée, la page disait que la session n'avait pas servi depuis un moment. La page
  apprend seulement que la session n'est plus là. Elle peut aussi avoir atteint sa durée de vie la
  plus longue ou avoir été terminée par un appel qui a pris trop de temps. L'agent « Rusterpret
  Debugger » l'a vu avec `--lifetime 20` et une lecture toutes les 750 ms. Le playground connaît
  la raison et l'écrit dans son journal. Règle : une page dit ce qu'elle sait. L'avis dit
  maintenant que la session était terminée, et les deux réponses du serveur qui ne nommaient
  qu'une réinitialisation et le temps sans usage nomment toutes les raisons ou aucune.
- **Un gardien dormait au-delà d'une échéance née pendant son sommeil.** Le gardien des sessions
  dormait jusqu'à la première échéance qu'il connaissait : la fin du temps sans usage, la durée de
  vie la plus longue, ou la limite d'appel d'un appel en cours. Un appel qui commençait après qu'il
  s'était endormi posait une échéance avant son réveil, et rien ne le réveillait ; avec les
  valeurs par défaut, un appel bloqué n'était donc vu qu'au bout de 600 secondes au plus, et non
  de 120. Le test de la machine avait un temps sans usage plus court que la limite d'appel, ce qui
  cachait l'erreur. L'agent « Rusterpret Debugger » l'a trouvée dans le code et dans un modèle des
  temps. Règle : un gardien dort au plus jusqu'à la première échéance qui peut naître pendant son
  sommeil, ici la limite d'appel, et un test d'une limite prouve une borne supérieure, avec un
  événement qui ordonne ses étapes au lieu d'une attente.
- **Un test qui revenait tôt comptait comme réussi.** Le test d'une session derrière une machine
  revenait avant sa première assertion sur tout système autre que Linux, et l'exécution de l'agent
  « Rusterpret Debugger » sur macOS l'a compté comme réussi. Règle : un test qui ne peut pas
  s'exécuter sur un système y est marqué comme ignoré, avec sa raison, pour que les nombres disent
  ce qui a tourné.
- **Un test qui a besoin qu'une étape se termine avant un temps fixe pendant que la suite tourne à
  côté.** `a_session_ends_at_its_longest_lifetime` donne 2 secondes à une session et attend son
  premier aperçu dans ce délai. Seul, cet aperçu est préparé en 0.4 à 0.6 seconde dans le build de
  débogage, mais `cargo test` exécute à la fois autant de tests que la machine a de threads, 32 ici,
  et presque tous démarrent des serveurs et des analyses. Dans une exécution sur six dans un clone
  neuf de la 0.1.13 publiée, l'aperçu n'a pas répondu 200. Règle : un test qui a besoin qu'une
  étape se termine avant une limite de temps mesure cette étape sous la charge de la suite
  entière, ou prend la limite d'un événement plutôt que de l'horloge.
- **Une vérification après la publication qui a gardé une ligne d'un échec.** Le script qui a
  exécuté `cargo test` dans le clone neuf a fait passer sa sortie par un filtre pour les lignes du
  résultat, et le test supprime son dossier avec le journal de son playground, si bien que ce
  qu'a répondu l'aperçu quand le test a échoué est perdu. Règle : une vérification garde dans un
  fichier la sortie entière de chaque exécution, et un test qui échoue montre le journal du serveur
  qu'il a démarré.

## 0.1.12 (2026-12-04)

La 0.1.12 applique la règle de la 0.1.11, selon laquelle un chemin est utilisé là où il a été
vérifié, à tout le reste de ce qui vérifie un chemin : les opérations de l'interface pour les
programmes qui lisent, écrivent, déplacent et suppriment des fichiers, la livraison d'un fichier, la
source d'une page, et les fichiers à partir desquels une page est compilée tant que l'interface est
active. Avec le code de la 0.1.11, un dossier remplacé par un lien symbolique entre la vérification
et l'utilisation a mené chacune des 15 opérations d'un nouveau test hors du dossier servi, par
chacune des trois voies de l'interface : 13 ont modifié des fichiers au-dehors et 2 ont répondu avec
un fichier du dehors. Un fichier livré, la source d'une page, un fichier qu'une page inclut, la
réponse de `get` et la taille que donne `describe` suivaient eux aussi un tel remplacement. Comme
chaque lecteur d'un chemin vérifié est désormais lié, une page peut de nouveau créer et déplacer des
liens symboliques tant que l'interface est active, ce que la 0.1.9 à la 0.1.11 refusaient avec
un 501. Un fichier sans extension ne prend plus l'adresse d'un programme du même nom. Cette section
consigne aussi que la 0.1.11 publiée a réussi la vérification sur le MacBook. La 0.1.12 a été
développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### La 0.1.11 sur un Mac, après sa publication

L'agent « Rusterpret Debugger » a vérifié la 0.1.11 publiée, l'étiquette `v0.1.11` sur `29e7cb9`, le
2026-12-04 à partir d'environ 01:33 avec les étapes 1 à 4 sous « Checking a Mac by hand » dans
`CONTRIBUTING.md`, sur le MacBook du propriétaire, qui a affiché `Mac17,6` comme modèle, macOS 27.0.1
(build `26A434`) sur `arm64`, Apple M5 Max, et la toolchain épinglée
(`rustc 1.102.0-nightly 5f4effd57`, LLVM 23.1.5).

- **Trois installations neuves depuis crates.io** avec `measure.py` et la phase `install` : rustup
  a pris 0.8, 1.2 et 0.9 secondes, la toolchain 13.1, 10.7 et 12.9 secondes, `cargo install` 10.5,
  9.4 et 9.7 secondes. Le premier démarrage avec un dossier de cache vide a pris 8.22, 11.11 et 8.08
  secondes, la première requête qui l'a suivi 156.05, 161.39 et 156.13 ms. Les 13,299 réponses,
  4,433 par exécution, avaient toutes le statut, le corps, la version et l'état de préparation
  attendus. La charge moyenne du Mac est restée au-dessus de 0.9 dans chaque exécution : 4.62, 5.05
  et 8.05 après les attentes les plus longues.
- **L'installeur tel qu'un utilisateur l'exécute**, récupéré à l'étiquette et identique octet pour
  octet à `install.sh`, a installé la 0.1.11 dans un répertoire personnel vide en 27.641 secondes. Le
  serveur a affiché `rusterpret 0.1.11 serving hello.rs`, la page a répondu `42`, et après que
  `6 * 7` a été remplacé par `6 * 8`, elle a répondu `48` 11.3 ms après la modification.
- **Les tests :** `cargo test -- --skip swapped --skip climbs` s'est terminé avec 86 réussis, aucun
  échoué, le benchmark et la mesure `endurance` ignorés, et les quatre tests qui remplacent un dossier
  pendant qu'un appel s'exécute laissés de côté, comme convenu, parce que l'agent ne les exécute pas.
  Les tests ont pris 83.61 secondes. Le harnais de l'agent a gardé les ports des serveurs dans une
  plage qui lui est attribuée ; la source et les tests de l'étiquette étaient inchangés.
- **L'exemple de stockage :** les deux `POST` pour A-101 ont répondu 303 avec
  `Location: /vorgaenge?erledigt=A-101`, le fichier contenait A-101 une seule fois, et après un
  redémarrage la liste l'a montrée comme réglée. Avec le dossier `.daten` à `555`, le `POST` pour
  A-102 a répondu 500 avec `Permission denied (os error 13)`, et les six octets du fichier sont
  restés inchangés.

La vérification a trouvé une erreur dans la marche à suivre : elle attendait trois lignes dans chaque
tableau de `install.txt`, et le tableau des requêtes a une ligne pour chacune des deux pages d'exemple
à chaque exécution, six en tout. `CONTRIBUTING.md` le dit désormais. Non exécuté : le benchmark face
à la 0.1.10 sur un Mac au repos, la cinquième étape, que le propriétaire libère, et les quatre tests
qui remplacent un dossier, qui sont laissés à la vérification à la main du propriétaire.

### Les opérations de l'interface utilisent un chemin là où elles l'ont vérifié

L'interface pour les programmes lit, écrit, déplace et supprime des fichiers avec ses opérations
`read`, `write`, `move` et `remove`, par l'API HTTP, par MCP sur HTTP et par MCP sur l'entrée
standard de la même façon. Jusqu'à la 0.1.11, chacune d'elles vérifiait son chemin, en résolvant la
partie de celui-ci qui existe et en s'assurant qu'elle se trouve à l'intérieur du dossier servi et
n'a aucune partie qui commence par un point, puis donnait le même chemin au système, qui le suivait
de nouveau. Désormais, elles prennent le parcours des appels d'une page, `Walk` dans `src/main.rs`,
depuis un descripteur ouvert du dossier servi :

- `read` et `write` parcourent tout le chemin. Un lien en chemin ou à sa fin est lu par le parcours,
  et le fichier est ouvert relativement au dossier ouvert qui contient son dernier nom, avec
  `O_NOFOLLOW` et `O_NONBLOCK`, de sorte qu'un tube nommé placé là à ce moment ne retienne pas la
  requête. Seul un fichier ordinaire est lu.
- `write` crée les dossiers manquants un à la fois : chacun est parcouru et vérifié, et créé dans le
  dossier ouvert au-dessus de lui. Un dossier du chemin qui est un lien vers un dossier est suivi,
  comme avant, et un fichier à la place d'un dossier met fin à l'opération avec l'erreur que donne
  `fs::create_dir_all`, `File exists` pour le dossier du fichier et `Not a directory` au-dessus,
  comme dans la 0.1.11.
- Un chemin qui passe par un lien qui ne mène nulle part est refusé avec un 403, comme dans la
  0.1.11, où la vérification ne pouvait pas résoudre un tel lien : `write` ne crée pas la cible
  manquante d'un lien, et `read`, `move` et `remove` refusent un tel chemin avant de dire qu'un
  fichier manque. Le nouveau chemin de `move` est lui aussi refusé avec un 403 quand c'est un lien
  vers un nom qui commence par un point ou hors du dossier, avant que la source soit examinée, comme
  dans la 0.1.11.
- `move` et `remove` parcourent le dossier qui contient le dernier nom et utilisent le nom
  relativement à lui. Ils ne suivent jamais un lien à la fin d'un chemin : `remove` supprime un lien
  et non ce vers quoi il mène, et `move` refuse un lien, comme avant.
- Ce qui était refusé reste refusé avec un 403 : un chemin qui sort du dossier, un nom qui commence
  par un point, un lien qui mène au-dehors ou vers un tel nom, et tout fichier autre que le fichier
  servi quand un seul fichier est servi. Un chemin avec un fichier à la place d'un dossier est un
  fichier manquant (404) pour `read`, `move` et `remove`, comme avant, et l'ordre dans lequel `move`
  examine ses deux chemins est celui de la 0.1.11.

`an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`
le montre. Il exécute 15 opérations sur des chemins sous `tor`, par chacune des trois voies : la
lecture d'un fichier et d'un lien vers celui-ci, l'écriture d'un fichier existant, d'un nouveau
fichier, d'un fichier dans un nouveau dossier et d'un fichier dans un dossier, le déplacement d'un
fichier dans un dossier, d'un dossier, d'un fichier dans un nouveau dossier, d'un fichier dans le
dossier servi et d'un fichier du dossier servi dans `tor`, et la suppression d'un fichier, d'un lien,
d'un dossier vide et d'un fichier dans un dossier. Avec `RUSTERPRET_GATE` définie, chaque opération
annonce chaque chemin qu'elle a vérifié et attend avant de l'utiliser. Le test exécute chaque
opération une fois sans remplacement, puis une fois pour chaque annonce, et à ce moment il déplace
`tor` ailleurs et met à sa place un lien vers un dossier hors du site, qui contient les mêmes noms
avec d'autres contenus. Il vérifie d'abord l'état : le dossier extérieur avec les noms, les modes,
les contenus et les dates de toutes ses entrées avant et après, et le lien. Puis il vérifie la
réponse : après la dernière vérification, c'est la réponse sans remplacement, et le site, avec le
dossier déplacé à la place de `tor`, contient ce que l'opération laisse sans remplacement ; après une
vérification antérieure, un chemin suivant de l'opération rencontre le lien et est refusé avec
un 403. Quand elle est refusée, le dossier servi contient ce qu'il contenait avant, sauf les dossiers
vides que l'opération a créés sur son chemin avant le remplacement. Il affiche les événements, les
deux états et la réponse à chaque exécution, et que le remplacement est venu à la vérification à
laquelle il était destiné. Sur 153 remplacements, 99 ont été refusés à un chemin suivant et 54 ont
été utilisés là où ils avaient été vérifiés, et rien n'a changé au-dehors. Sans remplacement, les
trois voies répondent de la même façon, et un `read` ne change rien.

Le même test contre le code de la 0.1.11, avec seulement l'annonce ajoutée à la fin de sa
vérification (`research/2026-12-04-interface`), a donné ce résultat par chacune des trois voies :

| Opérations | Après un remplacement, avec le code de la 0.1.11 |
| --- | --- |
| `read` d'un fichier et d'un lien vers celui-ci | a répondu avec le contenu du fichier extérieur |
| `write` d'un fichier existant, d'un nouveau fichier, d'un fichier dans un nouveau dossier et d'un fichier dans un dossier | a écrit les fichiers au-dehors, et y a créé le nouveau dossier |
| `move` d'un fichier dans un dossier, d'un dossier et d'un fichier dans un nouveau dossier | a déplacé les entrées du dossier extérieur à l'intérieur de celui-ci |
| `move` d'un fichier dans le dossier servi et d'un fichier du dossier servi dans `tor` | a déplacé le fichier extérieur dans le dossier servi, et le fichier du dossier servi au-dehors |
| `remove` d'un fichier, d'un lien, d'un dossier vide et d'un fichier dans un dossier | les a supprimés au-dehors |

Sous Linux, la voie d'un système sans chemin lié a de nouveau été forcée avec une compilation qui
cherchait `/proc/self/fdX` et `/.volX` : rien n'a changé au-dehors en 150 remplacements, et la
lecture par un lien s'est terminée par un 500 et le message selon lequel le système de fichiers ne
nomme aucun fichier relativement à un dossier ouvert, parce que le parcours ne peut pas y lire un
lien.

Les deux premières versions candidates de cette version, `b63f9d5` et `e1760f1`, répondaient à neuf
cas autrement que la 0.1.11 sans aucun remplacement, ce que la vérification indépendante a trouvé
(voir « Vérification de la 0.1.12 »). Un tableau de 15 refus dans
`api_is_closed_without_its_switch_its_token_and_its_own_origin` pose désormais chacun d'eux avec la
réponse de la 0.1.11 et vérifie que le dossier est inchangé ensuite, avec les noms, les modes, les
contenus et les dates : des liens qui ne mènent nulle part à la fin et au milieu d'un chemin, un lien
déplacé vers un nom caché, un fichier manquant et un fichier existant déplacés sur un lien qui ne
mène nulle part et sur un lien vers un fichier caché, et un fichier à la place d'un dossier pour
chaque opération. Le même tableau réussit avec la 0.1.11 et échoue avec les deux versions candidates.

### Chaque lecture d'un chemin vérifié

Trois autres endroits vérifiaient un chemin et l'utilisaient plus tard, et aucun d'eux n'était nommé
dans les travaux ouverts de la 0.1.11 :

- **La livraison d'un fichier.** Une adresse est résolue en chemin canonique d'un fichier à
  l'intérieur du dossier servi, et le fichier était ensuite ouvert par ce chemin. Désormais, il est
  ouvert depuis le dossier servi un dossier à la fois avec `O_NOFOLLOW`, et seul un fichier ordinaire
  est livré. Un fichier dont le chemin a changé entre-temps reçoit pour réponse un 404. La taille que
  `describe` donne pour un fichier est lue de la même manière depuis le dossier ouvert qui le
  contient, sans ouvrir le fichier, de sorte qu'un fichier qui ne peut pas être lu a toujours sa
  taille ; un fichier qui n'est plus là répond 404, là où la 0.1.11 donnait 0 octet.
- **La source d'une page,** que le serveur lit à chaque requête pour voir si elle a changé, est lue
  de la même manière.
- **Les fichiers à partir desquels une page est compilée tant que l'interface est active.** Le
  compilateur demande chaque module et chaque fichier inclus, et pour chacun, on vérifiait qu'il se
  trouve à l'intérieur du dossier servi, puis on le lisait par son chemin. Désormais, le chemin est
  parcouru depuis `/` et entre dans le dossier servi par son descripteur ouvert quand il l'atteint,
  comme le fait le chemin absolu d'une page, et le fichier est lu relativement au dossier ouvert. Les
  sources de la bibliothèque standard sont lues comme avant. Sans l'interface, une page est compilée
  à partir des fichiers qu'elle nomme, tels qu'ils sont écrits, comme avant.

`a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
retient chacun d'eux au moment entre la vérification et l'utilisation : le serveur annonce
`read <path>` avant de lire un fichier livré ou la source d'une page quand `RUSTERPRET_GATE_READS`
est définie, et le compilateur annonce les chemins du parcours. Cinq requêtes, chacune avec un
remplacement à chaque annonce : `/tor/datei.txt`, la page `/tor/seite`, une page qui inclut
`tor/datei.txt`, et `get` et `describe` de `/tor/datei.txt` par l'interface. En 6 remplacements,
rien de ce qui se trouve au-dehors n'a été donné en réponse : le fichier n'a pas été trouvé (404, y
compris dans la réponse de `get`), la page n'a pas pu être lue (500), la page qui inclut le fichier
n'a pas compilé quand le remplacement est venu avant que le compilateur le lise et a montré le
fichier de l'intérieur quand il est venu après, et `describe` a répondu 404. Le test exige chaque
annonce qu'il attend et la réponse exacte après chaque remplacement. Avec le code de la 0.1.11 et les
mêmes annonces, 5 des 6 ont répondu avec ce qui se trouve au-dehors : le fichier, la page extérieure,
qui s'est exécutée, le fichier inclus, la réponse de `get`, et sa taille.

Certains chemins sont encore lus par leur nom, et aucun d'eux ne donne un fichier de l'utilisateur à
une page ou à un programme : les sources de la bibliothèque standard, qui se trouvent hors du dossier
servi, là où aucune page ne peut les modifier ; les sources à partir desquelles une page a été
préparée, relues à chaque requête seulement pour voir si elles ont changé ; les noms que liste
`pages`, dont chacun est vérifié par rapport au dossier servi avant d'être montré ; et le dossier
servi lui-même, que chaque requête ouvre par son chemin canonique, puisque ce qui se trouve au-dessus
de lui est hors de portée d'une page.

Qui pourrait faire un tel remplacement ? Un autre programme de l'utilisateur le peut, mais il atteint
les fichiers de toute façon. Une page le pourrait aussi, sans l'interface : dans la 0.1.11, une page
pouvait créer un lien `pub` vers `x/../..` alors que `x` n'existait pas, ce qui était permis parce
que la cible d'un lien qui ne mène nulle part ne peut pas être jugée, puis créer le dossier `x`,
après quoi le lien menait au dossier au-dessus du dossier servi. Une requête pour `/pub/geheim.txt`
vérifiée avant que la page fasse cela livrait alors le fichier `geheim.txt` au-dessus du dossier
servi. `research/2026-12-04-interface/held.py` retient cette requête à la barrière : la 0.1.11 a
répondu avec le fichier extérieur, la 0.1.12 avec un 404. Sans l'interface, la source d'une page peut
lire tout fichier à la compilation, cela ne donnait donc à une page rien qu'elle ne pouvait atteindre
de toute façon. Avec l'interface active, les pages ne pouvaient pas créer de liens dans la 0.1.11, et
c'est cette règle qui les en empêchait.

### Les liens d'une page tant que l'interface est active

La 0.1.9 refusait `symlink` et le renommage d'un lien avec un 501 tant que l'interface est active,
parce qu'un lien d'une page pouvait faire mener hors du dossier un chemin vérifié avant qu'il soit
utilisé. Chaque endroit qui vérifie un chemin l'utilise désormais là où il l'a vérifié : les appels
d'une page, les opérations de l'interface, la livraison d'un fichier, la source d'une page et le
compilateur. La 0.1.12 lève donc la règle. Une page crée et déplace des liens comme en natif. Un lien
vers un nom qui commence par un point ou hors du dossier est toujours refusé à sa création, parce que
sa cible est alors parcourue, et chaque utilisation ultérieure la parcourt de nouveau, y compris pour
un lien qui ne menait nulle part à sa création. Quand un seul fichier est servi, une page ne peut pas
créer de lien du tout, parce qu'elle n'atteint aucun autre nom.

`a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
reproduit le cas de la section ci-dessus avec l'interface active : une requête pour `/pub/geheim.txt`
et la même par `get` de l'interface sont retenues après leur vérification, une page déplace `pub`
ailleurs, crée le lien `pub` vers `x/../..` et le dossier `x`, et répond `Ok(()) Ok(()) Ok(())` comme
en natif. Le test lit le fichier au-dessus du dossier servi par le lien, et les requêtes retenues
répondent 404. `read` de l'interface refuse le chemin avec un 403.
`a_page_reaches_no_hidden_file_while_the_interface_is_on` crée et déplace des liens avec l'interface
active, et refuse un lien vers `.env`. Le test des 24 appels avec un dossier remplacé entre la
vérification et l'utilisation exécute désormais l'appel qui crée un lien avec `--api` comme les
autres, comparé au programme natif à chaque remplacement.

### Un fichier sans extension et un programme du même nom

Une adresse qui nomme exactement un fichier recevait pour réponse ce fichier avant qu'un programme du
même nom soit cherché. Une page qui gardait ses données dans un fichier `doppelt` à côté de
`doppelt.rs` perdait son adresse `/doppelt` au profit de ce fichier, comme l'a trouvé un test de la
0.1.9. Désormais, un programme répond à son adresse même quand un fichier sans extension porte le
même nom, comme il le fait quand un fichier `.html` le porte. La réponse nomme le fichier dans
`X-Rusterpret-Hidden`, le journal dit que le programme a la priorité, `pages` liste le fichier sans
adresse et avec `hidden_by`, et `describe` le nomme dans `hides`. Le fichier n'a pas d'autre
adresse : un navigateur ne l'obtient donc pas tant que le programme est là ; l'interface le lit
toujours. Un fichier dont le nom contient un point n'est pas concerné : `/about.html` et
`/notes.txt` livrent le fichier comme avant.

La raison est l'adresse de la page : elle est `/doppelt` parce que la page est `doppelt.rs`, et un
fichier que la page peut écrire elle-même ne devrait pas lui enlever cette adresse en silence, pas
plus que les données d'une page ne devraient atteindre un navigateur qui demande la page.

### Tests

93 tests, trois de plus que dans la 0.1.11 :

- `an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`,
  `a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
  et `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
  sont décrits plus haut.

Modifiés : `api_is_closed_without_its_switch_its_token_and_its_own_origin` pose les 15 refus décrits
plus haut et demande par `describe` la taille d'un fichier de mode 000, qu'il laisse de côté avec sa
raison quand les tests tournent avec les droits de root ;
`a_page_reaches_no_hidden_file_while_the_interface_is_on` attend que des liens soient créés et
déplacés ; le test des 24 appels avec un dossier remplacé entre la vérification et l'utilisation
compare l'appel qui crée un lien avec le programme natif aussi avec `--api` ;
`folder_serves_pages_files_and_programs` place un fichier `calc` à côté de `calc.rs`, et
`pages_lists_what_answers_and_follows_no_link_to_a_folder` attend que `/README` exécute `README.rs`.
Les processus d'analyse d'un serveur avec l'interface active, qui démarrent avec un environnement
vide, gardent `RUSTERPRET_GATE` et `RUSTERPRET_GATE_READS` afin qu'un test puisse les retenir.

L'auxiliaire qui demande si le système nomme un dossier ouvert, que trois tests appellent en même
temps, utilisait un dossier par processus de test. Le 2026-12-04, sur une machine occupée, un appel
a supprimé le dossier d'un autre, et
`remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` a échoué
avec `NotFound` dans l'auxiliaire après que ses deux cas eurent répondu comme ils le devaient.
L'auxiliaire utilise désormais un dossier à lui pour chaque appel.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py`, trois exécutions
chacun, sauf la phase `pause` avec 15 démarrages par ligne et la phase `pages` avec une exécution
par version, le 2026-12-04 entre 10:07 et 10:56, après le même démarrage de la machine que les
chiffres de la 0.1.1 à la 0.1.11, sur le commit `3f7f65c`, dont le code est le code publié. Le
benchmark, les premiers démarrages et les phases `pause` et `pages` ont tourné en alternance avec
`rusterpret` 0.1.11 tel qu'installé depuis crates.io. Pour les quatre voies de l'interface et pour
une installation neuve, les chiffres de la 0.1.11 sont ceux de sa propre section, mesurée sur une
machine au repos. La mesure `endurance` et les phases `written` et `long` n'ont pas été exécutées.
Cette fois, la machine était occupée : les tests, le fuzzing et Miri de deux autres projets ont
tourné toute la matinée, et une attente d'une machine au repos de 08:00 à 10:07 n'en a trouvé
aucune. D'autres processus ont utilisé 0.05 à 1.33 processeur pendant les exécutions du benchmark et
0.12 à 2.08 pendant celles de l'interface, et 10 des 19 attentes de `measure.py` d'une charge
inférieure à 0.9 ne l'ont pas atteinte. Les chiffres sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec
leur méthode.

- **Une installation neuve sous Linux** a pris 44.9 et 47.5 secondes de mise en place unique dans
  deux exécutions et 102.5 secondes dans la première, qui a commencé sous une charge de 4.75, contre
  41.8 à 43.4 pour la 0.1.11. Ensuite, la première requête après un démarrage du serveur prend 30.1
  à 31.6 ms pour `examples/calculator.rs` et 49.5 à 50.7 ms pour la page et le module de
  `examples/vorgaenge`, une requête inchangée 0.28 à 0.30 ms et 0.38 à 0.46 ms, et la première
  requête après une modification 6.5 à 7.4 ms et 23.3 à 24.3 ms, comptée depuis la fin de
  l'enregistrement, avec un client en Python.
- **Une requête d'une page préparée prend quelques microsecondes de plus.** À chaque requête, le
  serveur ouvre le dossier servi, puis la source de la page relativement à lui : un `openat`, un
  `close` et un `lseek` de plus que la 0.1.11, comptés avec `strace`. Une requête d'une page
  préparée de 7 lignes a pris 0.179 à 0.206 ms de médiane contre 0.144 à 0.198 ms, et sa requête la
  plus rapide se situait 6 à 16 µs au-dessus de celle de la 0.1.11 dans chaque paire d'exécutions.
- **Pour le reste, les pages répondent aussi vite que dans la 0.1.11, dans les plages des
  exécutions.** La première requête après une modification du programme de 196 lignes a pris 36.69 à
  37.18 ms contre 37.36 à 40.29 ms, et `fib(27)` 32.51 à 34.19 ms contre 33.89 à 34.57 ms. La
  première requête d'un processus neuf était plus haute dans une exécution, celle qui avait le moins
  d'autre charge, et la première requête après une modification d'un module dans les deux exécutions
  qui ont rencontré 0.59 et 0.61 processeur d'autres processus. `math.rs` a pris 3.43 à 3.47 ms
  contre 3.33 à 3.38 ms avec les mêmes pas ; côte à côte, la 0.1.11 installée et le code de la
  0.1.11 et de la 0.1.12, tous deux compilés de la même façon, y ont répondu sans ordre qui suive le
  code.
- **Les quatre voies de l'interface :** dans la première exécution, avec 0.12 processeur d'autres
  processus, chaque ligne restait dans la plage de la section de la 0.1.11 ou au plus 0.006 ms
  au-dessus pour une page inchangée et 0.38 ms après une modification. Les deux autres exécutions
  ont rencontré 1.67 et 2.08 processeurs et étaient plus hautes.
- **Le programme est plus gros de 2.2 pour cent :** 1,520,104 octets contre 1,487,272 octets pour la
  0.1.11 telle qu'installée. Le premier démarrage avec un dossier de cache vide prend 14.64 à 14.78
  s jusqu'à l'affichage de l'adresse, contre 14.07 à 14.80 s.

### Vérification de la 0.1.12

- 93 tests dans `tests/acceptance.rs`, tous sous Linux. 92 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur.
- Vérification indépendante de la première version candidate `b63f9d5` par l'agent « Rusterpret
  Debugger » sur la machine Linux, en HTTP et par la lecture du code, face à `8aa9c5d`, dont le code
  est celui de la 0.1.11 : deux faux succès sans aucun remplacement, `describe` d'un fichier de mode
  000 avec 0 octet au lieu de 4, et `write` par un lien vers un fichier manquant, qui a créé ce
  fichier là où la 0.1.11 refusait avec un 403, et cinq réponses avec un autre statut : un lien
  déplacé vers un nom caché (400 est devenu 403), un fichier manquant déplacé sur un lien qui ne mène
  nulle part (403 est devenu 404), un fichier existant déplacé sur celui-ci (403 est devenu 400), la
  lecture d'un lien qui ne mène nulle part (403 est devenu 404), et un fichier à la place d'un
  dossier pour `read`, `move` et `remove` (404 est devenu 500). Les sept répondent désormais comme
  dans la 0.1.11. L'agent a lu le code à la recherche d'endroits qui vérifient encore un chemin et
  l'utilisent par son nom, que la section ci-dessus liste, et a trouvé que les trois nouveaux tests
  ne comparaient pas le dossier servi après un refus, n'exigeaient pas la réponse exacte après un
  remplacement et ne comparaient pas le dossier extérieur dans le test d'un lien qu'une page crée ;
  les trois le font désormais. L'agent n'a pas exécuté les tests qui remplacent un dossier, parce que
  les ports qu'il peut utiliser ne comprennent pas les ports libres que prennent les tests.
- Vérification delta de la deuxième version candidate `e1760f1` par le même agent : les deux faux
  succès et les cinq statuts répondent comme dans la 0.1.11, de même que les 22 cas de sa première
  matrice et les exemples. Il a trouvé deux autres réponses de `move` qui différaient sans
  remplacement : sur un lien vers un fichier caché, un fichier existant donnait 400 et un fichier
  manquant 404, là où la 0.1.11 refusait le nouveau chemin avec un 403. Elles répondent désormais
  comme dans la 0.1.11. Il a aussi trouvé que le test des lectures n'exigeait pas que le
  remplacement vienne à la lecture à laquelle il était destiné ; les deux tests qui font un
  remplacement l'exigent désormais.
- Chaque nouveau cas a été exécuté contre le code qu'il corrige : les opérations de l'interface
  contre le code de la 0.1.11 avec seulement l'annonce ajoutée, où les 15 opérations ont toutes
  atteint l'extérieur par chacune des trois voies ; les lectures contre le code de la 0.1.11 avec les
  mêmes annonces, où 5 des 6 ont répondu avec ce qui se trouve au-dehors ; la page qui crée un lien
  pendant qu'une livraison est retenue, sans l'interface, contre la 0.1.11, qui a livré le fichier
  extérieur ; et la voie d'un système sans chemin lié, forcée dans une compilation qui cherchait des
  chemins qui n'existent pas.
- Des vérifications indépendantes par l'agent « Rusterpret Debugger », sur le MacBook avec Apple M5
  Max et macOS 27.0.1, les sept tests qui remplacent un dossier pendant qu'un appel ou une lecture
  s'exécute étant laissés de côté, comme convenu, parce que l'agent ne les exécute pas :
  - `3f7f65c`, la troisième version candidate, dont le code est le code publié : 85 tests ont
    réussi, le test des documents a échoué parce que les traductions n'étaient pas encore faites, et
    2 ont été ignorés. Les 15 refus de l'interface ont répondu comme sous Linux, et un fichier de
    mode 000 avait 4 octets dans `describe`. Les 70 réponses de `files.rs` étaient identiques au
    Rust natif octet pour octet, et les 24 appels de la page de la frontière ont répondu comme le
    programme natif avec et sans `--api`.
  - `714fb6c`, la version candidate de la publication : `cargo test` s'est terminé avec
    86 tests réussis, aucun échec et 2 ignorés.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `714fb6c`, dont
  le code est le code publié, avec `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du
  programme et du paquet de fuzzing, les 93 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (92 réussis, un laissé de côté avec sa raison), la
  vérification avec le client TypeScript officiel pour MCP (33 vérifications sur chaque
  transport), l'exécution aléatoire approfondie avec la nouvelle graine 1796380184 et 20,000 tours, qui
  exécute chaque page de la relecture, trois minutes de fuzzing pour chacune des quatre cibles (rien
  trouvé dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien. Omis : Miri
  et Loom, parce que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`.
  Incomplet : rien. Aucune planification n'est en place, et l'exécution le dit.
- Les mesures ont été exécutées avec `measure.py`, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final et a donné le résultat que nomme le tableau. Une ligne n'a pas été répétée : l'ouverture
  d'une page dans un navigateur, parce que le navigateur de cette machine n'a pas le droit d'ouvrir
  des adresses locales.

### Publication de la 0.1.12

Publié le 2026-12-04 : le commit `6b6a426` avec l'étiquette `v0.1.12` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.12 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.12 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 10.4 secondes, la compilation 8.6 secondes. Le premier démarrage de la commande installée a pris 15.0 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` depuis un clone neuf : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,516,368 octets, 3,736 de moins que le build dans le checkout. Cela n'a pas été examiné.
- Les nouveaux appels avec la commande installée, avec `--api` : une page qui a créé un lien symbolique vers `about.html`, l'a déplacé et a lu le fichier à travers lui a répondu `Ok(()) Ok(()) Ok(556)`, et `about.html` fait 556 octets. À côté de `doppelt.rs`, un fichier `doppelt` a laissé l'adresse `/doppelt` au programme, qui a répondu `7` avec `X-Rusterpret-Hidden: doppelt`, et le journal a indiqué `note: doppelt.rs takes precedence over doppelt`.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.11, l'a remplacé par la 0.1.12 en 9.6 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard et a affiché son adresse au bout de 20.2 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.11 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.12. 38.9 secondes au total, 9.0 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 15.1 secondes, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `6b6a426` avec l'étiquette `v0.1.12`, a passé `cargo test` avec 93 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Pas encore pris en charge dans la 0.1.12

Tout ce qui est listé pour la 0.1.11 reste valable. En plus :

- **Un fichier dont le chemin a changé entre la vérification et la livraison** reçoit pour réponse un
  404, y compris quand le nouveau chemin mène à un fichier à l'intérieur du dossier servi.
- **`move` peut remplacer un fichier** qui apparaît à son nouveau chemin entre la vérification et le
  renommage, parce que la bibliothèque standard n'a pas de renommage qui refuse de remplacer un
  fichier. Le fichier remplacé se trouve à l'intérieur du dossier servi. La 0.1.11 faisait de même.
- **Sur un système de fichiers sans chemin lié,** l'interface ne lit ni n'écrit par un lien et
  répond 500, là où la 0.1.11 le faisait.
- **Les tests qui remplacent un dossier pendant qu'un appel s'exécute,** quatre de la 0.1.11 et les
  trois nouveaux, n'ont pas tourné sur un Mac.

### Erreurs de la 0.1.12 et leurs enseignements

- **Un endroit d'un genre a été corrigé, les autres n'ont pas été cherchés.** La 0.1.11 a lié les
  appels d'une page et nommé les opérations de l'interface comme travaux ouverts. La livraison d'un
  fichier, la source d'une page et le compilateur vérifiaient un chemin et l'utilisaient plus tard de
  la même manière, et personne ne les avait nommés. Ils sont apparus quand la décision sur les liens
  a demandé quels lecteurs un lien d'une page pouvait mener au-dehors. Règle : quand un genre d'erreur
  est corrigé, chaque endroit de la même forme est cherché dans le code, ici chaque vérification d'un
  chemin suivie d'une utilisation du même chemin, et chacun est corrigé ou nommé comme travail ouvert.
- **Une règle qui protégeait une vérification faible l'a cachée.** Le 501 pour les liens tant que
  l'interface est active empêchait les pages d'exploiter trois endroits qui vérifiaient un chemin et
  l'utilisaient plus tard, et ces endroits sont restés tels quels. Règle : une restriction qui
  protège une vérification faible est consignée avec la vérification qu'elle protège, comme travail
  ouvert sur cette vérification.
- **Une vérification qui ne peut pas juger ce qui n'existe pas encore.** Un lien dont la cible
  n'existe pas est permis à sa création, et un dossier créé plus tard peut le mener au-dehors. Seule
  l'utilisation d'un chemin peut être jugée. Règle : une frontière est vérifiée à chaque utilisation,
  par l'objet qui est utilisé.
- **Une nouvelle manière de faire vérifiée contre des attaques, pas contre les anciennes réponses.**
  Les deux premières versions candidates ont réussi chaque test qui remplace un dossier et
  répondaient pourtant à neuf cas ordinaires autrement que la 0.1.11 : des liens qui ne mènent nulle
  part ou vers un fichier caché, un fichier à la place d'un dossier, un fichier qui ne peut pas être
  lu. La vérification par le chemin avait donné ces réponses comme effet de bord, et personne ne les
  avait consignées. Règle : quand la manière de résoudre un chemin est remplacée, les réponses de la
  version précédente pour les cas limites d'un chemin sont reprises dans un tableau et comparées
  avant les tests d'attaque, et un test d'un refus vérifie aussi que rien n'a changé.
- **Une sortie attendue décrite au lieu d'être copiée.** Les étapes pour un Mac attendaient trois
  lignes dans chaque tableau de `install.txt`. Le tableau des requêtes a deux lignes par exécution.
  Règle : la sortie attendue dans une marche à suivre est reprise d'une exécution réelle.
- **Une mesure laissée démarrer seule.** La mesure de cette version devait démarrer à 04:12, dans un
  créneau calme convenu avec le reste du travail de la machine, par un processus que le travail sur
  la publication avait laissé derrière lui en s'arrêtant pour attendre. Le processus s'est terminé
  avec lui, et rien n'a été mesuré. La mesure a tourné à 10:07, sur une machine occupée. Règle : qui
  attend une exécution à lui reste avec elle jusqu'à sa fin, et un créneau calme est utilisé par
  celui qui mesure, pas par une minuterie.

## 0.1.11 (2026-12-04)

La 0.1.11 comble l'écart entre la vérification d'un chemin et son utilisation. Jusqu'à la 0.1.10,
chaque appel d'une page qui prend un chemin vérifiait la frontière du dossier servi à ce chemin, puis
donnait le même chemin au système, qui le suivait de nouveau. Un dossier du chemin remplacé
entre-temps par un lien symbolique menait l'appel hors du dossier servi : avec le code de la 0.1.10,
20 des 22 appels ont atteint des fichiers au-dehors après un tel remplacement, et 17 des 21 avec
l'interface pour les programmes active. Désormais, chaque chemin est parcouru depuis un descripteur
ouvert du dossier servi, un dossier à la fois, sans suivre de lien que le parcours n'a pas lu
lui-même, et le dernier nom est utilisé relativement au dossier ouvert qui le contient. Le parcours
corrige aussi une erreur silencieuse : `fs::symlink_metadata` d'un lien qui pointe vers lui-même
répondait `FilesystemLoop`, là où le Rust natif donne le lien. Une page peut désormais changer son
dossier de travail et fixer les dates d'un fichier. Une vérification sur un Mac a trouvé deux autres
différences, qui sont corrigées : sous macOS, `fs::canonicalize` accepte un fichier suivi de `/`, et
une barre oblique finale suit un lien là où Linux ne le fait pas. Cette section consigne aussi que la
0.1.10 publiée a réussi la vérification sur le MacBook. Les opérations de l'interface pour les
programmes sont inchangées. La 0.1.11 a été développée et testée sous Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### La 0.1.10 sur un Mac, après sa publication

L'agent « Rusterpret Debugger » a vérifié la 0.1.10 publiée, l'étiquette `v0.1.10` sur `f6ded2a`, le
2026-12-03 à partir d'environ 22:29 avec les étapes sous « Checking a Mac by hand » dans
`CONTRIBUTING.md`, sur le MacBook du propriétaire, qui a affiché `Mac17,6` comme modèle, macOS 27.0.1
(build `26A434`) sur `arm64`, Apple M5 Max avec 18 processeurs logiques et 64 GiB de mémoire, et la
toolchain épinglée (`rustc 1.102.0-nightly 5f4effd57`).

- **Trois installations neuves depuis crates.io** avec `measure.py` et la phase `install` : rustup
  a pris 1.1, 2.1 et 1.0 secondes, la toolchain 20.2, 21.6 et 18.3 secondes, `cargo install` 10.4,
  7.7 et 9.5 secondes, 31.7, 31.4 et 28.8 secondes au total. Le premier démarrage avec un dossier de
  cache vide a pris 8.07, 8.09 et 8.04 secondes, la première requête qui l'a suivi 158.80, 164.97 et
  159.31 ms. Les 13,299 réponses, 4,433 par exécution, avaient toutes le statut, le corps, la version
  et l'état de préparation attendus. La charge moyenne du Mac est restée au-dessus de 0.9 dans chaque
  exécution : 6.39, 5.11 et 5.02 après les attentes les plus longues.
- **L'installeur tel qu'un utilisateur l'exécute**, récupéré à l'étiquette et identique octet pour
  octet à `install.sh`, a installé la 0.1.10 dans un répertoire personnel vide en 23.234 secondes. Le
  serveur a affiché son adresse au bout de 8.687 secondes, la page a répondu `42` au bout de
  8.846 secondes, et après que `6 * 7` a été remplacé par `6 * 8`, elle a répondu `48` 12 ms après
  le début de la modification.
- **Les tests :** `cargo test` s'est terminé avec le code de sortie 0 : 88 réussis, aucun échoué, le
  benchmark et la mesure `endurance` ignorés, en 91.788 secondes avec la compilation. Le harnais de
  l'agent a gardé les ports des serveurs dans une plage qui lui est attribuée ; la source et les
  tests de l'étiquette étaient inchangés. Le test d'un dossier remplacé après avoir été ouvert a
  affiché `bound true` et `Err(NotADirectory)` avec le statut 200 pour la cible à l'intérieur du
  site et pour celle hors de celui-ci, les deux cibles ont gardé chaque entrée avec son nom, sa
  taille et sa date, le lien est resté, et le dossier déplacé était vide. Les événements montrent
  l'ordre du Mac : `zwei` a été listé et vidé avant `x.txt` et `tief`.
- **L'exemple de stockage :** les deux `POST` pour A-101 ont répondu 303 avec
  `Location: /vorgaenge?erledigt=A-101`, le fichier contenait A-101 une seule fois, et après un
  redémarrage la liste l'a montrée comme réglée. Avec le dossier `.daten` à `555`, le `POST` pour
  A-102 a répondu 500 avec `Permission denied (os error 13)`, et le fichier était inchangé octet
  pour octet.

Non exécuté : le benchmark face à la 0.1.9 sur un Mac au repos, la cinquième étape, que le
propriétaire libère.

### Un chemin est utilisé là où il a été vérifié

Chaque appel d'une page qui prend un chemin passe désormais par un seul parcours, `Walk` dans
`src/main.rs`. Il part d'un descripteur du dossier servi, qu'une requête ouvre une seule fois, du
dossier de travail de la page, ou du dossier ouvert que nomme un appel (`fstatat` d'une entrée d'un
listage). Il prend le chemin un nom à la fois :

- Un dossier en chemin est ouvert relativement au dossier qui le précède, avec `O_NOFOLLOW` et
  `O_DIRECTORY`, sous Linux avec `O_PATH` et sous macOS avec `O_EXEC`, de sorte qu'un dossier
  qu'une page a le droit de traverser mais pas de lire puisse être parcouru, comme nativement.
- Un lien en chemin n'est pas suivi par le système. Le parcours le lit par un chemin lié à son
  dossier ouvert et continue avec sa cible : relativement à ce dossier, ou depuis la racine pour une
  cible absolue. Au bout de 40 liens, il répond `FilesystemLoop`, comme le fait Linux.
- `..` remonte par le dossier ouvert. Au dossier servi lui-même, il le quitte, ce qui est reconnu au
  périphérique et à l'inode du dossier, et un chemin qui se termine au-dehors est refusé comme avant.
  Un parcours qui est remonté est vérifié une fois de plus à sa fin : depuis le dossier qu'il a
  atteint, en remontant jusqu'au dossier servi. Un dossier qu'un autre programme déplace hors du
  dossier servi pendant qu'une page y travaille ne peut pas être quitté vers le haut.
- Le dernier nom est donné au système relativement au dossier ouvert qui le contient : `openat`,
  `fstatat`, `mkdirat`, `unlinkat` et `renameat` par `std::fs::Dir`. Là où la bibliothèque standard
  n'a pas d'appel de ce genre, pour une modification des permissions, un dossier avec un mode, un
  lien symbolique ou physique et la lecture d'un lien, l'appel prend un chemin qui nomme le dossier
  ouvert lui-même : `/proc/self/fd/<descriptor>/<name>` sous Linux et
  `/.vol/<device>/<inode>/<name>` sous macOS. Sur un système de fichiers qui n'offre ni l'un ni
  l'autre, ces appels se terminent par un 501, de même qu'un chemin qui passe par un lien.
- Un appel qui suit le dernier lien, comme `fs::read` ou `fs::metadata`, le résout dans le parcours,
  puis utilise le nom avec `O_NOFOLLOW` ou son équivalent. Si un lien y apparaît entre-temps, le
  parcours recommence.
- Deux endroits donnent encore au système un chemin plus long, et aucun n'utilise un fichier par
  celui-ci : `fs::canonicalize` demande au système la graphie du chemin que le parcours a atteint,
  qui sous macOS est la graphie que garde le dossier, et ne la garde que si elle se trouve à
  l'intérieur du dossier servi et nomme le fichier que le parcours a trouvé, par son périphérique et
  son inode ; `remove_dir_all` garde les chemins des dossiers qu'il liste pour trouver le listage du
  niveau au-dessus, comme depuis la 0.1.9.

Les règles de la 0.1.10 restent : un chemin qui se termine hors du dossier servi, un lien qu'une page
crée et qui mènerait au-dehors, et, avec l'interface active, un nom caché, sont refusés avec un 501
et le chemin que la page a donné. Qu'une entrée d'un listage soit cachée se décide désormais aussi
par le dossier ouvert.

`a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` le
montre. La page `tests/programs/border.rs` a 24 appels sur des chemins sous `tor` : la lecture, un
chemin avec `..`, un chemin absolu, l'écriture, la création, l'ajout en fin de fichier, les
métadonnées d'un fichier et d'un lien, un listage et les métadonnées de ses entrées, un chemin
canonique, les permissions, la lecture et la création d'un lien, un lien physique, la création et la
suppression de dossiers, la suppression, le renommage et la copie d'un fichier, `remove_dir_all`, un
changement du dossier de travail et les dates d'un fichier. Avec `RUSTERPRET_GATE` définie, le
serveur annonce chaque chemin qu'il a vérifié et attend avant de l'utiliser. Le test exécute chaque
appel une fois sans remplacement, puis une fois pour chacune de ces annonces, et à ce moment il
déplace `tor` ailleurs et met à sa place un lien vers un dossier hors du site, qui contient les mêmes
noms avec d'autres contenus. Il le fait avec et sans `--api`, compare chaque réponse avec le même
appel du programme natif sur un dossier non remplacé, et affiche les événements, le dossier extérieur
avant et après, le dossier déplacé et la réponse de chaque exécution. Rien ne change au-dehors.
Après la dernière vérification d'un appel, la réponse est la réponse native et le dossier déplacé
contient ce que l'appel natif y laisse, comme si l'appel était venu juste avant le remplacement.
Après une vérification antérieure d'un appel avec deux chemins, le chemin suivant rencontre le lien
et est refusé avec un 501.

Le même test contre le code de la 0.1.10, avec seulement l'annonce ajoutée à la fin de sa
vérification, a donné ce résultat pour les 22 appels qu'il prend en charge
(`research/2026-12-03-border/swap-with-0.1.10.txt`) :

| Sans l'interface | Avec l'interface active |
| --- | --- |
| 13 appels ont modifié le dossier extérieur : l'écriture, la création, l'ajout en fin de fichier, les permissions, un lien, un lien physique, deux sortes de création d'un dossier, la suppression d'un dossier et d'un fichier, le renommage, la copie, et `remove_dir_all`, qui y a supprimé des entrées | 11 appels ont modifié le dossier extérieur : les mêmes sans la création d'un lien, qui est refusée tant que l'interface est active, et sans `remove_dir_all`, qui a tenté d'y supprimer le dossier et n'a été arrêté par le système que parce qu'il n'était pas vide |
| 7 appels ont répondu avec ce qui se trouve au-dehors : la lecture de trois façons, la taille du fichier, un listage, les tailles de ses entrées et un chemin canonique qui nommait le dossier extérieur | 5 appels ont répondu avec ce qui se trouve au-dehors : la lecture de trois façons, la taille du fichier et le chemin canonique |
| `symlink_metadata` et `read_link` d'un lien ont donné des réponses qui ne permettent pas de distinguer les deux dossiers | le listage et ses entrées ont été refusés comme cachés, parce que la vérification d'une entrée relisait son chemin |

Avec l'interface active, 17 appels ont atteint l'extérieur : les 11 qui y ont modifié quelque chose,
les 5 qui ont répondu avec ce qui s'y trouve, et `remove_dir_all`, qui a tenté d'y supprimer le
dossier.

Un second test, `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it`,
change le dossier de travail d'une page en `tor/unter`, déplace `tor` hors du site à ce moment, et
laisse la page lire `../datei.txt`. La réponse est un 501 avec le chemin. Sans la vérification à la
fin d'un parcours qui est remonté, la page lisait le fichier dans le dossier qui avait été déplacé
au-dehors.

Sous Linux, la voie d'un système sans chemin lié a été forcée avec une compilation qui cherchait
`/proc/self/fdX` et `/.volX` : rien n'a changé au-dehors, les cinq appels qui ont besoin d'un chemin
lié et chaque appel dont le chemin passe par un lien se sont terminés par un 501, y compris un chemin
qui a rencontré le dossier remplacé, et un listage après le remplacement avec le 501 de la 0.1.10
(`research/2026-12-03-border/swap-without-a-bound-path.txt`).

### Un lien qui pointe vers lui-même

`fs::symlink_metadata` et `fs::read_link` décrivent un lien et ne le suivent pas. Jusqu'à la 0.1.10,
la vérification de la frontière suivait un lien jusqu'à son terme pour voir où il mène, y compris
pour ces appels, et un lien qui pointe vers lui-même terminait cette vérification avec
`FilesystemLoop`, que la page recevait comme réponse du système. Le Rust natif donne les métadonnées
du lien. Le nouveau cas 32 de `tests/programs/files.rs` l'a trouvé pour `fs::symlink_metadata` ; avec
le code de la 0.1.10, c'est la seule réponse de ce cas qui diffère. Désormais, la vérification suit
le lien comme avant, mais un lien qui ne peut pas être résolu jusqu'à son terme ne change plus la
réponse d'un appel qui ne le suit pas.

### Une barre oblique finale

Un nom avec une barre oblique à sa fin n'est désormais jamais donné au système. Linux et macOS le
traitent différemment, et la comparaison native sur les deux systèmes l'a trouvé
(`research/2026-12-03-border`) : quand le dernier nom avant la barre oblique est un lien, macOS le
suit pour chaque appel de la comparaison, de sorte que `rmdir` de `link/` supprime le dossier que
nomme le lien, `mkdir` de `link/` crée la cible manquante du lien, et `rename` de `link/` renomme ce
dossier. Linux ne le suit jamais à cet endroit : il répond `NotADirectory` pour `rmdir` et `rename`
et `AlreadyExists` pour `mkdir`. Donné au système avec sa barre oblique, le nom aurait permis à macOS
de suivre un lien que le parcours n'avait pas lu. Le parcours suit désormais lui-même un tel lien sur
un Mac et jamais sous Linux, et l'interpréteur donne les erreurs de chaque système pour une barre
oblique après un fichier, après un nom manquant et après un lien : `mkdir` de `file/` répond
`NotADirectory` sous macOS et `AlreadyExists` sous Linux, la création de `new/` avec `File::create`
répond `NotFound` sous macOS et `IsADirectory` sous Linux. Un nouveau cas de `files.rs` exécute 36
appels de ce genre sur les deux systèmes et compare chaque réponse et l'état du dossier ensuite avec
le programme natif. L'agent « Rusterpret Debugger » a exécuté les mêmes appels en programme natif
sur le MacBook ; une compilation qui appliquait les règles de macOS sous Linux a donné les mêmes
états du dossier pour les 36 appels et les mêmes réponses pour 34 ; les deux autres, `unlink` d'un
dossier et d'un lien vers un dossier, ne diffèrent que par l'erreur que donne le noyau :
`IsADirectory` sous Linux, `PermissionDenied` sous macOS.

### Un chemin canonique sous macOS

Sur un Mac, `fs::canonicalize` de `file.txt/` donne le chemin du fichier, là où Linux répond
`NotADirectory`. L'agent « Rusterpret Debugger » l'a trouvé sur la version candidate `d787ef8`, qui
a répondu `NotADirectory` sur le MacBook avec le statut 200. `realpath` sous macOS est une boucle de
sa bibliothèque C, pas un appel du noyau (`stdlib/FreeBSD/realpath.c` dans la Libc d'Apple) : il
saute les parties vides et `.`, et `..` retire la dernière partie qu'il a résolue, y compris après un
fichier. Sur un Mac, le parcours pour `fs::canonicalize` fait désormais de même : `file/` et
`file/.` nomment le fichier, `file/..` son dossier, et `file/x` est `NotADirectory`. Dix chemins de
plus de `files.rs` le vérifient sur les deux systèmes.

### Le dossier de travail et les dates d'un fichier

`std::env::set_current_dir` change le dossier de travail de la page pour le reste de la requête. Il
doit se trouver sous le dossier servi, est tenu comme dossier ouvert, et les chemins relatifs partent
de là, y compris pour `fs::canonicalize` et `std::env::current_dir`. La requête suivante repart du
dossier servi, comme un programme natif démarre dans le dossier où il est lancé.

`File::set_times` et `File::set_modified` fixent les dates par le fichier ouvert : `futimens` sous
Linux, où une date peut être omise (`UTIME_OMIT`) ou fixée au présent (`UTIME_NOW`), et
`fsetattrlist` sous macOS, que la bibliothèque standard de macOS utilise pour les dates de
modification, d'accès et de création. Sous Linux, la date de création d'un fichier ne peut pas être
fixée, de sorte qu'une page de macOS interprétée sous Linux reçoit `Unsupported` pour celle-ci.

Un nouveau cas de `files.rs` compare les deux avec le Rust natif : deux dates avec des nanosecondes,
une date antérieure à 1970, des dates fixées par un fichier ouvert seulement en lecture, un ensemble
de dates vide, et une page qui passe dans un dossier, y lit et y écrit, remonte avec `..`, échoue à
passer dans un fichier et dans un dossier manquant, et revient.

### Tests

90 tests, deux de plus que dans la 0.1.10 :

- `a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` et
  `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it` sont décrits plus
  haut.

`tests/programs/files.rs` a trois cas de plus, comparés deux fois avec le Rust natif comme les
autres : 32, avec un dossier qui peut être traversé mais pas lu, des chaînes de liens, un lien vers
lui-même, des barres obliques finales, des permissions par un lien, un dossier avec un mode sous un
lien et un chemin absolu qui quitte le dossier servi et y revient ; 33, les dates d'un fichier et le
dossier de travail ; 34, les 36 appels avec une barre oblique finale. Le cas 25 a dix chemins de
plus pour `fs::canonicalize`.

`rust_outside_the_scope_is_reported` utilisait `std::env::set_current_dir` comme appel non pris en
charge. Il utilise désormais `std::os::unix::fs::chown`, qui reçoit toujours pour réponse un 501.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py`, trois exécutions
chacun, sauf la phase `pause` avec 15 démarrages par ligne et la phase `pages` avec une exécution
par version, le 2026-12-03 entre 23:34 et 00:02 du jour suivant, après le même démarrage de la
machine que les chiffres de la 0.1.1 à la 0.1.10, sur le commit `e5d4f0e`, dont le code est le code
publié. Le benchmark, les premiers démarrages et les phases `pause` et `pages` ont été exécutés en
alternance avec `rusterpret` 0.1.10 tel qu'installé depuis crates.io. Pour les quatre voies de
l'interface et pour une installation neuve, les chiffres de la 0.1.10 sont ceux de sa propre
section. La mesure `endurance` et les phases `written` et `long` n'ont pas été exécutées. Les autres
processus ont utilisé 0.04 à 0.09 processeur pendant chaque exécution qui les compte. Les chiffres
sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **Une installation neuve sous Linux** demande 41.8 à 43.4 secondes de mise en place unique, contre
  42.2 à 42.6 pour la 0.1.10. Ensuite, la première requête après un démarrage du serveur prend 29.5
  à 30.1 ms pour `examples/calculator.rs` et 47.9 à 49.6 ms pour la page et le module de
  `examples/vorgaenge`, une requête inchangée 0.28 à 0.29 ms et 0.39 à 0.51 ms, et la première
  requête après une modification 6.2 à 6.3 ms et 22.4 à 22.7 ms, comptés depuis la fin de
  l'enregistrement, avec un client en Python.
- **Les pages répondent aussi vite que dans la 0.1.10 ou plus vite, dans la limite de l'écart entre
  deux compilations.** Une requête d'une page préparée de 7 lignes a pris 0.144 à 0.165 ms contre
  0.174 à 0.194 ms, la première requête après une modification du programme de 59 lignes 8.09 à 8.17
  ms contre 8.26 à 8.37 ms, une affaire déjà stockée 0.415 à 0.420 ms contre 0.477 à 0.507 ms, et le
  démarrage, les autres premières requêtes après une modification, la limite de pas et le stockage
  d'une nouvelle affaire ont pris autant de temps que dans la 0.1.10. `fib(27)` a pris 33.47 à 33.78
  ms contre 32.36 à 33.37 ms, et `numbers.rs` et `math.rs` se situaient un peu plus haut avec les
  mêmes pas. Côte à côte, le code de la 0.1.10 et le code de la 0.1.11, compilés chacun depuis un
  crate empaqueté, ont exécuté `fib(27)`, `math.rs`, `integers.rs` et `numbers.rs` aussi vite l'un
  que l'autre, ou plus vite avec la 0.1.11 ; depuis la copie de travail, `math.rs` se situait 2.2
  pour cent plus haut avec la 0.1.11. La 0.1.10 installée a exécuté `fib(27)` plus vite que chaque
  compilation de son propre code faite sur cette machine : la différence suit la compilation et non
  le code.
- **Les quatre voies de l'interface** prennent autant de temps que dans la section de la 0.1.10, sur
  les seize lignes.
- **Le programme est 3.1 pour cent plus gros :** 1,487,232 octets contre 1,442,272 octets pour la
  0.1.10 telle qu'installée. Le premier démarrage avec un dossier de cache vide prend 14.34 à
  14.70 s jusqu'à l'affichage de l'adresse, contre 14.40 à 14.56 s.

### Vérification de la 0.1.11

- 90 tests dans `tests/acceptance.rs`, tous sous Linux. 89 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur.
- Chaque nouveau cas a été exécuté contre le code qu'il corrige : le test d'un dossier remplacé entre
  la vérification et l'utilisation, contre le code de la 0.1.10 avec seulement l'annonce ajoutée, où
  20 des 22 appels ont atteint l'extérieur sans l'interface et 17 des 21 avec elle ; le test d'un
  dossier déplacé hors du dossier servi, sans la vérification d'un parcours qui est remonté, où la
  page a lu le fichier au-dehors ; le cas 32 de `files.rs`, contre le code de la 0.1.10, où
  `fs::symlink_metadata` d'un lien vers lui-même différait ; la voie d'un système sans chemin lié,
  forcée dans une compilation qui cherchait des chemins qui n'existent pas ; et les règles de macOS
  pour une barre oblique finale, forcées dans une compilation sous Linux, qui a donné 34 des 36
  réponses natives du MacBook, les deux autres étant l'erreur du noyau lui-même.
- Des vérifications indépendantes par l'agent « Rusterpret Debugger », sur le MacBook avec Apple M5
  Max et macOS 27.0.1 :
  - `d787ef8`, la première version candidate : 64 des 66 réponses de `files.rs` identiques au Rust
    natif, les deux autres le chemin canonique de `file.txt/` sous macOS, une erreur silencieuse de
    la version candidate (voir « Un chemin canonique sous macOS »). Un programme de l'agent a
    montré sur APFS que `mkdir`, `symlink`, `link`, `fchmodat` et `readlink` par
    `/.vol/<device>/<inode>/<name>` atteignent le dossier qui a été ouvert, y compris après qu'il a
    été renommé, et que `O_EXEC` ouvre un dossier qui peut être traversé mais pas lu. Une lecture du
    code a trouvé qu'un lien était encore lu par son chemin là où aucun chemin lié n'existe, qu'un
    nom gardait sa barre oblique finale, et que `..` depuis un dossier déplacé hors du dossier servi
    n'était pas vérifié ; les trois sont corrigés.
  - Les 36 appels avec une barre oblique finale en programme natif, qui ont montré que macOS suit un
    lien avant la barre oblique.
  - `b802c8f` : les 70 réponses de `files.rs`, les cas 0 à 34 deux fois, identiques au Rust natif
    octet pour octet, parmi elles les cas 25, 32, 33 et 34 avec l'état du dossier après chacun des
    36 appels ; `unlink` d'un dossier a répondu `PermissionDenied` des deux côtés. 86 tests ont
    réussi, avec les trois tests d'un dossier remplacé laissés de côté par l'agent, et les 24 appels
    de la page de la frontière ont répondu comme le programme natif avec et sans `--api`, avec
    `bound true`.
  - `9e42947`, la version candidate de la publication : 86 tests ont réussi, aucun n'a échoué et 2
    ont été ignorés, parmi eux le test des documents, et la page de la frontière a répondu comme le
    programme natif sans remplacement, avec `bound true`. L'agent a laissé de côté les quatre tests
    qui remplacent un dossier pendant qu'un appel s'exécute, y compris quand ils lui ont été
    demandés, parce qu'il ne reproduit pas le remplacement d'un chemin pendant un accès en cours à un
    fichier. Ces quatre tests n'ont pas tourné sur un Mac pour la 0.1.11.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `9e42947`, dont
  le code est le code publié, avec `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du
  programme et du paquet de fuzzing, les 90 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (89 réussis, un laissé de côté avec sa raison), la vérification
  avec le client TypeScript officiel pour MCP (33 vérifications sur chaque transport),
  l'exécution aléatoire approfondie avec la nouvelle graine 1796341570 et 20,000 tours, qui exécute
  chaque page de la relecture, trois minutes de fuzzing pour chacune des quatre cibles (rien trouvé
  dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien. Omis : Miri et Loom,
  parce que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`. Incomplet :
  rien. Aucune planification n'est en place, et l'exécution le dit.
- Les mesures ont été exécutées avec `measure.py` sur `e5d4f0e`, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final et a donné le résultat que nomme le tableau, y compris le formulaire envoyé par l'API HTTP et
  la nouvelle page qui change son dossier de travail. Une ligne n'a pas été répétée : l'ouverture
  d'une page dans un navigateur, parce que le navigateur de cette machine n'a pas le droit d'ouvrir
  des adresses locales.

### Publication de la 0.1.11

Publié le 2026-12-04 : le commit `29e7cb9` avec l'étiquette `v0.1.11` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.11 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.11 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 17.6 secondes, la compilation 12.3 secondes. Le premier démarrage de la commande installée a pris 19.8 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` depuis un clone neuf : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,487,272 octets, 40 de plus que le build dans le checkout. Cela n'a pas été examiné.
- Les nouveaux appels avec la commande installée : une page qui a changé son dossier de travail pour `daten`, y a lu un fichier et a fixé sa date de modification a répondu `true eins 1000000000` ; une page qui lisait `../outside.txt` a répondu avec un 501 et `which lies outside the served folder` ; une page qui appelait `std::os::unix::fs::chown` a répondu avec un 501 et le nom de la fonction.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.10, l'a remplacé par la 0.1.11 en 9.0 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard et a affiché son adresse au bout de 17.5 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.10 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.11. 33.1 secondes au total, 8.8 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 16.8 secondes, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `29e7cb9` avec l'étiquette `v0.1.11`, a passé `cargo test` avec 90 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Pas encore pris en charge dans la 0.1.11

Tout ce qui est listé pour la 0.1.10 reste valable, sauf le changement du dossier de travail et des
dates d'un fichier, auxquels la 0.1.11 répond. En plus :

- **Un système de fichiers sans chemin lié.** Là où ni `/proc/self/fd` ni `/.vol` ne nomme un
  dossier ouvert, une modification des permissions, un dossier avec un mode, un lien symbolique ou
  physique, la lecture d'un lien et chaque chemin qui passe par un lien se terminent par un 501. Sous
  Linux, `/proc` est là ; sur un Mac, `/.vol` a été essayé sur le volume APFS du MacBook, et un
  volume d'un autre système de fichiers sur un Mac n'a pas été essayé.
- **Un dossier déplacé hors du dossier servi par un autre programme** pendant qu'une page le tient
  ouvert, comme dossier de travail ou comme listage, reste utilisable pour cette requête par les
  noms qui se trouvent sous lui, comme dans un programme natif. En remonter est refusé.
- **Les quatre tests qui remplacent un dossier pendant qu'un appel s'exécute n'ont pas tourné sur
  un Mac.** Sur le MacBook, le parcours a été vérifié par les 35 cas de `files.rs`, les 36 appels
  avec une barre oblique finale, la page de la frontière sans remplacement, et un programme qui a
  utilisé `/.vol/<device>/<inode>/<name>` après un renommage (voir « Vérification de la 0.1.11 »).
- **La date de création d'un fichier** ne peut être fixée que sur un Mac.
- **Une chaîne de liens** est suivie jusqu'à 40 liens, la limite de Linux, y compris sur un Mac,
  dont le noyau s'arrête après 32 (`MAXSYMLINKS` dans ses en-têtes). Ceci est lu, pas exécuté : une
  chaîne de 33 à 40 liens donnerait une réponse sur un Mac là où le Rust natif donne
  `FilesystemLoop`.

### Erreurs de la 0.1.11 et leurs enseignements

- **Une frontière vérifiée à un moment et utilisée à un autre.** Depuis la 0.1.6, une page ne
  pouvait atteindre que les fichiers sous son dossier, et les tests le montraient pour chaque chemin
  qui mène au-dehors. Aucun d'eux ne changeait un dossier entre la vérification et l'utilisation, et
  avec le code de la 0.1.10, un remplacement à ce moment laissait sortir 20 des 22 appels. L'écart
  était connu et listé sous « Open work », mais seulement comme une possibilité ; le test qui fait
  le remplacement a montré ce qu'il atteint. Règle : une vérification qui protège une ressource se
  fait sur le même objet que celui qui est utilisé ensuite, ici le dossier ouvert, et un test d'une
  telle vérification change l'état entre la vérification et l'utilisation.
- **Le noyau n'est pas le seul à résoudre un chemin.** La première version candidate donnait le nom
  au système avec sa barre oblique finale, en se fiant à Linux, qui ne suit jamais un lien à cet
  endroit ; macOS le fait. Et `realpath` sous macOS est une boucle de la bibliothèque C avec ses
  propres règles. Les deux n'ont été trouvés que sur le Mac. Règle : ce que le parcours remet au
  système ne porte aucune partie que le système résoudrait lui-même, et pour une fonction de la
  bibliothèque C qui fait plus d'un appel du système, la source de cette bibliothèque sur chaque
  cible est lue avant qu'elle soit imitée.
- **Une vérification d'une plateforme demandée à la fin.** Les tests qui remplacent un dossier
  étaient la preuve que l'ordre de travail demandait sous Linux et sur un Mac. L'agent qui vérifie
  le Mac les a laissés de côté à chaque version candidate et, quand ils lui ont été demandés à la
  dernière, a dit qu'il ne reproduit pas le remplacement d'un chemin pendant un accès en cours à un
  fichier. Règle : ce qu'une vérification sur une plateforme peut et ne peut pas exécuter est
  convenu dès la première version candidate, et une vérification que personne ne peut y exécuter
  est nommée comme ouverte avant que la publication soit préparée.
- **Une vérification qui suivait ce qu'elle devait seulement décrire.** La vérification de la
  frontière suivait un lien jusqu'à son terme aussi pour des appels qui décrivent le lien, et
  transformait un lien vers lui-même en erreur du système. Règle : une vérification qui refuse un
  chemin laisse inchangée la réponse de l'appel lui-même partout où elle laisse passer le chemin.

## 0.1.10 (2026-12-03)

La 0.1.10 lit chaque branche que prend la bibliothèque standard parce qu'elle est préparée avec
`--cfg miri`, dans `std`, `core`, `alloc` et les crates à partir desquelles elles sont construites, et
juge chacune d'après ce qu'une page peut voir. L'une d'elles donnait un résultat faux sans erreur, et
elle est corrigée : 148 fonctions de la bibliothèque portent `#[track_caller]` uniquement pour Miri,
de sorte qu'une panique à l'intérieur d'une opération atomique avec un ordre mémoire invalide, ou à
l'intérieur de `offset_from` pour un type de taille nulle, nommait la ligne de la page au lieu de la
ligne de la bibliothèque. Une seconde erreur silencieuse est corrigée aussi : depuis la 0.1.0, le
serveur coupait chaque ligne d'une page qui commençait comme l'une des deux notes du hook de panique
par défaut, même sans panique, et désormais l'interpréteur n'omet que ce qu'écrit le hook. Trois
différences restent et sont documentées : les fonctionnalités du processeur détectées à l'exécution,
les octets de `mem::uninitialized`, et sur x86_64 l'ordre d'une table de hachage avec un hacheur
fixe, sa mémoire et la capacité d'une petite table, dont seule la capacité est nouvelle. Sous macOS,
un dossier qu'une page tient ouvert est désormais listé par
`/.vol/<device>/<inode>`, et `remove_dir_all` y donne le résultat natif quand un dossier est
remplacé. 34 formes d'appels de plus sont comparées avec le Rust natif. Cette section consigne aussi
que les tests finaux de la 0.1.9 ont réussi sur un MacBook avec Apple M5 Max après la publication
de la 0.1.9, ce qui corrige deux affirmations de son journal des modifications. Les opérations de
l'interface pour les programmes sont inchangées. La 0.1.10 a été développée et testée sous Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### La 0.1.9 sur un Mac, après sa publication

L'agent « Rusterpret Debugger » a exécuté les tests de `e036d9f` le 2026-12-03 de 14:44:32 à
14:45:42 sur le MacBook du propriétaire, qui a affiché `Mac17,6` comme modèle et macOS 27.0.1 (build
`26A434`) sur `arm64`. Il tournait sur batterie, entre 78 et 79 pour cent, avec une charge moyenne de
la dernière minute entre 1.59 et 1.75, et avec une copie de la toolchain épinglée qui lui est propre
(`rustc 1.102.0-nightly 5f4effd57`). `e036d9f` contient le code et les tests de la 0.1.9 :
`git diff e036d9f v0.1.9 -- src tests` est vide, et l'étiquette diffère par 19 fichiers Markdown.
`/proc/self/fd` n'y existe pas.

- **Les tests :** `cargo test` s'est terminé avec le code de sortie 0 : 84 réussis, aucun échoué, le
  benchmark et la mesure `endurance` ignorés, en 60.12 secondes.
- **Un dossier remplacé après avoir été ouvert :** le test a réussi dans l'exécution complète et une
  fois de plus seul. Pour la cible à l'intérieur du site et pour celle hors de celui-ci, les cinq
  entrées de la cible ont gardé leurs noms, leurs tailles et leurs dates, le dossier qui avait été
  déplacé a perdu exactement les entrées dont la barrière avait annoncé la suppression, et `baum/a`
  était toujours un lien. Un observateur propre à l'agent, qui ne lisait que les dossiers de ce test,
  a vu à son dernier relevé, avec le lien en place, `tief` et `tief/y.txt` restés dans le dossier
  déplacé et `x.txt`, `zwei` et `zwei/z.txt` disparus, à l'intérieur et à l'extérieur. Le Mac liste
  les entrées d'un dossier dans un autre ordre que Linux : `zwei` et `x.txt` ont donc été supprimés
  par le dossier ouvert avant que `tief` ne soit atteint.
- **Ce que cette exécution ne montre pas :** le test n'affichait ses événements et son état que
  quand il échouait, si bien que l'exécution n'a consigné ni le statut de la réponse ni l'ordre des
  événements. Le code de la 0.1.9 répond 501 à ce point sur un Mac, et aucun chiffre de cette
  exécution ne le montre. La première version candidate de la 0.1.10, `8312749`, listait encore par
  le chemin sur un Mac, comme le fait la 0.1.9, et son test, qui les affiche à chaque exécution, a
  montré un 501 à `baum/a/tief` pour les deux cibles (voir « Un listage sous macOS par `/.vol` »).

Deux affirmations du journal des modifications de la 0.1.9 ne valent plus : le point « Les tests
finaux de la 0.1.9 n'ont pas tourné sur un Mac » sous « Pas encore pris en charge dans la 0.1.9 », et
le point de « Vérification de la 0.1.9 » qui dit que le test modifié de `e036d9f` n'a pas tourné sur
un Mac. Les deux restent dans la section de la 0.1.9 tels qu'ils ont été écrits lors de sa
publication, et la 0.1.9 publiée est inchangée.

### Les branches que prend la bibliothèque pour Miri

Rusterpret prépare la bibliothèque standard avec `--cfg miri` (depuis la 0.0.3), afin que la
bibliothèque évite le code destiné à un processeur particulier. Chaque crate de la préparation est
compilée avec ce drapeau : `std`, `core` avec `core_arch` et `core_simd`, `alloc`, `std_detect`,
`panic_unwind`, `unwind`, `test`, `compiler_builtins` avec sa `libm`, `hashbrown`, `memchr` et les
crates de la trace d'appels. La 0.1.9 a lu `std/src/sys/fs` et `std/src/sys/pal` après une erreur
silencieuse dans `remove_dir_all`. La 0.1.10 lit le reste : chaque ligne des sources de la toolchain
épinglée qui nomme `miri` hors d'un commentaire (31 dans `std`, 138 dans `core`, 56 dans `alloc`, 40
dans `core_arch`, 7 dans `core_simd`, 8 dans la trace d'appels, 1 dans `std_detect`, 2 dans
`panic_unwind`, 3 dans `test`, 8 dans `libm`, 4 dans `hashbrown` et 2 dans `memchr`), pour Linux
sur x86_64 et pour macOS sur Apple Silicon.

Une branche ne compte comme atteinte que quand une exécution le montre : une compilation du
programme dans laquelle l'appel que fait la branche est retiré de la table de l'interpréteur, de
sorte qu'une page qui l'atteint se termine avec un 501 à cet appel, ou un résultat que seule la
branche peut donner. Une branche que le code nomme et qu'aucune exécution n'atteint est « lue ». Le
tableau donne chaque endroit, si une page peut voir la différence avec le Rust natif, et ce qui a
été fait.

| Où | Ce que fait la branche pour Miri | Une page peut-elle le voir | Lue, exécutée | Suite donnée |
| --- | --- | --- | --- | --- |
| `core`, `alloc`, `std` : `#[cfg_attr(miri, track_caller)]` sur 148 fonctions compilées pour Linux sur x86_64 (115 dans `core`, 26 dans `alloc`, 7 dans `std`) et sur 147 pour macOS, qui n'a pas `cmpxchg16b` | donne à la fonction l'endroit de son appelant, de sorte qu'une panique à l'intérieur de celle-ci, ou à l'intérieur d'une fonction avec `#[track_caller]` qu'elle appelle, nomme cet endroit | oui : une panique d'une opération atomique avec un ordre mémoire invalide ou de `offset_from` et `offset_from_unsigned` pour un type de taille nulle nommait la ligne de la page, dans le message et dans `PanicHookInfo::location` | lue, exécutée : `places.rs` avec 24 entrées identiques au programme natif octet pour octet ; sans la correction, 20 de ses 21 endroits diffèrent | corrigée, voir plus bas |
| `core` : `hint::spin_loop` | appelle `miri_spin_loop` au lieu de l'instruction `pause` ou `isb` | non, elle ne fait qu'attendre | lue, exécutée : avec `miri_spin_loop` retiré, `spin_loop` se termine avec un 501 | rien à changer |
| `core` : `ptr::align_offset`, `slice::align_to`, `align_to_mut` | appelle `miri_promise_symbolic_alignment` | non : les résultats sont ceux du Rust natif (`pages/m19-addresses.rs`) | lue, exécutée : avec l'appel retiré, les deux se terminent avec un 501 | rien à changer |
| `core` : `slice::fill` pour les entiers | prend `write_bytes` pour plus de 32 éléments dont les octets sont tous égaux | non : les mêmes valeurs, en moins de pas | lue, exécutée : avec `write_bytes` retiré, 40 éléments de `0x01010101` se terminent avec un 501, 32 éléments et des octets inégaux prennent la boucle | rien à changer |
| `core` : `ub_checks::check_language_ub` | désactive les vérifications des préconditions du langage | pas par cette branche : l'interpréteur répond à `ub_checks` par false, de sorte qu'aucune précondition de la bibliothèque n'est vérifiée non plus, là où un build natif de débogage les vérifie et s'arrête brutalement. Seul un programme au comportement indéfini le voit | lue | reste, comme listé sous « Pas encore pris en charge » depuis la 0.0.3 |
| `core` : `mem::uninitialized` | ne remplit pas la mémoire avec `0x01` | oui, mais seulement par un comportement indéfini : la fonction est dépréciée et documentée comme comportement indéfini pour presque tous les types | lue, exécutée : `pages/d08-library-for-miri.rs` donne `0` et `[0, 0, 0, 0]` là où le Rust natif donne `1` et `[257, 257, 257, 257]` | documentée |
| `core` : `intrinsics::va_copy` | affirme que sa variante de repli n'est pas utilisée sous Miri | non : seule une fonction variadique à la C écrite en Rust l'atteint, et celles-ci sont instables | lue | rien à changer |
| `core` : `#[miri::intrinsic_fallback_is_spec]` sur 23 intrinsèques | un attribut pour l'outil Miri, pas un `cfg` | non | lue | rien à changer |
| `std` : le hook par défaut d'une panique et d'une allocation échouée | affiche une seconde note, sur `MIRIFLAGS` | non : l'interpréteur omet les deux notes du hook de la sortie d'une page ; une allocation échouée n'y arrive pas, voir « Pas encore pris en charge ». Jusqu'à la 0.1.10, le serveur coupait chaque ligne d'une page qui commençait comme l'une des notes, même sans panique | lue, exécutée : sans le filtre, la note sur `MIRIFLAGS` est dans le journal après une panique ; `printing.rs` compare des lignes de la page qui se lisent comme les notes | corrigée, voir plus bas |
| `std` : `sys::backtrace::_print_fmt` | ne demande pas le dossier de travail | non : elle n'affiche une trace d'appels que quand `RUST_BACKTRACE` est définie, ce qu'une page ne voit jamais | lue | rien à changer |
| trace d'appels : l'implémentation pour Miri | demande les cadres à Miri | oui, connu depuis la 0.1.3 : `Backtrace::force_capture()` a le statut `Unsupported` | lue, exécutée : avec `miri_backtrace_size` retiré, `force_capture` se termine avec un 501 | reste |
| `std` : `sys::fs` | prend la version portable de `remove_dir_all` | oui, une erreur silencieuse jusqu'à la 0.1.9 | lue et exécutée dans la 0.1.9 | liée à des dossiers ouverts dans la 0.1.9 |
| `std` : `sys::pal::unix::stack_overflow` | n'installe aucun gestionnaire pour un débordement de pile | non : `std::rt::init` ne s'exécute pas pour une page, les threads ne sont pas pris en charge, et l'interpréteur met fin à une page à sa propre limite de pile | lue dans la 0.1.9 | rien à changer |
| `std` : `sys::thread::unix`, sous Linux | ne lit pas le quota de processeurs d'un cgroup | pas encore : `available_parallelism` se termine avec un 501 à `sched_getaffinity`, pas à `/proc/self/cgroup` | lue, exécutée | reste 501, la raison dans les documents est corrigée |
| `std` : `sync::mpmc::list` | cède une fois la main après le premier message d'un canal | non : les mêmes résultats | lue, exécutée : avec `sched_yield` retiré, le premier `send` se termine avec un 501 | rien à changer |
| `std_detect` | signale comme absente chaque fonctionnalité du processeur que la cible n'active pas à la compilation | oui : `is_x86_feature_detected!("sse3")` vaut false là où le Rust natif dit true. Sur Apple Silicon, la cible active à la compilation les fonctionnalités du M1, et seule une fonctionnalité qu'ajoute une puce plus récente, comme `i8mm`, serait signalée comme absente | lue, exécutée : `pages/d08-library-for-miri.rs` diffère sous Linux, et concorde sur un Mac pour `pmull`, que `aes` implique à la compilation ; `i8mm` sur un Mac, lue seulement | documentée |
| `panic_unwind` | lancerait un déroulement de pile par Miri | non : la branche pour Unix vient en premier, sous Linux et sous macOS | lue, exécutée : avec `miri_start_unwind` retiré, rien ne change, avec `_Unwind_RaiseException` retiré, chaque panique se termine avec un 501 | le `miri_start_unwind` inutilisé a disparu de la table de l'interpréteur |
| `test` : terminfo | des couleurs pour le harnais de test | non : la crate `test` est instable pour une page | lue | rien à changer |
| `hashbrown` : `control/group` | prend le groupe générique de 8 places au lieu de SSE2 avec 16 ou de NEON avec 8 | sur x86_64, connu depuis la 0.1.3 : l'ordre d'une `HashMap` avec un hacheur fixe, et sa mémoire. Sur Apple Silicon, NEON a des groupes de 8 comme les génériques | lue, exécutée : `pages/m25-hash-order.rs` diffère pour une entrée sous Linux, `pages/l17-allocator-accounting.rs` et `found2/02-hash-table-layout.rs` pour les 19 entrées, et aucune des trois sur un Mac ; `found2/09-hash-capacity.rs` montre la capacité d'un `HashSet<u8>` | reste : observable, et pas une erreur selon les règles de Rust, qui ne spécifient ni l'ordre ni la capacité au-delà de celle demandée. L'attente de la relecture dépend désormais du processeur |
| `memchr`, `libm` de `compiler_builtins` | du code de test, `allow(dead_code)`, pas d'assembleur dans `libm` | non : l'interpréteur répond aux fonctions de la bibliothèque C par leur nom et n'exécute jamais la `libm` de `compiler_builtins` | lue, exécutée : avec `cbrt` retiré, `f64::cbrt` se termine avec un 501 à `core::num::imp::libm::cbrt` | rien à changer |
| `cfg_attr(miri, ignore)` et `cfg!(miri)` dans les tests, et les branches pour Windows | non compilées pour une page | non | lues | rien à changer |
| la page elle-même | la page est compilée sans `--cfg miri` | non : `cfg!(miri)` vaut false dans une page, comme nativement | lue, exécutée : `pages/d08-library-for-miri.rs` | rien à changer |

Pas comparé avec un programme natif : `std::arch::x86_64::cmpxchg16b`, qui atteint la même
vérification de l'ordre mémoire que `compare_exchange`, parce qu'un programme natif a besoin pour
cela de `-C target-feature=+cmpxchg16b` ou de la bibliothèque `libatomic`. Interprété, il se termine
comme `compare_exchange`.

### Une panique à l'intérieur de la bibliothèque nomme son propre endroit

`#[track_caller]` donne à une fonction, comme argument caché, l'endroit d'où elle a été appelée, et
une panique à l'intérieur de celle-ci nomme cet endroit. La bibliothèque préparée porte l'attribut
sur 148 fonctions de plus que la bibliothèque native, par `#[cfg_attr(miri, track_caller)]` et le
commentaire « even without panics, this helps for Miri backtraces ». La plupart d'entre elles ne
paniquent jamais. Celles qui paniquent sont les opérations atomiques avec un ordre mémoire invalide,
`load` avec `Release` ou `AcqRel`, `store` avec `Acquire` ou `AcqRel`, `compare_exchange`,
`compare_exchange_weak`, `update` et `try_update` avec `Release` ou `AcqRel` comme ordre mémoire en
cas d'échec, `fence` et `compiler_fence` avec `Relaxed`, et `offset_from` et `offset_from_unsigned`
pour un type de taille nulle. Le Rust natif nomme `library/core/src/sync/atomic.rs:4322:24` pour
`load(Release)`, l'interpréteur nommait la ligne de la page. Un hook de la page voit le même endroit
dans `PanicHookInfo::location`.

L'interpréteur demande désormais, pour chaque fonction de la bibliothèque avec `#[track_caller]`,
d'où vient l'attribut : le compilateur garde son emplacement dans la source (`TrackCaller(span)`), la
source de la bibliothèque préparée est celle de la toolchain, et quand la ligne de l'attribut contient
`cfg_attr(miri, track_caller)`, la fonction est traitée comme nativement, sans l'endroit de son
appelant. Là où la source ne peut pas être lue, l'attribut compte, comme avant. Le résultat est gardé
pour chaque fonction dans le processus d'analyse. Chaque endroit qui transmet ou reçoit l'endroit
d'un appelant prend la même réponse, de sorte qu'un appelant et la fonction qu'il appelle ne peuvent
pas être en désaccord.

### Un listage sous macOS par `/.vol`

Depuis la 0.1.9, un dossier qu'une page tient ouvert est listé par `/proc/self/fd/<n>`, de sorte que
le listage lit le dossier ouvert et non ce vers quoi mène désormais son chemin. macOS n'a pas de
`/proc`, et la 0.1.9 y listait par le chemin, avec un 501 quand le chemin ne menait plus au dossier
ouvert. Le plan pour la 0.1.10 était `/dev/fd/<n>`. L'agent « Rusterpret Debugger » a exécuté une
version candidate avec cette voie, `8312749`, sur le MacBook : `/dev/fd/<n>` d'un dossier y répond
`NotADirectory`, si bien que le listage passait encore par le chemin, le remplacement tardif s'est
terminé avec un 501 pour les deux cibles, et les deux cibles ont gardé chaque entrée avec son nom, sa
taille et sa date. Un petit programme de l'agent a ensuite montré sur le même MacBook que
`/.vol/<device>/<inode>`, le chemin par lequel macOS atteint un fichier par le numéro de son volume
et son inode, liste le dossier qui a été ouvert, y compris après que le dossier a été remplacé et
après qu'il a été déplacé sous un autre parent, avec le périphérique et l'inode du dossier ouvert, et
qu'il répond `NotFound` une fois le dossier supprimé.

La 0.1.10 liste un dossier par `/proc/self/fd/<n>`, puis par `/.vol/<device>/<inode>`, et seulement
ensuite par son chemin, et compare dans chaque cas le périphérique et l'inode de ce qu'elle liste avec
ceux du dossier ouvert, avec un 501 quand ils diffèrent. `/.vol` a été essayé sur le volume APFS du
MacBook ; sur un système de fichiers qui n'y répond pas, le listage passe par son chemin comme avant.

Le test d'un dossier remplacé après avoir été ouvert détermine désormais lui-même si un listage peut
être lié à un dossier ouvert : il ouvre un dossier, le déplace, en crée un nouveau à sa place et le
liste par les deux voies. Il attend la réponse native quand l'une d'elles liste le dossier qu'il a
ouvert, et un 501 sinon, et il affiche les événements, l'état et la réponse de chaque exécution. Sous
Linux, la voie par le chemin a été forcée avec une compilation dans laquelle l'interpréteur et le test
cherchaient `/proc/self/fdX` : le remplacement tardif s'est terminé avec un 501 à `baum/a/zwei`, les
cibles ont gardé chaque entrée et chaque date, et le dossier déplacé a perdu les deux entrées
supprimées par son descripteur. Sur le MacBook, l'agent a exécuté le test sur `8445d13` le
2026-12-03 à 15:53 : `bound true` et `Err(NotADirectory)` pour les deux cibles, comme nativement. Les
deux cibles ont gardé chaque entrée avec son nom, sa taille et sa date, le lien est resté, et le
dossier déplacé était vide : le Mac liste `zwei` en premier, si bien que le remplacement a eu lieu à
la première suppression sous `baum/a`, et les cinq entrées ont toutes été supprimées par les dossiers
ouverts après lui, la dernière étape, `rmdir` de `baum/a`, rencontrant le lien.

### Une page préparée qui lisait la bibliothèque à chaque requête

La correction de l'endroit d'une panique a rendu chaque requête d'une page préparée plus lente, et
la mesure de la version candidate `38ea394` face à la 0.1.9 l'a montré : avec les mêmes pas, neuf
des onze pages ordinaires ont pris 0.18 à 0.69 ms de plus en médiane, `numbers.rs` 0.86 à 0.87 ms
contre 0.47 ms. Le rapport de cette mesure se trouve dans `research/2026-12-03-library-sources`.
Pour décider si le `#[track_caller]` d'une
fonction de la bibliothèque vient de `cfg_attr(miri, track_caller)`, l'analyse lit la ligne de
l'attribut dans la source de la toolchain. Le compilateur lit ce fichier par le chargeur de fichiers
de la page, et le chargeur consignait chaque fichier qu'il lisait comme un fichier à partir duquel la
page a été compilée. Avant chaque requête d'une page préparée, le serveur relit chacun de ces
fichiers et compare son hachage, afin qu'un module modifié soit remarqué : 13 fichiers de `core` avec
1,057,755 octets pour `numbers.rs`, comme `strace` l'a montré. Compilés de la même façon et exécutés
en alternance, `99000d0` (le code de la 0.1.9) a répondu en 0.67 à 0.70 ms, le commit de la
correction en 1.02 à 1.09 ms, et les deux commits qui le suivent comme celui-ci.

L'analyse lit désormais elle-même la ligne de l'attribut : le compilateur nomme le fichier et la
ligne de l'attribut (`lookup_char_pos`), sans charger le fichier par le chargeur de fichiers de la
page, et l'analyse lit ce seul fichier. Ainsi, le chargeur de fichiers ne consigne que ce que lit la
crate de la page, ses modules, `include_str!` et `include_bytes!`, où qu'ils se trouvent. La réponse
pour une fonction de la bibliothèque est aussi gardée avec les fonctions traduites du processus
d'analyse, afin qu'une modification de la même page ne relise pas le fichier. Une première
correction, `fa1d51d`, retirait plutôt de la liste chaque fichier situé sous les sources de la
toolchain. L'agent « Rusterpret Debugger » a servi une page dont le dossier se trouvait à l'intérieur
de ces sources, avec un programme compilé pour ce test, et son module a perdu la vérification des
modifications : après une modification, la page a répondu `11`, version 1, `reused`, là où `22`
était attendu. Exécutées en alternance, la correction par l'origine a répondu en 0.57 à 0.79 ms et
`99000d0` en 0.57 à 0.71 ms, sur une machine sur laquelle d'autres projets maintenaient une charge
moyenne d'environ 11, et une requête de la page préparée n'a ouvert aucun fichier de la toolchain.
Les résultats bruts se trouvent dans `research/2026-12-03-library-sources`.

Un test le garantit : quand `RUSTERPRET_GATE` est définie, le serveur annonce chaque fichier hors du
dossier servi qu'il vérifie avant de réutiliser une page préparée, et
`a_reused_page_checks_its_own_files_and_no_source_of_the_library` n'en voit aucun pour une page qui
appelle une opération atomique, `Option::unwrap` et un module qui lui est propre. Avec la correction
retirée, il voit `core/src/sync/atomic.rs`.

### Des lignes d'une page qui se lisent comme une note de la bibliothèque

Après le message de la première panique d'un processus, le hook par défaut d'une panique écrit une
note sur `RUST_BACKTRACE`, et dans la bibliothèque préparée pour Miri une seconde, sur `MIRIFLAGS`.
Depuis la 0.1.0, le serveur omettait les deux de ce qu'une page affichait : elles nomment une
variable d'environnement qu'une page ne peut pas définir et un outil qui n'est pas utilisé. Il le
faisait en coupant chaque ligne qui commençait par
``note: run with `RUST_BACKTRACE=1` environment variable`` ou par `note: in Miri, you may have to set`
dans toute la sortie, sortie standard et sortie d'erreur standard, avec et sans panique. Une page qui
affichait `note: in Miri, you may have to set MEIN TEXT` et renvoyait 7 répondait 7 avec un `printed`
vide, là où le programme natif affiche la ligne. L'agent « Rusterpret Debugger » l'a trouvé le
2026-12-03 en lisant le code de `6cef8c3`. La 0.1.9 publiée fait de même : une page avec trois de ces
lignes a répondu 200 avec `"printed":""`, et le programme natif a affiché les trois.

L'interpréteur n'omet désormais une écriture que lorsqu'elle va vers la sortie d'erreur standard,
contient exactement l'une des deux notes telle que le hook l'écrit, saut de ligne compris, et qu'une
fonction de `std::panicking::default_hook` est sur la pile de la page. Tout le reste de ce qu'une
page écrit atteint `printed` et le journal sans changement, y compris une ligne qui se lit exactement
comme une note, et aussi le message d'une panique qui commence comme l'une d'elles.

### Plus de formes d'appels

L'agent « Rusterpret Debugger » a écrit 34 cas pour les formes d'appels que le catalogue de la 0.1.4
n'avait pas encore, les a compilés nativement et les a comparés avec l'interpréteur sur `fa1d51d` :
une `async fn` qui retourne, qui retourne tôt avec `?`, qui panique, qui est libérée après `Pending`
et qui est libérée avant d'avoir été interrogée ; un appel par
`Arc<dyn Fn(i32) -> Result<…> + Send + Sync>` et par un clone de celui-ci ; une fonction
`extern "C"` de la page derrière un pointeur, avec un résultat `#[repr(C)]` ; une méthode atteinte
par `Deref` et `DerefMut` ; une méthode par défaut d'un trait appelée par `&dyn` ; une méthode
générique avec des clauses `where` pour deux combinaisons de types ; `#[track_caller]` appelée
directement et derrière un pointeur de fonction ; des fermetures qui capturent par référence et par
référence mutable et s'exécutent deux fois ; et un résultat de 192 octets renvoyé par valeur. Chaque
cas consigne l'ordre de ses appels et de ses destructeurs, y compris sur le chemin d'une erreur et
d'une panique interceptée. Les 33 cas qui retournent ont donné le même texte que le programme natif,
les destructeurs dans le même ordre, et le pointeur de fonction vers `#[track_caller]` a nommé la
ligne de sa définition, comme nativement.

`tests/programs/forms.rs` contient les neuf pages de ces cas comme modules d'une seule page, avec 32
des entrées, et `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order`
compare chacune avec la même fonction compilée dans le programme de test. Le 33e cas et le 34e sont
`tests/programs/boundary.rs` : une fonction `extern "C"` qui retourne, et une qui panique. Une
panique qui quitterait une fonction de l'ABI C fait s'arrêter brutalement un programme natif avec
`SIGABRT` après le message « panic in a function that cannot unwind ». L'interpréteur met fin à la
requête avec un 500, `X-Rusterpret-Error: runtime` et « the program aborted », la sortie contient le
message de la panique, et le serveur sert la requête suivante.
`a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` compare les
deux entrées avec le même fichier compilé en programme natif.

### Tests

88 tests, quatre de plus que dans la 0.1.9 :

- `a_panic_inside_the_library_names_the_place_the_native_program_names` compile
  `tests/programs/places.rs` en un programme qui lui est propre et compare sa sortie et sa fin avec
  celles de la page pour 24 entrées : 21 paniques à l'intérieur de la bibliothèque, chacune non
  interceptée, une fois toutes interceptées par un hook qui affiche `PanicHookInfo::location`, et
  deux entrées sans panique.
- `a_reused_page_checks_its_own_files_and_no_source_of_the_library`,
  `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order` et
  `a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` sont
  décrits plus haut.

`tests/programs/printing.rs` a cinq entrées de plus, de 21 à 25 : des lignes qui commencent comme
les notes, sur les deux flux, sans panique ; le texte exact des deux notes, affiché par la page ; une
telle ligne avant une panique dont le message commence comme une note ; une telle ligne après une
panique interceptée ; et une panique dont le message est la note. `Process::told` ne retire plus la
note des deux sorties. `Process::heard` la retire seulement de la sortie native, la première après le
rapport d'une panique, là où le hook l'écrit. Sans la correction, le test échoue à l'entrée 21 avec
un `printed` vide.

`remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
tire son attente de sa propre vérification du système au lieu de l'existence de `/proc/self/fd`,
comme décrit plus haut.

Deux tests, `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` et
`the_process_number_is_the_server_and_no_output_is_a_terminal`, gardaient leurs fichiers dans un
dossier du même nom, `process`, depuis la 0.1.4, et quand l'un d'eux se terminait, il supprimait le
dossier de l'autre. Une exécution de la 0.1.10 a échoué à cause de cela. Le second utilise désormais
`process-number`, et un test qui prend le nom d'un dossier que tient un autre test en cours
d'exécution se termine aussitôt avec un message qui le dit.

`tests/review/pages/d08-library-for-miri.rs` est une nouvelle page de la relecture. Trois de ses
entrées diffèrent du Rust natif sous Linux et deux sur un Mac, et l'exécution approfondie vérifie ce
nombre. Le test habituel exécute une page sur dix-sept, et la nouvelle page change lesquelles. L'une
d'elles est désormais `pages/m25-hash-order.rs`, dont l'unique entrée divergente ne vaut que sur
x86_64, comme décrit sous « Erreurs de la 0.1.10 et leurs enseignements ». Le test prend désormais
le nombre attendu d'une page de la relecture dans trois listes : le nombre de différences sur chaque
système (`Review::DIFFERENT`), et les entrées qui diffèrent là où le programme natif sonde une
`HashMap` par groupes de 16 (`Review::WIDER_GROUPS`, sur x86_64 : une de `m25-hash-order.rs`, toutes
celles de `l17-allocator-accounting.rs` et de `found2/02-hash-table-layout.rs`, huit de la nouvelle
`found2/09-hash-capacity.rs`) ou détecte `sse3` à l'exécution (`Review::DETECTED`, une entrée de
`d08`, là où la page et le programme natif tournent tous deux sur x86_64 et où le processeur a
`sse3`). Pour les entrées de ces deux listes, le test exige que ce soient exactement celles-ci qui
diffèrent, chacune avec une réponse 200, afin qu'une erreur d'un autre genre ne puisse pas prendre
la place de la différence attendue. Un `RUSTERPRET_TARGET` vide désigne l'hôte, comme pour le
serveur. `found2/09-hash-capacity.rs` demande à `HashSet::<u8>::with_capacity` et à
`HashMap::<u64, u64>::with_capacity` leur capacité : le Rust natif sur x86_64 donne à l'ensemble une
capacité de 14 pour 1 à 7 éléments, l'interpréteur 7, et pour la table, les deux concordent.
`pages/d07-process-identity.rs` appelait `is_x86_feature_detected!` sans `cfg` et ne pouvait pas être
compilée pour Apple Silicon, ce qu'une exécution de chaque page de la relecture sur un Mac a montré ;
elle pose désormais la question derrière `cfg(target_arch = "x86_64")` et répond comme avant sur
x86_64. Chaque page de la relecture se compile désormais pour `aarch64-apple-darwin`.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py`, trois exécutions
chacun, sauf la phase `pause` avec 15 démarrages par ligne et la phase `pages` avec une exécution
par version, le 2026-12-03 entre 20:33 et 21:05, après le même démarrage de la machine que les
chiffres de la 0.1.1 à la 0.1.9, sur le commit `58ec278`. Le benchmark, les premiers démarrages et
les phases `pause` et `pages` ont été exécutés en alternance avec `rusterpret` 0.1.9 tel
qu'installé depuis crates.io. Pour les quatre voies de l'interface et pour une installation neuve,
les chiffres de la 0.1.9 sont ceux de sa propre section, mesurés plus tôt le même jour. La mesure
`endurance` et les phases `written` et `long` n'ont pas été exécutées. Les autres processus ont
utilisé 0.04 à 0.08 processeur pendant chaque exécution qui les compte. Les chiffres sont dans
[`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **Une installation neuve sous Linux** demande 42 à 43 secondes de mise en place unique, contre
  42 à 45 pour la 0.1.9. Ensuite, la première requête après un démarrage du serveur prend 29.6 à
  30.3 ms pour `examples/calculator.rs` et 47.8 à 49.1 ms pour la page et le module de
  `examples/vorgaenge`, une requête inchangée 0.28 ms et 0.38 à 0.50 ms, et la première requête
  après une modification 6.4 à 6.5 ms et 22.4 à 22.9 ms, comptés depuis la fin de l'enregistrement,
  avec un client en Python.
- **Les pages répondent aussi vite que dans la 0.1.9, dans la limite de l'écart entre deux
  compilations.** Les requêtes du benchmark, le démarrage, la première requête après une
  modification, la limite de pas et le stockage d'une affaire prennent autant de temps que dans la
  0.1.9. `fib(27)` a pris 33.78 à 34.28 ms contre 33.31 à 33.48 ms, et `shapes.rs`, `math.rs` et
  `integers.rs` se situaient un peu plus haut avec les mêmes pas. Côte à côte, le commit qui contient
  chaque modification de la 0.1.10 à la boucle de l'interpréteur a exécuté `fib(27)` aussi vite que
  le code de la 0.1.9, et le commit qui le précède ainsi que le code de la publication, compilés de
  la même façon, 0.2 à 3.6 pour cent plus lentement à chaque tour : la différence suit la compilation
  et non le code.
- **La version candidate `38ea394` était plus lente, et la cause est corrigée,** comme décrit sous
  « Une page préparée qui lisait la bibliothèque à chaque requête ».
- **Les quatre voies de l'interface** prennent autant de temps que dans la section de la 0.1.9 pour
  une page inchangée, sauf l'API HTTP pour la petite page, et jusqu'à 0.6 ms de plus après une
  modification sur quatre des huit lignes ; le benchmark, qui exécute les deux versions en
  alternance, ne trouve aucune différence après une modification.
- **Le programme est 1.4 pour cent plus gros :** 1,442,416 octets contre 1,422,912 octets pour la
  0.1.9 telle qu'installée. Le premier démarrage avec un dossier de cache vide prend 14.51 à 14.76 s
  jusqu'à l'affichage de l'adresse, contre 14.13 à 14.83 s.

### Vérification de la 0.1.10

- 88 tests dans `tests/acceptance.rs`, tous sous Linux. 87 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur.
- Chaque nouveau cas a été exécuté contre le code qu'il corrige : sans la correction de l'endroit
  d'une panique, 20 des 21 endroits de `places.rs` diffèrent ; sans la correction de la sortie, le
  test de `printing.rs` échoue à l'entrée 21 avec un `printed` vide ; avec les sources de la
  bibliothèque remises dans les fichiers d'une page, le garde-fou voit `core/src/sync/atomic.rs`. Le
  test d'un dossier remplacé après avoir été ouvert a tourné sous Linux avec `/proc/self/fd` et, dans
  une compilation qui cherchait des chemins qui n'existent pas, avec le listage par chemin. Avec les
  171 pages de la relecture sous Linux et les 172 sur un Mac, le test de la relecture a vérifié les
  entrées qui ne diffèrent que sur un seul processeur.
- Des vérifications indépendantes par l'agent « Rusterpret Debugger », sur la machine Linux en vrai
  HTTP avec une compilation qui lui est propre et un dossier de cache vide pour chaque serveur, et
  sur le MacBook avec Apple M5 Max et macOS 27.0.1 :
  - `8312749` sur le Mac : 84 tests réussis et un échoué, la page de la relecture
    `m25-hash-order.rs`, dont la différence attendue ne vaut que sur x86_64. Le test d'un
    remplacement tardif a affiché `bound false` et 501 pour les deux cibles, les cibles ont gardé
    chaque entrée, chaque nom, chaque taille et chaque date, et le lien est resté : `/dev/fd/<n>`
    d'un dossier répond `NotADirectory` sous macOS. Une exécution de chaque page de la relecture a
    trouvé trois autres pages dont l'attente ne vaut que sur x86_64, et `d07`, qui ne se compilait
    pas pour Apple Silicon.
  - Un programme de l'agent sur le Mac : `/.vol/<device>/<inode>` liste le dossier qui a été ouvert,
    après un remplacement et après un déplacement sous un autre parent, avec son périphérique et son
    inode.
  - `8445d13` sur le Mac : `bound true` et `Err(NotADirectory)` pour les deux cibles, comme
    nativement, les cibles inchangées, le lien laissé en place, et le dossier déplacé vide.
  - `662a14a` : sur le Mac, les 171 pages de la relecture avec 19 entrées chacune, 2,993 identiques
    au Rust natif et 256 différentes comme attendu ; sous Linux, les endroits de six paniques à
    l'intérieur de la bibliothèque et de quatre paniques de la page, chacune avec le hook par défaut
    et avec un hook de la page, identiques octet pour octet au Rust natif dans 20 comparaisons, les
    cas 22 à 31 de `files.rs`, un `DirEntry` après que son dossier a été renommé, l'exemple de
    stockage avec un redémarrage et un verrou tenu, et les 25 chemins hors du dossier.
  - `fa1d51d` sous Linux : 34 formes d'appels de plus comparées nativement et interprétées (voir
    « Plus de formes d'appels »), et une erreur silencieuse de cette version candidate : une page
    dont le dossier se trouvait à l'intérieur des sources de la toolchain continuait de répondre avec
    son ancien module (voir « Une page préparée qui lisait la bibliothèque à chaque requête »).
  - `9a3a1d5` sous Linux : la même page, servie à l'intérieur des sources de la toolchain et à côté
    d'elles, a répondu `22`, version 2, `fresh` après la modification de son module.
  - `664db9f` : sur le Mac, 87 tests ont réussi et le test des documents a échoué, parce que les
    traductions n'étaient pas terminées ; les 172 pages de la relecture ont concordé là où elles le
    devaient, parmi elles `found2/09-hash-capacity.rs` avec ses 19 entrées ; le programme natif de
    `boundary.rs` s'est terminé avec le signal 6, et la page avec un 500 puis un 200. Sous Linux, une
    page réutilisée n'a ouvert que son propre fichier, `numbers.rs` a pris 0.636 ms de médiane contre
    0.639 ms pour la 0.1.9 sur 50 paires, les lignes d'une page qui se lisent comme une note sont
    passées octet pour octet, et neuf réponses de `forms.rs` étaient identiques au programme natif.
  - `58ec278`, le code de la publication, sur le Mac : 87 tests ont réussi, et le test des documents
    a échoué sur les espaces réservés que les documents anglais contenaient encore à ce moment-là ;
    le test des endroits d'une panique a réussi.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `cc331ff`, dont le
  code est le code publié, avec `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du
  programme et du paquet de fuzzing, les 88 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (87 réussis, un laissé de côté avec sa raison), la vérification avec
  le client TypeScript officiel pour MCP (33 vérifications sur chaque transport), l'exécution
  aléatoire approfondie avec la nouvelle graine 1796330163 et 20,000 tours, qui exécute chaque page
  de la relecture, trois minutes de fuzzing pour chacune des quatre cibles (rien trouvé dans ce
  budget) et `cargo package`. Repris d'une exécution antérieure : rien. Omis : Miri et Loom, parce
  que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`. Incomplet : rien.
  Aucune planification n'est en place, et l'exécution le dit. Une première exécution de `quick` sur
  `92770e6` avait échoué deux fois sous une charge moyenne de 12 : une fois parce que deux tests
  partageaient le nom de leur dossier (voir « Tests »), une fois à la barrière d'une analyse qui
  n'est pas arrivée dans les 60 secondes ; ce test a réussi trois fois seul et dans chaque exécution
  ultérieure.
- Les mesures ont été exécutées avec `measure.py` sur `58ec278`, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final et a donné le résultat que nomme le tableau, y compris le formulaire envoyé par l'API HTTP.
  Une ligne n'a pas été répétée : l'ouverture d'une page dans un navigateur, parce que le navigateur
  de cette machine n'a pas le droit d'ouvrir des adresses locales.

### Publication de la 0.1.10

Publié le 2026-12-03 : le commit `f6ded2a` avec l'étiquette `v0.1.10` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.10 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.10 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 13.4 secondes, la compilation 9.8 secondes. Le premier démarrage de la commande installée a pris 16.4 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` depuis un clone neuf : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,442,272 octets, 144 de moins que le build dans le checkout. Cela n'a pas été examiné.
- Les corrections avec la commande installée : une page dont le `load` atomique reçoit `Release` a répondu avec un 500 et a nommé `core/src/sync/atomic.rs:4322:24`, l'endroit que nomme le Rust natif, et la même page avec `Relaxed` a répondu `1` ; une page qui affichait `note: in Miri, you may have to set MEIN TEXT` et renvoyait 7 a répondu `7`, et la ligne figurait dans le journal.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.9, l'a remplacé par la 0.1.10 en 8.8 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard et a affiché son adresse au bout de 15.4 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.9 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.10. 39.0 secondes au total, 8.6 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 15.8 secondes, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `f6ded2a` avec l'étiquette `v0.1.10`, a passé `cargo test` avec 88 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Pas encore pris en charge dans la 0.1.10

Tout ce qui est listé pour la 0.1.9 reste valable, sauf « Les tests finaux de la 0.1.9 n'ont pas
tourné sur un Mac », à quoi répond la vérification de la 0.1.9 ci-dessus, et « Sous macOS,
`remove_dir_all` répond par un 501 à un dossier remplacé après avoir été ouvert », à quoi répond le
listage par `/.vol` sur le volume APFS du MacBook. En plus :

- **Les fonctionnalités du processeur détectées à l'exécution.** `is_x86_feature_detected!` et
  `is_aarch64_feature_detected!` ne signalent une fonctionnalité que là où la cible l'active à la
  compilation : sur x86_64 `sse2` mais pas `sse3`, sur Apple Silicon les fonctionnalités du M1 mais
  pas celles qu'ajoutent des puces plus récentes, comme `i8mm`. Toute autre fonctionnalité est signalée
  comme absente, même là où le processeur l'a, de sorte qu'une page prend la voie de son code qui n'a
  besoin d'aucune fonctionnalité de ce genre. La bibliothèque préparée pour Miri ne détecte rien à
  l'exécution, et l'interpréteur n'a les opérations vectorielles que de quelques-unes de ces
  fonctionnalités.
- **`mem::uninitialized` donne les octets que la mémoire contenait auparavant,** là où un programme
  natif la remplit avec `0x01`. La fonction est dépréciée, et, pour un entier, un flottant, un `bool`
  ou un tableau de ceux-ci, elle est un comportement indéfini selon sa documentation.
- **`std::alloc::handle_alloc_error` met fin à la requête avec un 501** à
  `__rust_alloc_error_handler`, là où un programme natif affiche que l'allocation de tant d'octets a
  échoué et s'arrête brutalement.
- **Une `HashMap` et un `HashSet` ont les groupes d'une table sans instructions vectorielles** sur
  x86_64 : un `HashSet<u8>` créé avec une capacité de 1 à 7 a une capacité de 7 là où un programme
  natif a 14, une table demande à son allocateur 8 octets de moins, et une table avec un hacheur fixe
  est parcourue dans un autre ordre. Rust ne spécifie rien de tout cela, et sur Apple Silicon ils
  concordent.
- **`std::thread::available_parallelism` met fin à la requête avec un 501** à `sched_getaffinity`.
  Des documents antérieurs disaient qu'elle lit des fichiers du système : la bibliothèque préparée
  pour Miri ne lit pas le quota d'un cgroup, et si l'interpréteur répondait à `sched_getaffinity`,
  une page dans un conteneur avec un tel quota verrait plus de processeurs qu'un programme natif.

### Erreurs de la 0.1.10 et leurs enseignements

- **Un drapeau de la préparation lu seulement là où une erreur menait.** La bibliothèque est préparée
  avec `--cfg miri` depuis la 0.0.3, et ses branches n'ont été lues que dans la 0.1.9, après une
  erreur silencieuse dans `remove_dir_all`. Les endroits d'une panique à l'intérieur d'une opération
  atomique étaient faux depuis lors, et aucun test n'en demandait un, parce que les comparaisons
  vérifient les paniques de la page et des fonctions qui ont `#[track_caller]` nativement. Règle : un
  drapeau qui change la façon dont la bibliothèque est compilée s'accompagne d'une liste de chaque
  branche qu'il sélectionne, lue pour les deux systèmes, et d'un cas pour chaque différence qu'une
  page peut voir.
- **Une vérification qui ne retirait rien.** Les premières exécutions qui retiraient de la table
  `miri_spin_loop`, `miri_promise_symbolic_alignment`, `miri_backtrace_size` et le début d'un
  déroulement n'ont montré aucun changement. Le programme garde la traduction des fonctions dont
  chaque page a besoin dans un fichier du dossier de cache, nommé d'après le programme, et ce fichier
  avait été écrit auparavant par la même compilation, sans la modification. Avec un dossier de cache
  vide pour chaque exécution, les quatre ont montré leur effet. Règle : une compilation qui retire un
  appel tourne avec un dossier de cache qui lui est propre, et une exécution qui ne montre aucun effet
  est répétée de cette façon avant de compter.
- **Des attentes de x86_64 dans la relecture.** Depuis la 0.1.3, `Review::DIFFERENT` disait qu'une
  entrée de `pages/m25-hash-order.rs` diffère du Rust natif. Cela vaut là où le Rust natif sonde une
  `HashMap` avec SSE2 par groupes de 16 places ; sur Apple Silicon, il sonde des groupes de 8 avec
  NEON, la largeur du groupe générique que prend partout la bibliothèque préparée pour Miri. Le test
  habituel exécute une page sur dix-sept, la nouvelle page `d08` a fait entrer la page dans cet
  échantillon, et la première exécution sur un Mac a échoué parce que la page y concordait avec le
  Rust natif. L'exécution approfondie de la relecture sur le même Mac, la première à y avoir lieu, a
  trouvé deux autres pages qui ne diffèrent que sur x86_64, `l17-allocator-accounting.rs` et
  `found2/02-hash-table-layout.rs`, a constaté que la nouvelle page `d08` y concorde pour la
  fonctionnalité qu'elle demande, et a trouvé `d07-process-identity.rs`, qui ne se compilait pas pour
  Apple Silicon. Règle : une
  attente qui dépend du processeur le dit dans le test, et une nouvelle page de la relecture est
  suivie d'une exécution approfondie de la relecture sur chaque système vérifié.
- **Un filtre sur le début d'une ligne.** Pour omettre du journal deux notes de la bibliothèque, le
  serveur coupait chaque ligne de la sortie qui commençait comme l'une d'elles, et les comparaisons
  des tests retiraient la note des deux sorties partout où elle se trouvait, de sorte qu'aucun test ne
  pouvait voir une ligne de la page coupée. La lecture des branches pour Miri dans cette version a
  jugé la note invisible pour une page, parce que le filtre fonctionnait pour la panique avec
  laquelle il a été essayé. Règle : ce que le serveur omet de la sortie d'une page se choisit là où
  c'est écrit, d'après qui l'écrit, et une comparaison ne retire une différence connue que de la
  sortie qui l'a.
- **Un fichier lu pour une décision de la traduction est devenu un fichier de la page.** La
  vérification de `cfg_attr(miri, track_caller)` lisait la source de la bibliothèque par le chargeur
  de fichiers de la page, qui consigne ce qu'il lit, et chaque requête d'une page préparée calculait
  alors le hachage de 1 MB de sources de la bibliothèque. Les tests ont réussi, parce qu'ils vérifient
  ce qu'une page répond et non ce que cela coûte ; la mesure face à la version précédente l'a trouvé.
  La première correction choisissait les fichiers à omettre d'après l'endroit où ils se trouvent, et
  une page qui se trouvait parmi eux a perdu la vérification de son propre module. Règle : ce que
  l'analyse lit pour elle-même ne passe pas par le chargeur de fichiers de la page, un fichier est
  retiré de la liste d'une page d'après son origine et jamais d'après son emplacement, un test voit ce
  que vérifie une page réutilisée, et la mesure face à la version précédente tourne avant qu'une
  version candidate soit déclarée finale.
- **Un test qui se taisait quand il réussissait.** Le test d'un dossier remplacé après avoir été
  ouvert n'affichait ses événements et l'état que quand il échouait. Il a réussi sur le Mac, si bien
  que l'exécution n'a montré ni le statut de la réponse ni l'ordre des suppressions, et un
  observateur propre à l'agent a dû lire les dossiers. Règle : un test d'une voie qui diffère entre
  les systèmes affiche ses événements, son état et sa réponse à chaque exécution.

## 0.1.9 (2026-12-03)

La 0.1.9 répond au reste des appels pour les fichiers que fait le code d'application ordinaire : une
page peut lister un dossier, copier un fichier, demander son dossier de travail et la forme canonique
d'un chemin, modifier des permissions, et créer et lire des liens symboliques et physiques. Chacun
d'eux garde les frontières de la 0.1.6 : un chemin ou un lien qui mène hors du dossier servi met fin
à la requête avec un 501, et, tant que l'interface pour les programmes est active, une page n'atteint
que ce que l'interface atteint. L'attente d'un verrou de fichier a désormais sa propre limite, et un
verrou qu'une page tient elle-même par un second `File` est signalé aussitôt au lieu d'attendre
indéfiniment. Cette section consigne aussi que l'agent « Rusterpret Debugger » a vérifié la 0.1.8
sur un MacBook avec Apple M5 Max : la version candidate et la version publiée, avec tous les tests
réussis. Le même agent a trouvé une erreur silencieuse dans la première version candidate de la
0.1.9, un dossier lu par un descripteur après avoir été renommé, et la correction fait partie de
cette version. Les opérations de l'interface pour les programmes sont inchangées. La 0.1.9 a été
développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Lister, copier, les liens et le dossier de travail

La 0.1.8 répondait aux appels de la bibliothèque C que fait `std::fs` pour lire, écrire, verrouiller,
renommer et supprimer. Une page qui listait un dossier ou copiait un fichier se terminait avec un 501
à son premier appel au système. L'interpréteur répond désormais aussi à ces appels, avec les mêmes
opérations de la propre bibliothèque standard du serveur : une erreur a donc le code et le texte que
donne le système :

| Ce que la page appelle | Linux | macOS |
| --- | --- | --- |
| `fs::read_dir`, `DirEntry` | `opendir`, `readdir64`, `dirfd`, `closedir`, `statx` relatif au dossier | `opendir`, `readdir`, `dirfd`, `closedir`, `fstatat` relatif au dossier |
| `fs::copy` | `fchmod`, `copy_file_range`, et `sendfile64` là où ce dernier ne copie rien | `fclonefileat`, et, là où la cible existe, `fchmod`, `fcopyfile` et les trois fonctions de `copyfile_state` |
| `fs::canonicalize` | `realpath` | `realpath$DARWIN_EXTSN` |
| `std::env::current_dir`, `std::path::absolute` | `getcwd` | `getcwd` |
| `fs::set_permissions`, `File::set_permissions` | `chmod`, `fchmod` | `chmod`, `fchmod` |
| `fs::read_link`, `symlink`, `fs::hard_link` | `readlink`, `symlink`, `linkat` | `readlink`, `symlink`, `linkat` |

Les noms des Mac Intel, `opendir$INODE64`, `readdir$INODE64` et `fstatat$INODE64`, sont aussi dans
la table. Les lignes de macOS ont été vérifiées avec la bibliothèque standard de macOS interprétée
sous Linux, pas sur un Mac. Retirer `fstatat`, `fclonefileat` ou `fcopyfile` de la table fait se
terminer le même test avec un 501 au cas qui en a besoin : ces appels y sont donc atteints. Sous
Linux, il en va de même pour `readdir64`, `copy_file_range` et `sendfile64`.

Comment chacun reçoit sa réponse :

- **Un dossier** est ouvert avec un descripteur qui lui est propre dans la table de la requête, comme
  le fait la bibliothèque C : `dirfd` donne donc un numéro, et un dossier ouvert compte parmi les
  1,021 fichiers ouverts. `readdir64` donne les entrées une par une, `.` et `..` d'abord, les autres
  dans l'ordre où le système les liste, dans une `struct dirent` disposée comme la cible la dispose :
  280 octets avec le nom à l'octet 19 sous Linux, 1,048 octets avec le nom à l'octet 21 et sa
  longueur à l'octet 18 sous macOS. Le type d'une entrée est celui que donne le système :
  `DirEntry::file_type` n'a donc besoin d'aucun autre appel. `DirEntry::metadata` interroge `statx`
  ou `fstatat` avec le descripteur du dossier et le nom. La 0.1.8 refusait un chemin relatif à un
  dossier ouvert, et les deux appels en acceptent un désormais. La façon dont ils sont liés au dossier
  ouvert est décrite sous « Un dossier qui change pendant qu'il est ouvert ».
- **Une copie** sous Linux suit la voie de la bibliothèque : elle ouvre les deux fichiers, fixe les
  permissions de la copie avec `fchmod` et copie avec `copy_file_range`, qu'elle trouve par un
  symbole faible, et avec `sendfile64` là où `copy_file_range` n'a rien copié. L'interpréteur copie
  au plus 1 MiB par appel, de la position de l'un des fichiers à la position de l'autre, et avance les
  deux, comme le fait le système. Comme le noyau, il répond à une copie à l'intérieur d'un même
  fichier dont les plages se chevauchent par `EINVAL`, et à une cible ouverte en ajout en fin de
  fichier par `EBADF`. Sous macOS, la bibliothèque clone d'abord le fichier avec `fclonefileat`.
  L'interpréteur y répond par un nouveau fichier qui a le contenu, les permissions sans les bits
  setuid et setgid, et les dates de la source, ce que promet `clonefile`, hormis le partage des blocs
  sur le disque. Là où la cible existe, la bibliothèque appelle `fcopyfile`, et l'interpréteur fait
  ce que fait `copyfile.c` d'Apple : il copie à partir de la position courante de chaque fichier,
  coupe la cible à la longueur copiée et, avec `COPYFILE_STAT`, fixe les permissions et les dates de
  la source. Les attributs étendus et les listes de contrôle d'accès ne sont pas copiés. La
  bibliothèque standard n'a aucun appel pour les lire.
- **Un chemin canonique** vient du propre `fs::canonicalize` du serveur. La bibliothèque C le renvoie
  dans de la mémoire obtenue par `malloc` quand l'appelant ne passe aucun tampon, et la bibliothèque
  standard la libère avec `free` : l'interpréteur prend donc cette mémoire dans l'allocateur C de la
  requête.
- **Le dossier de travail** d'une page est le dossier servi, ou le dossier du fichier quand le
  serveur sert un seul fichier, là où partait déjà un chemin relatif d'une page. `getcwd` donne son
  chemin canonique et répond à un tampon trop petit par `ERANGE`, ce qui fait réessayer la
  bibliothèque avec un tampon plus grand. Un test sert un dossier dont le chemin est plus long que les
  512 octets que la bibliothèque essaie d'abord.
- **Les liens :** `readlink` donne le texte d'un lien, `symlink` en crée un, et `linkat` crée un lien
  physique.
- **`fs::remove_dir_all`** fonctionne aussi, et n'a besoin d'aucun appel qui lui soit propre. La
  bibliothèque standard est préparée pour l'interprétation avec `--cfg miri`, et, pour Miri, elle
  prend la voie portable, qui liste les dossiers et supprime chaque entrée par son chemin. Un
  programme natif sous Linux prend une autre voie, avec `openat`, `fdopendir` et `unlinkat` relatifs
  aux dossiers ouverts. Sans modification des dossiers pendant l'appel, les deux donnent le même
  résultat, et un test compare les deux sur une arborescence avec des liens qui en sortent. La façon
  dont l'interpréteur garde le même résultat pendant que des dossiers changent est décrite dans la
  section suivante.

`tests/programs/files.rs` a dix cas de plus, 32 en tout, et chacun tourne nativement et interprété,
deux fois : des dossiers avec des fichiers, des liens et un lien vers un fichier manquant, lus avec
chaque partie de `DirEntry` ; un dossier de 120 fichiers lu en entier et arrêté après deux entrées,
un dossier vide, un dossier manquant, un fichier et un chemin vide ; des copies de 5,000 octets, sur
un fichier plus long, d'un fichier vide, de 1,300,000 octets en plusieurs appels, depuis un fichier
manquant, sur un dossier, depuis un dossier et d'un fichier sur lui-même, ce qui le vide, comme
nativement ; des chemins canoniques par `.`, `..` et un lien, d'un fichier manquant et à travers un
fichier ; les permissions d'un fichier, par un fichier ouvert et d'un dossier ; des liens, un lien
vers un dossier, un lien brisé dont une écriture crée la cible, des liens physiques et des liens qui
existent déjà ; `fs::remove_dir_all` ; une entrée lue par `DirEntry` après que son dossier a été
renommé, et après qu'un autre dossier a pris l'ancien nom ; `read_dir` sur un lien vers un fichier,
sur un lien brisé et sur un lien vers son propre dossier ; et `fs::remove_dir_all` pendant que la
page tient des listages du dossier au-dessus, du dossier servi, de la cible et des trois ouverts à la
fois, après avoir renommé le dossier au-dessus et créé un nouveau dossier avec l'ancien nom. Chaque
cas compare le résultat, la sorte d'une erreur, son code et son texte. Le Rust natif ne promet pas
d'ordre des entrées d'un dossier : le cas qui liste un dossier compare donc les noms triés et le dit
dans son résultat.

### Un dossier qui change pendant qu'il est ouvert

La première version candidate de la 0.1.9, `8d5a0c0`, a donné un résultat faux sans erreur. L'agent
« Rusterpret Debugger » a listé un dossier, gardé une `DirEntry`, renommé le dossier et demandé ses
métadonnées à l'entrée. Le Rust natif sous Linux répond avec le fichier qu'il a listé, 4 octets,
parce que la bibliothèque interroge `statx` avec le descripteur du dossier ouvert et le nom.
L'interpréteur avait gardé le chemin avec lequel le dossier avait été ouvert et interrogeait ce
chemin : il a répondu `NotFound`, puis, une fois qu'un autre dossier avait pris l'ancien nom, les
14 octets du fichier qui s'y trouvait. Les tests de la 0.1.9 avaient listé des dossiers, mais aucun
qui changeait entre deux appels. Un chemin est vérifié puis utilisé, et un descripteur reste lié à
ce qu'il a ouvert : partout où le Rust natif tient un descripteur, l'interpréteur doit donc en tenir
un aussi.

Deux appels de la bibliothèque travaillent relativement à un dossier ouvert, et tous deux y sont
désormais liés :

- **`DirEntry::metadata` et `DirEntry::file_type`.** `statx` et `fstatat` avec un seul nom
  interrogent le dossier ouvert lui-même, par `std::fs::Dir` de la toolchain épinglée, qui appelle
  `statx` ou `fstatat` avec le descripteur que tient le serveur, sans `unsafe`. Là où l'appel suit un
  lien ou que le chemin a plus d'une partie, le chemin gardé n'est utilisé que tant qu'il mène encore
  au périphérique et à l'inode du dossier ouvert, et sinon la requête se termine avec un 501 et nomme
  le dossier.
- **`fs::remove_dir_all`.** Nativement, elle ouvre chaque dossier relativement à son parent sans
  suivre de lien et supprime relativement au dossier ouvert, de sorte qu'un dossier remplacé par un
  lien pendant qu'elle travaille ne perd que le lien (la correction de CVE-2022-21658 dans
  Rust 1.58.1). La bibliothèque préparée est compilée avec `--cfg miri` et prend sa voie portable,
  qui ouvre et supprime par des chemins. La voie native ne peut pas être exécutée, parce que la
  bibliothèque préparée ne la contient pas, et remplacer la fonction irait contre la règle selon
  laquelle le code de la bibliothèque est interprété, et non réécrit. L'interpréteur lie donc la voie
  portable à des dossiers ouverts : tant que
  `std::sys::fs::common::remove_dir_all_recursive` est sur la pile de la page, chaque listage note
  cet appel et son niveau, le nombre de ses cadres sur la pile. Le dossier où commence l'appel, le
  premier niveau, est ouvert et, à la fin, supprimé par son chemin, comme nativement. Un dossier d'un
  niveau plus profond est ouvert relativement au listage du niveau au-dessus dans le même appel, sans
  suivre de lien ; un lien ou un fichier trouvé à la place du dossier est supprimé par le parent
  ouvert et le listage est vide, ce que fait la fonction native à ce point ; et chaque `unlink` et
  `rmdir` d'une entrée passe par le dossier ouvert de son niveau dans le même appel (`unlinkat`). Un
  listage que la page tenait ouvert auparavant n'est jamais pris, et là où aucun listage de l'appel ne
  convient, la requête se termine avec un 501 au lieu de se rabattre sur le chemin. Un dossier est
  listé par son descripteur, par `/proc/self/fd/<n>` sous Linux, et `ReadDir::dir` montre que le
  listage lit le dossier ouvert, par son périphérique et son inode. Là où `/proc` manque, comme sous
  macOS, le dossier est listé par son chemin, et la requête se termine avec un 501 si ce chemin ne
  mène plus au dossier ouvert.

Une première correction, `b4a3307`, vérifiait plutôt le chemin avant chaque étape et répondait 501
là où il avait changé. La vérification indépendante a montré qu'une vérification d'un chemin et son
utilisation sont deux étapes, si bien qu'un remplacement entre les deux n'est pas détecté, et que la
même correction répondait par un 501 à `read_dir` sur un lien vers un fichier et sur un lien brisé,
là où le Rust natif donne `NotADirectory` et `NotFound`, qu'une page peut traiter. Les deux sont
corrigés : les étapes de `remove_dir_all` agissent par des dossiers ouverts, et `read_dir` sur un tel
lien donne de nouveau l'erreur du système. La liaison de la version candidate suivante, `0be9066`,
prenait comme parent d'une étape le plus récent listage ouvert de la requête dont le chemin
convenait, y compris un listage que la page avait ouvert avant l'appel. Une page qui gardait un
listage de `sub`, renommait `sub` en `alt`, créait un nouveau `sub/x` et le supprimait voyait `alt/x`
supprimé à la place, sans erreur. La vérification indépendante l'a trouvé dans le code, le cas 31 de
`files.rs` l'a montré, et ce sont désormais le niveau et l'appel de chaque listage qui décident.

`RUSTERPRET_GATE`, qui retenait des analyses pour les tests, retient désormais aussi chaque dossier
qu'une page ouvre et l'annonce sous la forme `folder <path>`, et, pendant que `remove_dir_all`
tourne, chaque suppression sous la forme `unlink <path>` et `rmdir <path>`. Deux nouveaux tests
retiennent `remove_dir_all("baum")` sur une arborescence dont le dossier `baum/a` contient un fichier
et deux dossiers avec chacun un fichier, remplacent `baum/a` par un lien, une fois vers un autre
dossier du site et une fois vers un dossier hors de celui-ci, et comparent les entrées et leurs dates
avant et après. Chaque test vérifie d'abord l'état des dossiers et en dernier sa réponse, et affiche
les événements de la barrière et les deux états quand une vérification échoue :

- **Remplacé avant d'être ouvert :** l'appel renvoie `Ok(())`, le lien est supprimé, la cible du
  lien et le dossier qui a été déplacé gardent chaque entrée et chaque date.
- **Remplacé après avoir été ouvert,** à sa première suppression : sous Linux, l'appel renvoie
  `Err(NotADirectory)`, le dossier qui était ouvert est vidé par son descripteur à son nouvel
  emplacement, la cible du lien garde chaque entrée et chaque date, et le lien reste, parce que la
  dernière étape, `rmdir` de `baum/a` par `baum`, rencontre le lien. Sous macOS, le dossier suivant
  sous `baum/a` est listé par son chemin, qui passe désormais par le lien, de sorte que la requête
  s'y termine avec un 501 : la cible garde chaque entrée et chaque date, le dossier qui était ouvert
  a perdu exactement les entrées supprimées auparavant par son descripteur, et le lien reste. Le Rust
  natif continuerait par le descripteur. Le test déduit la réponse attendue du fait que
  `/proc/self/fd` existe ou non et qu'un dossier sous `baum/a` a été ouvert ou non après le
  remplacement, et vérifie le reste de la même façon sur les deux systèmes.

Les deux sont les résultats que donne le code de la fonction native. Une exécution native avec un
remplacement au même moment n'existe pas dans les tests, parce que la bibliothèque standard native ne
peut pas être retenue au milieu de `remove_dir_all`. Sans la liaison, le second test a trouvé la
cible du lien vide. Sans remplacement, la barrière montre les dossiers `baum`, `baum/a`,
`baum/a/tief` et `baum/a/zwei` ouverts l'un après l'autre par leurs chemins, la voie portable.

**Tant que l'interface pour les programmes est active, une page ne peut plus créer ni déplacer de
lien.** Chaque frontière d'une page est vérifiée à un chemin, et le chemin est ensuite utilisé. Une
page qui crée ses propres liens pourrait régler le moment de deux requêtes de sorte qu'un dossier
soit remplacé par un tel lien entre la vérification et l'utilisation, et un programme qui écrit des
pages par l'interface pourrait atteindre l'extérieur du dossier à ce moment-là. Donc, avec `--api`
ou `rusterpret mcp`, `symlink` et le renommage d'un lien se terminent par un 501. Un lien que la
personne a créé reste et est vérifié chaque fois qu'il est utilisé. Sans l'interface, la frontière
est vérifiée à chaque utilisation, sans être liée à un dossier ouvert : elle protège contre les
erreurs, pas contre une page qui fait la course avec ses propres liens.

La bibliothèque standard est préparée avec `--cfg miri` depuis la 0.0.3, ce qui l'a menée ici sur
une autre voie. Les branches avec `cfg(miri)` dans `std/src/sys/fs` et `std/src/sys/pal` de la
bibliothèque standard épinglée ont été lues pour cette version : `sys/fs` a celle de
`remove_dir_all`, et `sys/pal/unix` n'installe pas le gestionnaire pour un débordement de pile, ce
qu'une page ne voit pas, parce que l'interpréteur met fin à une page à sa propre limite de pile, et
il marque `abort_internal` avec `#[track_caller]`, ce qu'aucun message ne montre. Les autres branches
de la bibliothèque standard et celles de `core` et de `alloc` restent à traiter.

Ce qui est montré par une exécution et ce qui ne l'est que par la lecture : les résultats ci-dessus,
le cas de `DirEntry` et les erreurs de `read_dir` sur des liens sont des exécutions sous Linux, aussi
avec la bibliothèque standard de macOS interprétée sous Linux. Que les étapes de `remove_dir_all` ne
laissent aucun écart entre une vérification et son utilisation découle des appels que fait
l'interpréteur, qui prennent le dossier ouvert, et n'a pas été attaqué par un remplacement au milieu
d'un appel à l'hôte. La voie sans `/proc` a tourné sous Linux dans une compilation faite pour cette
vérification, dans laquelle l'interpréteur et le test cherchaient `/proc/self/fdX` : le remplacement
tardif s'est terminé avec un 501 au dossier `baum/a/zwei`, les cibles ont gardé chaque entrée et
chaque date, et le dossier déplacé avait perdu les deux entrées supprimées par son descripteur. Sur
un Mac, le test de `c83b156`, qui attendait encore la réponse de Linux, a échoué avec un 501 (voir
« Vérification de la 0.1.9 »).

### Où aboutissent les chemins des nouveaux appels

Chaque chemin que prend un nouvel appel est résolu comme dans la 0.1.6, y compris un chemin relatif à
un dossier ouvert :

- **Un chemin qui mène hors** du dossier servi, avec `..`, comme chemin absolu ou par un lien, met fin
  à la requête avec un 501 et nomme le chemin. Cela vaut pour le dossier qu'ouvre `read_dir`, pour
  les deux chemins de `fs::copy` et de `fs::hard_link`, pour `fs::set_permissions`, pour
  `fs::canonicalize` et pour le chemin d'un nouveau lien.
- **Un lien qui mène au-dehors** met fin à la requête avec un 501 quand une page le lit, avec
  `fs::read_link`, `fs::symlink_metadata` ou `DirEntry::metadata`. Le Rust natif décrirait le lien,
  mais son texte est un chemin hors du dossier que la page ne pourrait pas utiliser. Une page ne peut
  créer un lien que vers un endroit à l'intérieur du dossier : un lien dont la cible mène au-dehors
  n'est pas créé, et la requête se termine avec un 501 et nomme la cible. Une cible qui ne se résout
  pas encore, par exemple un fichier qui sera écrit plus tard, est permise, et la frontière est
  vérifiée de nouveau chaque fois que le lien est utilisé. Tant que l'interface pour les programmes
  est active, une page ne peut pas du tout créer ni déplacer de lien, voir la section ci-dessus.
- **`read_dir` liste des noms.** Il donne chaque nom d'un dossier, y compris un lien qui mène
  au-dehors, parce que le nom se trouve dans le dossier et que le Rust natif le donne aussi. Lire ce
  vers quoi mène le lien se termine par un 501 comme ci-dessus.
- **Tant que l'interface pour les programmes est active,** un listage qui atteint un nom que
  l'interface n'a pas le droit de lire, un nom qui commence par un point ou un lien vers un tel nom,
  met fin à la requête avec un 501 et nomme l'entrée, comme le ferait la lecture de ce fichier.
  Laisser l'entrée de côté serait un résultat que le Rust natif ne donne pas. Quand le serveur sert
  un seul fichier, le dossier de ce fichier ne peut pas être listé, et `fs::canonicalize` ne donne
  que le chemin de ce fichier. `getcwd` répond dans chaque mode : le dossier servi n'est pas un
  fichier, et l'opération `about` de l'interface le nomme déjà.

Le test des frontières demande 17 chemins de plus qui doivent se terminer par un 501, vérifie ensuite
que le mode du fichier extérieur est inchangé et qu'aucun lien, lien physique ou copie n'a été créé,
et demande dix chemins à l'intérieur qui doivent répondre. Le test de l'interface liste un dossier
qui contient `.env` et demande le chemin canonique de `.env`, tous deux 501, liste un dossier
visible et, avec un seul fichier servi, liste le dossier de ce fichier, ce qui donne aussi un 501.

### L'attente d'un verrou de fichier a une limite

La 0.1.8 notait dans son journal quand une requête attendait un verrou, puis attendait aussi
longtemps qu'il le fallait. Un verrou qu'un autre programme tenait pour de bon gardait pour de bon un
thread du serveur, et une page qui verrouillait deux fois le même fichier par deux `File` attendait
indéfiniment, comme le programme natif resterait bloqué. Deux questions devaient être tranchées : si
une attente compte dans les limites d'une requête, et ce que voit le client quand une attente se
termine.

- **Une attente ne compte aucun pas.** Le budget d'une page se compte en pas, en appels et en
  mémoire, et attendre n'est pas un travail. Compter le temps comme des pas ferait dépendre la
  réponse d'une page de la vitesse d'un autre programme.
- **Une attente a à la place une limite en temps :** 30 secondes, ou `--lock-limit` de 1 à
  3600 secondes. La valeur par défaut est celle d'une préparation, et elle est sous les 60 secondes
  au bout desquelles les outils courants abandonnent. Une requête qui obtient le verrou avant
  continue comme avant.
- **Le client voit une erreur nommée.** À la limite, la requête se termine avec un 500 et
  `X-Rusterpret-Error: runtime`, comme à la limite de pas. Le message nomme le fichier et la limite,
  `the program waited 30 seconds for a lock of the file "…", the longest a request waits for one`,
  suivi du nom de l'option, et le journal dit
  `… gave up waiting for a file lock after 30 seconds`. Un programme natif attendrait encore. Une
  attente sans fin n'est pas une réponse qu'un navigateur peut afficher, et la limite y met fin avec
  un message qui la nomme au lieu d'un résultat.
- **Un verrou que la page tient elle-même** par un autre `File` du même fichier reçoit aussitôt un
  501 :
  `a lock of the file "…", which the program holds through another descriptor, so that it waits forever in a single thread`.
  Un second verrouillage d'un `Mutex` que tient la page reçoit la même réponse. L'interpréteur sait
  quels descripteurs partagent un verrou : un verrou repris par une copie faite avec `try_clone`
  modifie donc le verrou qu'il tient, comme nativement.

La bibliothèque standard n'a pas d'attente de verrou avec une limite. Un thread bloqué dans `flock`
ne peut pas être réveillé sans signal, que le programme ne peut pas envoyer sans `unsafe`, et un
thread laissé en arrière tiendrait le descripteur jusqu'à ce que le verrou soit libre. L'interpréteur
réessaie donc, après 1 ms, puis après un temps deux fois plus long à chaque fois, jusqu'à 16 ms. Une
requête qui attend peut obtenir un verrou relâché jusqu'à 16 ms plus tard qu'un programme natif, et
son attente n'apparaît pas dans `/proc/locks`, où apparaît un programme natif qui attend. Le test de
deux stockages en même temps lisait depuis la 0.1.8 `/proc/locks` sous Linux en plus du journal, et
lit désormais le journal seul, comme il l'a toujours fait sur un Mac.

Un nouveau test tient un verrou avec un serveur lancé avec `--lock-limit 1` : la requête se termine
au bout d'une seconde avec un 500 et le message, le journal montre les deux lignes, une requête dont
le verrou est relâché pendant qu'elle attend répond 200, une page qui verrouille deux fois un même
fichier répond 501 en moins d'une seconde, et une page qui verrouille un fichier puis sa copie faite
avec `try_clone` répond 200.

### La 0.1.8 sur un Mac

L'agent « Rusterpret Debugger » a vérifié la 0.1.8 le 2026-12-03 sur un MacBook du propriétaire, qui
a affiché `Mac17,6` comme modèle, `Apple M5 Max` comme processeur, 18 processeurs logiques,
68,719,476,736 octets (64 GiB) de mémoire et macOS 27.0.1 (build `26A434`) sur `arm64`. Il tournait
sur batterie, à 100 pour cent, et la charge moyenne de la dernière minute était entre 2.94 et 3.54
aux quatre relevés avant et après les étapes. Chaque temps ci-dessous est une observation unique sur
cette machine et non une mesure : aucun d'eux n'est donc dans [`BENCHMARKS.md`](BENCHMARKS.md).

D'abord, de 10:31 à 10:39, la version candidate `6d79c1b`, dont le code est le code de la 0.1.8 :
`git diff 6d79c1b v0.1.8 -- src tests` est vide, et l'étiquette ajoute le numéro de version et deux
lignes de `measure.py`, la vérification anticipée du port décrite sous « Vérification de la 0.1.8 ».

- **Les tests :** `cargo test` s'est terminé avec le code de sortie 0 : 80 réussis, aucun échoué, le
  benchmark et la mesure `endurance` ignorés, en 110.94 secondes. Les deux tests qui avaient échoué
  avec la 0.1.7 sur ce MacBook ont réussi.
- **La graphie d'une adresse :** dans le test de la liste des pages, les 19 adresses qui doivent
  répondre 404 l'ont toutes fait, parmi elles `/UP` et `/UP.RS` pour le fichier `UP.RS`, `/HELLO`,
  `/sub/PAGE`, `/a/SELF/x.txt` par un lien et `/2024/PLAIN.txt`. `/Hello`, `/2024/plain.txt` et
  `/a/self/x.txt` ont répondu 200. Le nom `cafe\u{301}.txt`, avec l'accent comme caractère à part,
  tel que le dossier le garde, a répondu 200 sous la forme `/cafe%CC%81.txt` et 404 sous la forme
  `/caf%C3%A9.txt`, avec l'accent dans un seul caractère. Le contrôle de la 0.1.8 tient donc sur le
  système de fichiers de ce Mac, qui ne distingue pas les majuscules des minuscules.
- **Deux stockages en même temps :** le journal du serveur a montré deux lignes
  `/vorgaenge waits for a file lock` avant les deux réponses `303` pour A-101 et A-103. Les deux
  affaires étaient là après le redémarrage, le formulaire pour A-102 a reçu la réponse 500 pendant
  que le dossier était en lecture seule, et 303 une fois qu'il était de nouveau accessible en
  écriture. Le Mac n'a pas de `/proc/locks` : le test y a donc vu l'attente dans le journal seul.
- **`measure.py` de la version candidate avec un port occupé :** l'agent a tenu le port avec un
  serveur qui lui est propre. `install --runs 1` s'est terminé avec le code de sortie 1 et le message
  que le port est pris, mais seulement au bout de 325 secondes : 300 secondes d'attente d'une charge
  sous 0.9 (la charge était de 3.11 au début et de 3.58 à la fin de l'attente), puis rustup, la
  toolchain et la compilation. C'est de nouveau le constat de la vérification de la 0.1.8 sous Linux,
  que l'étiquette corrige.
- **`measure.py` avec un port libre :** `install --runs 1 --load 50 --starts 1 --calls 1 --changes 1`
  a affiché son attente, a attendu 0 seconde à une charge de 3.27 et s'est terminé avec le code de
  sortie 0. Les neuf réponses ont toutes été vérifiées et étaient 200. `report` s'est terminé avec le
  code de sortie 0, et son tableau des attentes, une attente qui a atteint le seuil, concorde avec
  `waits.tsv`.
- **Un effet de bord :** avant les tests, l'agent a exécuté `rustup toolchain list` dans le checkout.
  Ensuite, la toolchain épinglée se trouvait dans `~/.rustup` du compte sur le Mac, installée à 10:32,
  parce que rustup installe la toolchain que nomme un `rust-toolchain.toml` quand une de ses commandes
  s'exécute dans ce dossier. Les tests eux-mêmes ont tourné avec une copie privée de la toolchain.

Puis, de 10:45 à 10:51, la version publiée, l'étiquette `v0.1.8` (`29df9ba`, qui pointe vers le
commit `b1f996b`) :

- **L'installeur du README,** téléchargé depuis l'étiquette sur GitHub et identique octet pour octet
  à `install.sh` de l'étiquette, exécuté avec `/bin/zsh -f` sous `env -i`, avec un `HOME` vide et
  `RUSTUP_HOME` et `CARGO_HOME` à l'intérieur, `PATH=/usr/bin:/bin:/usr/sbin:/sbin`, `SHELL=/bin/zsh`
  et un `TMPDIR` qui lui est propre : il a installé rustup, la toolchain et `rusterpret` 0.1.8, la
  compilation en 9.53 secondes, et s'est terminé avec le code de sortie 0 et
  `Rusterpret 0.1.8 is installed.` au bout de 27.74 secondes. rustup a dit que `HOME` n'est pas le
  répertoire personnel de l'utilisateur et a continué, comme sous Linux.
- **La première page :** `rusterpret serve hello.rs` a affiché son adresse 7.52 secondes après le
  démarrage, avec la préparation de la bibliothèque standard, et a répondu `42` avec 200 au bout de
  7.67 secondes. Après le remplacement de `6 * 7` par `6 * 8`, la même adresse a répondu `48` avec
  200 depuis le même processus, qui tenait le même port.
- **Les tests de l'étiquette :** `cargo test` dans un clone propre s'est terminé avec le code de
  sortie 0 : 80 réussis, aucun échoué, deux ignorés, en 112.97 secondes.
- **La vérification anticipée du port :** avec le port tenu par un serveur de l'agent, `measure.py`
  avec la phase `install` s'est terminé avec le code de sortie 1 et le message qui nomme le port, au
  bout de 0.25 seconde, et au bout de 0.20 seconde dans une seconde exécution, les deux fois avant
  l'attente d'une machine au repos et avant que quoi que ce soit ne soit installé. Son dossier des
  résultats ne contenait que `log.txt` avec ce message. Le premier pilote de cette étape attendait
  aussi que le répertoire personnel privé reste vide, ce qui a échoué parce que le Python de macOS y
  écrit un cache. C'était une faute du pilote, et la seconde exécution a vérifié ce que l'étape
  demande.

Reste ouvert sur un Mac : le benchmark contre la 0.1.7 sur un Mac au repos, que le propriétaire
libère pour cela, et la répétition par le propriétaire lui-même des étapes sous « Checking a Mac by
hand » dans `CONTRIBUTING.md`.

### Tests

84 tests, quatre de plus que dans la 0.1.8 :

- `the_working_folder_of_a_page_is_the_served_folder_also_beyond_512_bytes` sert un dossier dont le
  chemin a plus de 512 octets et compare `current_dir` et `path::absolute` avec son chemin canonique.
- `a_file_lock_ends_a_request_at_its_limit_and_a_lock_the_page_holds_itself_is_reported`,
  `remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` et
  `remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
  sont décrits plus haut.

Cinq tests vérifient davantage : `files_answer_like_native_rust` avec 32 cas au lieu de 22,
`a_page_reaches_files_only_inside_its_folder` avec les nouveaux appels à la frontière et un listage
qui donne ce que le test liste lui-même au lieu d'un 501,
`a_page_reaches_no_hidden_file_while_the_interface_is_on` avec des listages, des chemins canoniques,
un lien qu'une page n'a pas le droit de créer, un lien de la personne qu'elle n'a pas le droit de
déplacer mais peut lire, et un fichier qu'elle peut déplacer, `command_line_rejects_bad_invocations`
avec trois mauvaises utilisations de `--lock-limit`, et `rust_outside_the_scope_is_reported` avec
`std::env::set_current_dir` au lieu de `fs::read_dir` comme appel non pris en charge. Un test
vérifie moins : `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` voit l'attente
dans le journal seul, sans `/proc/locks`.

Une page de la relecture de la 0.1.3 répond comme le programme natif pour une entrée de plus :
`pages/d05-runtime-services.rs` demande `std::env::current_dir().is_ok()`, à quoi la 0.1.8
répondait par un 501 et la 0.1.9 répond par `true`, comme nativement. Le nombre de ses entrées
divergentes dans `Review::DIFFERENT` est passé de 9 à 8 parce que la 0.1.9 traite juste cette
entrée, et non parce qu'une vérification a été assouplie. Le test habituel exécute une page sur
dix-sept de la relecture ; l'exécution approfondie de `testctl.py full` a trouvé le nombre modifié.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py`, trois exécutions
chacun, sauf la phase `pause` avec 15 démarrages par ligne et la phase `pages` avec une exécution
par version, le 2026-12-03 entre 12:32 et 13:01, après le même démarrage de la machine que les
chiffres de la 0.1.1 à la 0.1.8, sur le commit `1e71aea`. Le benchmark, les premiers démarrages et
les phases `pause` et `pages` ont été exécutés en alternance avec `rusterpret` 0.1.8 tel
qu'installé depuis crates.io. Pour les quatre voies de l'interface et pour une installation neuve,
les chiffres de la 0.1.8 sont ceux de sa propre section, mesurés deux jours plus tôt. La mesure
`endurance` et les phases `written` et `long` n'ont pas été exécutées : la préparation et les
processus d'analyse n'ont pas changé, et `written` et `long` n'avaient pas non plus été exécutées
pour la 0.1.8. Les autres processus ont utilisé 0.03 à 0.17 processeur pendant chaque exécution qui les
compte. Les chiffres sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **Une installation neuve sous Linux** demande 42 à 45 secondes de mise en place unique, contre
  39 à 43 pour la 0.1.8, ce qui dépend du réseau. Ensuite, la première requête après un démarrage
  du serveur prend 30.0 à 30.4 ms pour `examples/calculator.rs` et 47.3 à 48.4 ms pour la page et
  le module de `examples/vorgaenge`, une requête inchangée 0.28 à 0.29 ms et 0.50 à 0.51 ms, et la
  première requête après une modification 6.2 à 6.4 ms et 22.2 à 22.4 ms, comptés depuis la fin de
  l'enregistrement, avec un client en Python.
- **Les pages répondent aussi vite que dans la 0.1.8.** Les requêtes du benchmark, le démarrage,
  `fib(27)`, la limite de pas et le stockage d'une affaire prennent autant de temps que dans la
  0.1.8, avec 190.1 à 191.8 millions de pas par seconde contre 188.6 à 192.0 millions. Dix des onze
  pages ordinaires se recouvrent, toutes avec les mêmes pas sauf `system.rs`, dont la `HashMap` part
  d'octets aléatoires. `collections.rs` se situait plus haut dans chaque exécution du benchmark,
  1.062 à 1.105 ms contre 1.036 à 1.051 ms ; côte à côte, les deux versions ont pris le même temps.
- **La version candidate `703bb68` était plus lente, et la cause est corrigée.** Sur celle-ci,
  `fib(27)` a pris 35.0 à 35.5 ms contre 33.3 à 34.3 ms pour la 0.1.8, et la limite de pas est
  arrivée 2.7 à 7.2 pour cent plus tard. Côte à côte, avec les deux versions compilées de la même
  façon, `fib(27)` a pris 35.2 à 35.4 ms contre 31.4 à 32.3 ms, 35.1 à 35.5 ms avec
  `#[inline(never)]` sur la fonction qui répond aux appels au système, et 31.4 à 31.8 ms une fois que
  `Fault::Waited` avait un champ au lieu de deux. `Fault` a gardé ses 32 octets, mais avec deux
  champs le compilateur gardait la sorte de l'erreur dans une niche d'un champ de 8 octets au lieu
  d'une étiquette qui lui est propre, et chaque instruction la vérifie. Sur `1e71aea`, `fib(27)`
  prend 33.33 à 33.60 ms contre 33.28 à 33.85 ms.
- **Les quatre voies de l'interface** prennent autant de temps que dans la section de la 0.1.8, ou
  moins : 14 des 16 médianes se recouvrent, deux se situent plus bas.
- **Le programme est 4.2 pour cent plus gros :** 1,424,224 octets au lieu de 1,366,728, et
  1,424,248 octets avec la vérification de la disposition de `Fault` qu'ajoute le code final. Le
  premier démarrage avec un dossier de cache vide prend 13.98 à 14.73 s jusqu'à l'affichage de
  l'adresse, contre 14.10 à 14.60 s.

### Vérification de la 0.1.9

- 84 tests dans `tests/acceptance.rs`, tous sous Linux. 83 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur. Les tests modifiés pour la 0.1.9 ont aussi tourné avec la bibliothèque standard de
  macOS interprétée sous Linux.
- Chaque nouveau cas a été exécuté contre la version candidate qu'il corrige : le cas 29 de
  `files.rs` échoue sur `8d5a0c0` avec le constat de la vérification indépendante, le cas 30 sur
  `b4a3307`, le cas 31 sur `0be9066`, et le test d'un dossier remplacé après avoir été ouvert trouve
  la cible du lien vide quand la liaison est retirée. Retirer `fstatat`, `fclonefileat`, `fcopyfile`,
  `readdir64`, `copy_file_range` ou `sendfile64` de la table des appels fait se terminer `files.rs`
  avec un 501 au cas qui en a besoin. Une variante de `Fault` avec deux champs ne compile pas.
- Des vérifications indépendantes par l'agent « Rusterpret Debugger » en vrai HTTP sur la machine
  Linux, avec une compilation qui lui est propre et un dossier de cache vide pour chaque serveur :
  - `8d5a0c0` : non réussie. Les cas 22 à 29 de `files.rs` sont identiques au programme natif octet
    pour octet, avec 168 entrées de `stat`, 7 cibles de liens et 140 hachages ; les 25 chemins hors
    du dossier se terminent tous par un 501 et ne changent rien au-dehors ; les entrées cachées avec
    `--api` et un seul fichier servi se comportent comme décrit ; la limite d'un verrou prend fin au
    bout de 2.001 s avec un 500 et les deux lignes du journal, un verrou relâché avant répond 200 au
    bout de 0.403 s, le verrou tenu deux fois répond 501 au bout de 1.2 ms, et il ne reste aucun
    descripteur ni aucun verrou. Non réussi : `DirEntry::metadata` après que le dossier a été
    renommé (voir « Un dossier qui change pendant qu'il est ouvert »).
  - `b4a3307` : non réussie. Le cas de `DirEntry` est identique au programme natif. `read_dir` sur
    un lien vers un fichier et sur un lien brisé se terminait par un 501 là où `8d5a0c0` avait
    répondu comme nativement, et la dernière étape de `remove_dir_all` utilisait un chemin qui était
    seulement vérifié.
  - `0be9066` : le cas 30 et les règles pour les liens avec et sans `--api` ont réussi, de même que
    les 25 chemins hors du dossier, la limite d'un verrou, l'exemple de stockage et les adresses.
    Dans le code, l'agent a trouvé qu'une étape de `remove_dir_all` pouvait prendre un listage que
    la page avait ouvert auparavant.
  - `9ec5b14` : réussie. Le cas 31 sous ses quatre formes, deux appels l'un après l'autre avec un
    listage ouvert, un premier appel qui a échoué avec `PermissionDenied` et un second qui a
    supprimé la bonne arborescence, le cas 30, les règles pour les liens et les 25 chemins hors du
    dossier. Dans le code, l'agent a demandé que la marque d'un appel soit unique d'un appel à
    l'autre, ce que fait `703bb68`.
  - `c83b156`, le code de la publication : réussie. 44 réponses de `files.rs` avec les entrées 0 à
    31 et des pages propres de l'agent pour `DirEntry`, pour des listages tenus ouverts et pour
    `remove_dir_all`, toutes 200 et identiques octet pour octet aux programmes natifs ; la limite
    d'un verrou au bout de 2.001 s avec un 500, son corps et les trois lignes que le journal a
    écrites pour cette requête, identiques octet pour octet à ceux de `9ec5b14`, un verrou relâché
    avant qui a reçu la réponse 200 au bout de 0.402 s, le verrou tenu deux fois la réponse 501 au
    bout de 1.2 ms, et ensuite les mêmes descripteurs qu'avant et aucun verrou restant ; les 25
    chemins hors du dossier avec un 501 et rien de modifié au-dehors ; des liens créés et déplacés
    avec et sans `--api` ; les entrées cachées et un seul fichier servi ; l'exemple de stockage avec
    deux formulaires qui ont attendu, un redémarrage et une écriture échouée ; 19 adresses dans une
    autre graphie avec un 404 ; et le test des documents. Lus seulement dans le code et la
    compilation : la marque d'un appel prise de listages plus anciens, et la disposition de `Fault`.
- L'agent « Rusterpret Debugger » a vérifié `c83b156` sur le MacBook avec Apple M5 Max le
  2026-12-03 entre 13:28 et 13:36, sur batterie. `cargo test` : 83 réussis, 1 échoué, 2 ignorés. Le
  test qui a échoué était celui d'un dossier remplacé après avoir été ouvert, qui attendait la
  réponse de Linux ; le Mac a répondu 501 au dossier `baum/a/tief`, comme le dit son code, et le
  test s'est arrêté avant de vérifier les dossiers. Le test est modifié en conséquence (voir « Un
  dossier qui change pendant qu'il est ouvert »). Dix comparaisons de `files.rs` avec les entrées 22
  à 31 en HTTP, chacune avec un serveur qui lui est propre, ont donné les mêmes octets que le
  programme natif sur le Mac et les mêmes fichiers, noms, sortes, modes, contenus, liens physiques et
  cibles de liens. Un verrou tenu par un autre processus a mis fin à la requête au bout de 2.008 s
  avec un 500, `X-Rusterpret-Error: runtime` et le message ; un verrou relâché pendant que la requête
  attendait a reçu la réponse 200 ; le verrou tenu deux fois a reçu la réponse 501 au bout de
  1.1 ms ; des verrous partagés et une copie faite avec `try_clone` ont reçu la réponse 200. Les
  deux lignes du journal étaient là.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `e036d9f`, dont le
  code est le code publié, avec `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du
  programme et du paquet de fuzzing, les 84 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (83 réussis, un laissé de côté avec sa raison), la vérification avec
  le client TypeScript officiel pour MCP (33 vérifications sur chaque transport), l'exécution
  aléatoire approfondie avec la nouvelle graine 1796302578 et 20,000 tours, qui exécute chaque page
  de la relecture de la 0.1.3, trois minutes de fuzzing pour chacune des quatre cibles (rien trouvé
  dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien. Omis : Miri et Loom,
  parce que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`. Incomplet :
  rien. Aucune planification n'est en place, et l'exécution le dit. Une première exécution de
  `full` sur `c83b156` avait trouvé le nombre modifié de la page `d05-runtime-services.rs` de la
  relecture, décrit sous « Tests ».
- Le test modifié d'un dossier remplacé après avoir été ouvert, dans `e036d9f`, n'a pas tourné sur
  un Mac : le Mac était hors ligne quand la 0.1.9 a été publiée. Sa vérification là-bas est le
  premier point de la prochaine version.
- Les mesures ont été exécutées avec `measure.py` sur `1e71aea`, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final et a donné le résultat que nomme le tableau, y compris le formulaire envoyé par l'API HTTP,
  qu'aucun script du tableau ne couvre et qui a été exécuté à la main. Une ligne n'a pas été
  répétée : l'ouverture d'une page dans un navigateur, parce que le navigateur de cette machine n'a
  pas le droit d'ouvrir des adresses locales.

### Publication de la 0.1.9

Publié le 2026-12-03 : le commit `75cfd9b` avec l'étiquette `v0.1.9` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.9 sur crates.io. Tout a été poussé et publié depuis la machine Linux. Le Mac était hors ligne à ce moment-là, de sorte que le test modifié d'un remplacement tardif n'y a pas tourné avant la publication (voir « Vérification de la 0.1.9 »).

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.9 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 9.3 secondes, la compilation 7.7 secondes. Le premier démarrage de la commande installée a pris 17.2 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` depuis un clone neuf : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,422,912 octets, 1,336 de moins que le build dans le checkout. Cela n'a pas été examiné.
- Les nouveaux appels avec la commande installée : une page dans un nouveau dossier a copié un fichier, listé son dossier et demandé son dossier de travail, et a répondu `5 ["a.txt", "b.txt"] true`. Avec la commande lancée avec `--lock-limit 1`, une page dont un autre processus tenait le verrou a répondu au bout de 1.04 secondes avec un 500, `X-Rusterpret-Error: runtime` et `the program waited 1 second for a lock of the file "daten/sperre"`, le journal a montré `/warten waits for a file lock` et `/warten gave up waiting for a file lock after 1 second`, et une fois le verrou relâché, la même page a répondu `gesperrt`.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.8, l'a remplacé par la 0.1.9 en 8.1 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard et a affiché son adresse au bout de 14.9 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.8 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.9. 30.4 secondes au total, 7.8 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 14.4 secondes, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `75cfd9b` avec l'étiquette `v0.1.9`, a passé `cargo test` avec 84 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification.

### Pas encore pris en charge dans la 0.1.9

Tout ce qui est listé pour la 0.1.8 reste valable, sauf « La 0.1.8 n'est pas encore vérifiée sur un
Mac », à quoi répond la vérification de la 0.1.8 ci-dessus. En plus :

- **Les tests finaux de la 0.1.9 n'ont pas tourné sur un Mac.** L'agent « Rusterpret Debugger » a
  vérifié `c83b156`, dont le code du programme est le code de la 0.1.9, sur le MacBook avec Apple M5 Max : 83
  tests ont réussi, 1 a échoué et 2 ont été ignorés, et le test qui a échoué attendait une réponse
  qui ne vaut que sous Linux. Le test modifié de `e036d9f` n'a pas tourné sur un Mac, qui était
  hors ligne quand la 0.1.9 a été publiée. Ce qu'il advient des fichiers après qu'un dossier a été
  remplacé tardivement sous macOS est montré dans le code et par la voie sans `/proc` exécutée sous
  Linux, pas par une exécution sur un Mac.
- **Le changement du dossier de travail et des dates d'un fichier :** `std::env::set_current_dir`
  (`chdir`), `File::set_modified` et `File::set_times` (`futimens`) reçoivent pour réponse un 501.
- **`copy_file_range` et `sendfile` avec leurs propres positions** reçoivent pour réponse un 501. La
  bibliothèque standard ne les passe jamais.
- **`fs::copy` sous macOS ne copie ni attributs étendus ni listes de contrôle d'accès.** Une page ne
  peut pas les lire avec la bibliothèque standard.
- **Une attente de verrou** peut obtenir un verrou relâché jusqu'à 16 ms plus tard qu'un programme
  natif.
- **La frontière est vérifiée à un chemin, puis le chemin est utilisé.** Sans l'interface pour les
  programmes, une page qui crée ses propres liens et règle le moment de deux requêtes l'une par
  rapport à l'autre pourrait remplacer un dossier par un tel lien entre la vérification et
  l'utilisation. Avec l'interface active, une page ne peut créer ni déplacer aucun lien.
  `remove_dir_all` et `DirEntry` passent par des dossiers ouverts et ne sont pas concernés.
- **Sous macOS, `remove_dir_all` répond par un 501 à un dossier remplacé après avoir été ouvert,**
  là où le Rust natif continue de supprimer par le descripteur. Un dossier y est listé par son
  chemin, parce qu'il n'y a pas de `/proc/self/fd`, et un listage dont le chemin ne mène plus au
  dossier ouvert se termine par un 501. Rien n'est supprimé au mauvais endroit.
- **Un fichier sans extension prend l'adresse d'une page du même nom.** Un test de cette version a
  écrit ses données dans un fichier `doppelt` à côté de la page `doppelt.rs`, et dès lors `/doppelt`
  a livré le fichier vide au lieu d'exécuter la page. Laquelle des deux répond reste à décider.

### Erreurs de la 0.1.9 et leurs enseignements

- **Une comparaison sans modification entre deux appels.** `files.rs` comparait chaque nouvel appel
  avec le Rust natif, mais aucun cas ne renommait ni ne remplaçait un dossier entre son listage et
  l'interrogation d'une entrée, et la première version candidate gardait un chemin là où la
  bibliothèque garde un descripteur. La vérification indépendante l'a trouvé. Règle : là où le Rust
  natif tient un descripteur, un cas modifie ce que nomme le chemin entre deux appels et compare le
  résultat.
- **Lire la bibliothèque sans les drapeaux avec lesquels elle est préparée.** Le plan pour
  `fs::remove_dir_all` venait du code de la bibliothèque pour Linux, qui prend `openat` et
  `unlinkat`. La bibliothèque est préparée pour l'interprétation avec `--cfg miri`, et, avec lui, la
  fonction prend la voie portable, qui n'est pas protégée contre un dossier remplacé. La première
  version candidate annonçait la fonction comme fonctionnelle parce que le test sans modification
  réussissait. Règle : un chemin à travers la bibliothèque standard est lu avec le `cfg` de la
  préparation, `miri` compris, un appel est montré comme atteint en le retirant de la table et en
  voyant le test se terminer avec un 501, et là où la voie diffère de la voie native, un test la
  perturbe là où les deux voies diffèrent.
- **Une vérification à un chemin là où le Rust natif se lie à un dossier ouvert.** La correction
  `b4a3307` s'assurait avant chaque étape de `remove_dir_all` que le chemin menait encore au dossier
  ouvert, puis utilisait le chemin. Une vérification et une utilisation sont deux étapes, et un
  dossier remplacé entre les deux n'est pas vu. La vérification indépendante l'a trouvé en lisant le
  code. Règle : là où le Rust natif travaille relativement à un dossier ouvert, l'interpréteur
  appelle lui aussi le système relativement à un dossier ouvert, et une vérification d'un chemin
  n'est la réponse que là où un tel appel n'existe pas, avec un 501 quand elle échoue.
- **Une poignée retrouvée par son chemin.** La première liaison de `remove_dir_all` cherchait le
  dossier ouvert d'une étape par le chemin de l'étape, et a trouvé un dossier que la page avait ouvert
  plus tôt sous ce chemin. Règle : un dossier ouvert qui tient lieu d'une étape de la bibliothèque
  appartient à cet appel de la bibliothèque, et il est trouvé par l'appel et son niveau, jamais par un
  chemin seul.
- **Une réponse de Linux attendue dans un test pour les deux systèmes.** Le test d'un dossier
  remplacé après avoir été ouvert attendait la réponse de Linux, où l'interpréteur liste un dossier
  par `/proc`. Sur un Mac, il liste par le chemin et répond 501, comme le dit le code, et le test a
  échoué à sa vérification de la réponse avant de vérifier les dossiers : l'exécution sur le Mac n'a
  donc montré ni que rien n'avait été supprimé au mauvais endroit, ni le contraire. Règle : un test
  qui touche une voie qui diffère entre les systèmes déduit la réponse attendue de ce qu'il voit,
  vérifie l'état avant la réponse, et affiche l'état quand il échoue.
- **Une correction d'un traitement d'erreur vérifiée seulement contre son propre cas.** `b4a3307`
  répondait par un 501 à un `opendir` échoué sur un lien, pour le remplacement pour lequel elle avait
  été écrite, et aussi pour un lien vers un fichier et un lien brisé qui n'avaient jamais changé, là
  où le Rust natif donne une erreur qu'une page traite. `8d5a0c0` avait répondu juste aux deux.
  Règle : une modification d'un traitement d'erreur exécute les cas de cette erreur qui n'ont rien à
  voir avec la modification, avant le cas pour lequel elle a été écrite.
- **Un champ dans une variante d'une erreur qui ralentissait chaque instruction.**
  `Fault::Waited(String, u64)` gardait la taille de l'erreur d'une instruction, mais changeait
  l'endroit où le compilateur garde sa sorte, et `fib(27)` a pris 9 à 13 pour cent de plus côte à
  côte, 2 à 7 pour cent dans le benchmark. Le benchmark face à la version précédente l'a montré, une
  comparaison de programmes compilés de la même façon l'a ramené à la modification de `Fault`, et
  `offset_of!` a montré le champ déplacé. Règle : ce que renvoie chaque instruction garde sa
  disposition, `Fault::LAID_OUT` la vérifie quand le programme est compilé, et une ligne plus lente
  du benchmark est suivie jusqu'à sa cause avant la publication.
- **Des données de test à l'adresse de leur propre page.** Une page d'un test écrivait ses données
  dans un fichier qui portait le nom de la page sans extension, et la requête suivante a reçu ce
  fichier au lieu de la page. Règle : les données d'une page dans un test ont une extension ou vivent
  dans un dossier qui leur est propre.

## 0.1.8 (2026-12-01)

La 0.1.8 apporte des modifications pour ce que la vérification de la 0.1.7 sur un Mac a trouvé. Une
adresse ne trouve désormais un fichier que dans la graphie que garde son dossier, de sorte que, sur
le système de fichiers d'un Mac, qui ne distingue pas les majuscules des minuscules, `/UP` ne
devrait plus atteindre la page `UP.RS`, et que la liste des pages et les réponses devraient y
concorder comme sous Linux. Une requête qui trouve un verrou de fichier tenu le dit dans le journal
du serveur, si bien que le test de deux stockages en même temps voit l'attente dans le journal et
n'a plus besoin de `/proc/locks` de Linux. Les deux sont vérifiés sous Linux ; sur un Mac, ils ne
sont pas encore vérifiés. `measure.py` dit ce qu'il attend et combien de temps il a attendu, prend le seuil de la charge comme option, vérifie le
port avant de lancer un serveur et montre pourquoi un serveur s'est terminé. Cette section consigne
aussi ce que l'agent « Rusterpret Debugger » a trouvé en vérifiant la 0.1.7 sur un MacBook avec
Apple M5 Max. Les opérations de l'interface pour les programmes sont inchangées. La 0.1.8 a été
développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Une adresse dans sa graphie exacte

Sur le Mac, le test de la liste des pages a reçu 400 au lieu de 404 pour `/UP`. Le serveur cherchait
`UP.rs`, le système de fichiers du Mac a trouvé `UP.RS`, et le serveur l'a préparé, alors que la
liste des pages nomme ce fichier sans adresse, parce que `.RS` n'est pas l'extension d'une page. De
la même façon, `/INDEX` aurait trouvé `index.rs`, `/sub/PAGE` la page `sub/page.rs`, et une adresse
avec une lettre accentuée dans l'autre de ses deux formes le fichier avec la première. La source
d'une page n'a jamais été livrée.

Désormais, chaque partie d'une adresse doit être écrite comme le dossier la garde :

- Le serveur compare le chemin canonique du fichier qu'il a trouvé avec l'adresse. Là où ils sont
  identiques, rien de plus n'est lu. Sous macOS, cela suffit : `realpath` remplace chaque partie qui
  n'est pas un lien par le nom que garde le système de fichiers, qu'il demande avec `getattrlist`
  (dans les sources d'Apple de la bibliothèque C, `stdlib/FreeBSD/realpath.c`, avec le commentaire
  que cela « matters on case-insensitive filesystems »).
- Sous Linux, `realpath` garde la graphie de la requête, si bien qu'un dossier qui ne distingue pas
  les majuscules des minuscules ne montrerait pas la différence. Pour chaque partie de l'adresse, le
  serveur demande si le nom dont les majuscules et les minuscules sont échangées existe. Sur un
  système de fichiers ordinaire de Linux, il n'existe pas, et rien de plus n'est lu.
- Là où le chemin canonique diffère, parce qu'un lien se trouve sur le chemin ou que la graphie est
  autre, et là où le nom échangé existe ou le nom n'a aucune lettre, le serveur lit les dossiers
  sur le chemin et n'accepte l'adresse que si chaque partie est l'une de leurs entrées, octet pour
  octet.
- La redirection de `/blog` vers `/blog/` demande elle aussi la graphie exacte du dossier.

La liste des pages prend ses adresses par la même fonction : elle et les réponses ne peuvent donc
pas différer. Ce que cela coûte a été mesuré sous Linux avec la 0.1.7 et la 0.1.8 côte à côte,
2,000 requêtes par adresse à tour de rôle, deux fois (`research/2026-12-01-spelling`, et
`BENCHMARKS.md`) : au plus 10 µs de plus pour une page ou un fichier, 13 à 14 µs de plus pour un
fichier par un lien, et 0.32 à 0.33 ms de plus pour une page atteinte par un lien vers un dossier
de 1,000 fichiers, qui est lu en chemin. Lire un dossier à chaque requête aurait coûté 10 µs pour
14 entrées et 240 µs pour 1,000 en médiane (`folders.rs` dans ce dossier) : il n'est donc lu que là
où le chemin canonique ne peut pas montrer la graphie.

Sous Linux, la différence ne peut pas être montrée : le test réussit aussi avec la 0.1.7. Un
dossier qui ne distingue pas les majuscules des minuscules n'a pas pu être créé sur la machine
Linux, qui refuse à son runner les espaces de noms sans privilèges et FUSE. Seule une vérification
sur un Mac peut la montrer, et « Vérification de la 0.1.8 » dit où en est cette vérification.

### Une requête qui attend un verrou de fichier

Une page verrouille un fichier avec `File::lock`. Quand une autre requête ou un autre programme
tient le verrou, le serveur essaie désormais une fois sans attendre, écrit
`/vorgaenge waits for a file lock` (avec l'adresse de la requête) dans son journal, puis attend
comme avant. La page ne voit aucune différence : la tentative qui n'attend pas ne change rien quand
elle échoue, et la page continue quand elle tient le verrou. Le journal montre pourquoi une requête
ne répond pas, ce qui était invisible auparavant, parce qu'un verrou n'a pas de limite de temps.

Le test de deux stockages en même temps lisait `/proc/locks` pour voir que les deux requêtes
attendent le verrou que tient le test. macOS n'a pas de `/proc`, le test y échouait donc. Il attend
désormais deux de ces lignes du journal sur chaque système, vérifie ensuite qu'aucune réponse n'est
arrivée et que rien n'est stocké, et lit en plus `/proc/locks` là où il existe. Exécuté contre la
0.1.7, qui n'écrit aucune ligne de ce genre, le test échoue après 60 secondes avec « the server
never logged `/vorgaenge waits for a file lock` ».

### `measure.py` dit ce qu'il attend

Sur le Mac, la phase `install` attendait 5 minutes avant sa première exécution et une minute avant
chacune des suivantes sans rien afficher, parce que la charge moyenne d'un Mac en cours
d'utilisation est souvent supérieure à 0.9, et un serveur qui se terminait avant son adresse ne
donnait aucune raison. Désormais :

- Avant chaque attente d'une machine au repos, une ligne nomme le but, le seuil, la charge et
  l'attente la plus longue, et, après elle, une ligne dit combien de temps l'attente a duré et si le
  seuil a été atteint. `--load` fixe le seuil, 0.9 par défaut.
- Chaque attente est une ligne de `waits.tsv` dans le dossier des résultats, et la phase `report`
  montre un tableau des attentes et chacune de celles qui n'ont pas atteint le seuil.
- Le port est vérifié avant la première phase, puis de nouveau avant le démarrage de chaque
  serveur. Un port occupé met fin à la mesure avec un message qui le nomme.
- Un serveur qui se termine avant d'afficher son adresse est signalé avec son code de sortie et les
  20 dernières lignes de sa sortie standard et de sa sortie d'erreur standard.

### La 0.1.7 sur un Mac

L'agent « Rusterpret Debugger » a vérifié la 0.1.7 le 2026-12-01 sur un MacBook avec Apple M5 Max,
18 processeurs logiques, 64 GiB de mémoire et macOS 27.0.1, sur secteur, sous une charge partagée :
sur 49 relevés, un par minute de 17:09 à 17:57, pendant la vérification de la version candidate, la
charge moyenne de la dernière minute était entre 2.83 et 7.29, jamais sous le seuil de 0.9 de
`measure.py`. Le propriétaire a exécuté `cargo test` d'une version candidate de la 0.1.7 sur un Mac
du propriétaire avec Apple Silicon, avec le résultat nommé dans le journal des modifications de la
0.1.7.

- **L'installeur du README**, depuis l'étiquette `v0.1.7` sur GitHub, dans un répertoire personnel
  vide avec seulement `HOME`, `PATH` et `SHELL` : il a installé rustup, la toolchain et `rusterpret`
  0.1.7 en 142.36 secondes et s'est terminé par `Rusterpret 0.1.7 is installed.` Le premier
  démarrage a pris 8.55 secondes jusqu'à l'adresse. `hello.rs` a répondu `42`, puis `48` après le
  remplacement de `6 * 7` par `6 * 8`, depuis le même processus, sans redémarrage.
- **Les tests de l'étiquette `v0.1.7` :** 80 exécutés, 78 réussis, 2 échoués, 2 ignorés. Les deux
  échecs sont ceux que cette version traite : `/proc/locks` et `/UP`. Le test des documents a
  réussi.
- **L'exemple de stockage** sur la version candidate `9396fd0`, dont le code est celui de la 0.1.7 :
  deux formulaires pour A-101 l'un après l'autre ont tous deux répondu `303` avec
  `Location: /vorgaenge?erledigt=A-101`, le fichier contenait `A-101` une seule fois, A-101 était
  réglée après un arrêt avec SIGINT et un nouveau démarrage, et, avec le dossier en lecture seule,
  le formulaire pour A-102 a répondu 500 avec `Permission denied (os error 13)`, tandis que le
  fichier et la liste restaient tels qu'ils étaient. Deux requêtes au même verrou n'y ont pas été
  essayées.
- **Trois installations neuves mesurées** avec la phase `install` sur la même version candidate :
  13,299 réponses, toutes vérifiées et toutes 200. Les chiffres sont dans
  [`BENCHMARKS.md`](BENCHMARKS.md).
- **La 0.1.6 n'exécute pas la plupart des pages sur un Mac.** Dans les neuf tentatives du benchmark
  contre la 0.1.6, son serveur a répondu au programme de test `system.rs` par un 501, parce que la
  0.1.6 ne répond pas à `CCRandomGenerateBytes`, que la bibliothèque standard de macOS appelle pour
  les clés de chaque `HashMap` avec `RandomState`. La 0.1.7 y répond, et son benchmark est allé
  jusqu'au bout. Le benchmark de la 0.1.7 contre la 0.1.6 n'a donc pas pu être comparé sur le Mac.
  La prochaine comparaison là-bas est la 0.1.8 contre la 0.1.7, sur un Mac au repos.

### Tests

80 tests, comme dans la 0.1.7. Deux d'entre eux vérifient davantage :

- `pages_lists_what_answers_and_follows_no_link_to_a_folder` a trois fichiers de plus, `Hello.rs`,
  `cafe\u{301}.txt` avec l'accent comme caractère à part, et `2024/plain.txt`, et demande 17 adresses de
  plus qui doivent répondre 404 parce qu'elles écrivent un fichier ou un dossier autrement que le
  dossier ne le garde, parmi elles `/up`, `/hello`, `/readme`, `/SUB/page`, `/sub/PAGE`, `/SUB`,
  `/a/SELF/x.txt` par un lien et `/caf%C3%A9.txt` avec l'accent dans un seul caractère. `/Hello`,
  `/cafe%CC%81.txt`, `/2024/plain.txt` et `/a/self/x.txt` par un lien doivent répondre. Sous Linux,
  le test réussit aussi avec la 0.1.7, parce que le système de fichiers y distingue les majuscules
  des minuscules.
- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` attend deux lignes
  `/vorgaenge waits for a file lock` dans le journal avant de relâcher le verrou, et ne lit
  `/proc/locks` que là où il existe.
- Les nouvelles parties de `measure.py` ont tourné une fois dans un essai sous Linux : un port tenu
  par un autre programme, un serveur lancé pour un fichier qui n'existe pas, et des attentes avec un
  seuil de 100 et de 0.01. L'agent « Rusterpret Debugger » les a fait tourner à nouveau de son
  côté (voir « Vérification de la 0.1.8 »).

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py`, trois exécutions
chacun, sauf la phase `pause` avec 15 démarrages par ligne et la phase `pages` avec une exécution
par version, le 2026-12-01 entre 23:01 et 23:58, après le même démarrage de la machine que les
chiffres de la 0.1.1 à la 0.1.7. Le benchmark, les premiers démarrages et les phases `pause` et
`pages` ont été exécutés en alternance avec `rusterpret` 0.1.7 tel qu'installé depuis crates.io.
Pour les quatre voies de l'interface et pour la mesure `endurance`, les chiffres de la 0.1.7 sont
ceux de sa propre section, mesurés huit heures plus tôt. Les autres processus ont utilisé 0.03 à
0.06 processeur pendant chaque exécution qui les compte. Le coût du contrôle de la graphie a été
mesuré après coup avec un programme qui lui est propre, la 0.1.7 et la 0.1.8 côte à côte. Les
chiffres sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **Une installation neuve sous Linux** demande 39 à 43 secondes de mise en place unique, contre
  41 à 44 pour la 0.1.7, ce qui dépend du réseau. Ensuite, la première requête après un démarrage
  du serveur prend 29.3 à 30.1 ms pour `examples/calculator.rs` et 47.1 à 47.5 ms pour la page et
  le module de `examples/vorgaenge`, une requête inchangée 0.28 à 0.29 ms et 0.39 à 0.51 ms, et la
  première requête après une modification 5.9 à 6.3 ms et 22.2 à 22.6 ms, comptés depuis la fin de
  l'enregistrement, avec un client en Python.
- **Les pages répondent aussi vite que dans la 0.1.7.** Les requêtes du benchmark, le démarrage,
  `fib(27)`, la limite de pas et le stockage d'une affaire prennent autant de temps que dans la
  0.1.7, sauf une ligne nommée plus bas. Les préparations de `endurance`, mesurées à huit heures
  d'intervalle, prennent autant de temps ou jusqu'à 1.7 pour cent de plus, et la mémoire est la
  même. `math.rs` et `integers.rs` ont été 1.5 à 4.5 pour cent plus rapides dans chaque exécution,
  avec les mêmes pas.
- **Le contrôle de la graphie coûte au plus 0.010 ms** pour une page ou un fichier, 0.013 à
  0.014 ms pour un fichier par un lien, et 0.32 à 0.33 ms pour une page par un lien vers un dossier
  de 1,000 fichiers. La liste de l'exemple de stockage se situait 0.02 à 0.03 ms plus haut dans
  chaque exécution du benchmark ; côte à côte, elle a pris autant de temps que dans la 0.1.7.
- **MCP sur l'entrée standard** a pris 0.102 à 0.107 ms pour une petite page inchangée, contre
  0.085 à 0.089 ms dans la section de la 0.1.7, mesurée huit heures plus tôt. Côte à côte, les deux
  versions ont pris le même temps.
- **Le programme est 0.5 pour cent plus gros :** 1,366,728 octets au lieu de 1,359,824. Le premier
  démarrage avec un dossier de cache vide prend 14.60 à 14.80 s jusqu'à l'affichage de l'adresse,
  0.0 à 0.4 s de plus que la 0.1.7 dans chaque paire.

### Vérification de la 0.1.8

- 80 tests dans `tests/acceptance.rs`, tous sous Linux. 79 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur.
- Les deux tests modifiés ont aussi tourné contre la 0.1.7 : le test du stockage y échoue après
  60 secondes, parce que la 0.1.7 n'écrit aucune ligne quand une requête attend un verrou, et le
  test de la liste des pages y réussit, parce que le système de fichiers de la machine Linux
  distingue les majuscules des minuscules.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `39cb19e`, dont le
  code est le code publié, avec `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du
  programme et du paquet de fuzzing, les 80 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (79 réussis, un laissé de côté avec sa raison), la vérification avec
  le client TypeScript officiel pour MCP (33 vérifications sur chaque transport), l'exécution
  aléatoire approfondie avec la nouvelle graine 1796166105 et 20,000 tours, trois minutes de
  fuzzing pour chacune des quatre cibles (rien trouvé dans ce budget) et `cargo package`. Repris
  d'une exécution antérieure : rien. Omis : Miri et Loom, parce que le script n'a trouvé ni
  `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`. Incomplet : rien. Aucune planification n'est
  en place, et l'exécution le dit.
- Une vérification indépendante par l'agent « Rusterpret Debugger » en vrai HTTP sur la machine
  Linux, avec une compilation qui lui est propre sur `39cb19e`, dont le code est le code publié, et
  un dossier de cache vide pour chaque serveur : la première page du README, `42` et `48` depuis le
  même processus ; deux formulaires pour le stockage envoyés pendant que l'agent tenait lui-même le
  verrou, pour lesquels le serveur a écrit deux lignes `/vorgaenge waits for a file lock` dans son
  journal, n'a envoyé aucun octet avant que le verrou soit relâché, puis a répondu `303` et a
  stocké chacune des deux affaires une seule fois, et un troisième formulaire qui n'a rien ajouté ;
  huit adresses dans une autre graphie d'un fichier, d'un dossier ou d'un lien, toutes 404, tandis
  que les bonnes graphies et les liens ont répondu, et que chaque adresse de `pages` a répondu ; et
  les trois nouvelles parties de `measure.py` : un port occupé, un serveur qui se termine avant son
  adresse, et un seuil de la charge avec son rapport. Les six points ont tous réussi. Un constat : un port occupé
  n'a été signalé qu'après cinq minutes et 28 secondes, après l'attente d'une machine au repos, la
  toolchain et la compilation, parce que le port n'était vérifié qu'avant chaque serveur.
  `measure.py` le vérifie désormais avant la première phase et s'arrête aussitôt ; aucun code du
  programme n'a changé pour cela. Le premier démarrage d'une installation neuve de `39cb19e` avec un
  dossier de cache vide y a pris 14.90 s jusqu'à l'adresse, dont 14.89 s pour la préparation de la
  bibliothèque standard.
- Pas encore vérifié sur un Mac : `cargo test` et les nouvelles parties de `measure.py` de la
  version candidate `c524216`, qui est `6d79c1b` avec la vérification anticipée du port, doivent y
  être exécutés par l'agent « Rusterpret Debugger » dès que le propriétaire libère le Mac. Sous
  Linux, le test de la liste des pages réussit aussi avec la 0.1.7, si bien qu'aucune exécution ne
  montre encore si `/UP` répond désormais 404 sur un Mac.
- Les mesures ont été exécutées avec `measure.py` sur le code qui est publié, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail, et a donné le résultat que
  nomme le tableau. Le premier démarrage de la commande installée y a pris 15.9 s, pendant que
  `testctl.py full` tournait à côté. Une ligne n'a pas été répétée : l'ouverture d'une page dans un
  navigateur, parce que le navigateur de cette machine n'a pas le droit d'ouvrir des adresses
  locales.
- Non exécuté : quoi que ce soit sous Windows, un vrai navigateur, un produit d'assistant connecté
  au serveur MCP, les phases `written` et `long` de `measure.py`, une mesure de plusieurs heures,
  plus de quatre clients à la fois, un dossier sous Linux qui ne distingue pas les majuscules des
  minuscules, et le benchmark sur un Mac au repos.

### Publication de la 0.1.8

Publié le 2026-12-02 : le commit `b1f996b` avec l'étiquette `v0.1.8` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.8 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.8 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 10.2 secondes, la compilation 8.7 secondes. Le premier démarrage de la commande installée a pris 17.5 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` depuis un clone neuf : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,366,816 octets, 88 de plus que le build dans le checkout. Cela n'a pas été examiné.
- Le stockage avec la commande installée, sur une copie de `examples/ablage/` issue du clone neuf : pendant que la vérification tenait elle-même le verrou du stockage, deux formulaires pour A-101 et A-103 ont été envoyés. Le journal du serveur a montré deux lignes `/vorgaenge waits for a file lock`, et aucune réponse n'est arrivée avant que le verrou soit relâché. Les deux formulaires ont ensuite reçu la réponse `303 See Other` avec leur `Location`, et chacune des deux affaires a été stockée une seule fois. Un troisième formulaire pour A-101 a reçu la réponse `303` et n'a rien ajouté.
- Le client TypeScript officiel pour MCP, avec la commande installée sur une copie de `examples/site` : onze outils, trois prompts, les fichiers du dossier comme ressources, et `42` renvoyé par l'outil `run` pour `/double` avec `x=21` ; avec un port, la même chose, et `42` obtenu par `curl` pendant que le client était connecté.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.7, l'a remplacé par la 0.1.8 en 7.8 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard et a affiché son adresse au bout de 14.8 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.7 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.8. 31.0 secondes au total, 7.7 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, dont le premier démarrage a pris 15.0 secondes, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `b1f996b` avec l'étiquette `v0.1.8`, a passé `cargo test` avec 80 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. La 0.1.8 n'est pas encore vérifiée sur un Mac ; l'agent « Rusterpret Debugger » y exécute la version candidate `c524216` dès que le propriétaire libère le Mac.

### Pas encore pris en charge dans la 0.1.8

Tout ce qui est listé pour la 0.1.7 reste valable, sauf « Vérifié sur un Mac seulement par ses
tests », « Une adresse sur un système de fichiers qui ignore la casse » et « Un test a besoin de
Linux », que remplace le premier point ci-dessous. Pour la seconde plateforme :

- **La 0.1.8 n'est pas encore vérifiée sur un Mac.** La 0.1.7 y a été vérifiée à la main. Si `/UP`
  répond désormais 404 sur un Mac, si le test de deux stockages y réussit, et quelle est la vitesse
  de la 0.1.8 sur un Mac au repos face à la 0.1.7, cela n'est pas connu tant qu'une exécution sur
  un Mac ne l'a pas montré.
- **La graphie d'une adresse là où aucune vérification ne l'a atteinte.** Sous Linux, un dossier qui
  ne distingue pas les majuscules des minuscules prend la voie qui lit les dossiers. Cette voie n'a
  tourné sous Linux que pour des noms sans lettre et pour des liens, parce qu'aucun dossier de ce
  genre n'a pu y être créé. Un système de fichiers du Mac sur lequel `getattrlist` ne donne pas le
  nom que garde le dossier, et un système de fichiers qui ignore la forme des lettres accentuées
  mais pas la casse, n'ont pas été essayés.
- **Une adresse par un lien lit les dossiers sur son chemin.** Pour un lien vers un dossier de
  1,000 fichiers, cela a pris 0.32 à 0.33 ms de plus par requête sur la machine Linux.

### Erreurs de la 0.1.8 et leurs enseignements

- **Un test qui ne tenait que sur son propre système de fichiers.** Le test de la liste des pages
  demandait `/UP` et réussissait sous Linux dans chaque version, parce que les systèmes de fichiers
  y distinguent les majuscules des minuscules. Le serveur s'y fiait sans le dire, et la première
  exécution sur un Mac l'a montré. Règle : là où le serveur fait d'un nom un fichier, il compare le
  nom qu'il a trouvé avec celui qui lui a été demandé, et le test demande les graphies qu'un autre
  système de fichiers accepterait.
- **Une machine nommée sans sa propre sortie.** Le journal des modifications de la 0.1.7 nommait le
  Mac de l'exécution du propriétaire un MacBook avec Apple M5, alors qu'aucune sortie de ce Mac ne
  le disait, et un message antérieur avait nommé un Mac Studio. De quel Mac il s'agissait n'est pas
  connu : il est donc désormais appelé un Mac du propriétaire avec Apple Silicon. Règle : une
  machine est nommée d'après ce qu'elle a elle-même affiché, comme `sysctl -n hw.model`, et sinon
  seulement dans la mesure où cela est connu.
- **Une attente sans ligne.** `measure.py` attendait jusqu'à cinq minutes une machine au repos sans
  rien afficher, et sur un Mac en cours d'utilisation, cela ressemblait à un blocage. Règle : une
  attente qui peut durer plus de quelques secondes dit ce qu'elle attend et combien de temps au
  plus, et ensuite combien de temps elle a pris.
- **Une vérification venue trop tard.** La première correction de `measure.py` vérifiait le port
  avant chaque serveur, et la phase `install` lance son premier serveur après la toolchain et la
  compilation, si bien qu'un port occupé n'apparaissait qu'après plus de cinq minutes. La
  vérification indépendante l'a trouvé. Règle : ce qui peut être vérifié avant le long travail est
  vérifié avant lui, même quand il est vérifié de nouveau plus tard.

## 0.1.7 (2026-12-01)

La 0.1.7 prépare la seconde plateforme et mesure la première. La bibliothèque standard de macOS sur
Apple Silicon peut désormais être interprétée sous Linux : une option fait préparer au serveur la
bibliothèque de `aarch64-apple-darwin` et analyser chaque page pour cette cible, et les exécutions
approfondies des tests exécutent les tests de cette façon. Ce que cette bibliothèque demande au
système reçoit une réponse : ses appels pour les fichiers, ses nombres aléatoires, son mutex et le
sémaphore qui met un thread en attente, et les réductions NEON qu'utilise `is_ascii`. `Instant` suit
une horloge qui lui est propre et qui ne recule jamais. `measure.py` mesure une installation neuve
étape par étape, de rustup à la première requête après une modification, et garde chaque réponse.
Sous Linux, tout cela a tourné pour cette version. Sur un Mac, le propriétaire a exécuté à la main
les tests d'une version candidate, et tous ont réussi sauf trois, nommés sous « Vérification de
la 0.1.7 ». Le reste de la vérification sur un Mac est ouvert, avec les étapes de `CONTRIBUTING.md`,
et son résultat entrera dans une version ultérieure. Les opérations de l'interface pour les
programmes sont inchangées. La 0.1.7 a été développée et testée sous Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### La bibliothèque standard de macOS, interprétée sous Linux

Avec `RUSTERPRET_TARGET=aarch64-apple-darwin`, le serveur prépare la bibliothèque standard pour
cette cible, dans un dossier qui lui est propre à l'intérieur du dossier de cache, dont le nom se
termine par `-for-aarch64-apple-darwin`, et les processus d'analyse analysent chaque page pour elle.
Le MIR que l'interpréteur exécute alors est le MIR de macOS : d'autres fonctions de la bibliothèque
C, d'autres constantes, d'autres dispositions en mémoire, et les chemins NEON de `core`. Il
s'exécute sous Linux : ce que le système répond vient donc de Linux, traduit là où les deux
numérotent les choses différemment. Ce n'est pas une vérification de macOS. Cela trouve ce
qu'atteint la bibliothèque de macOS avant qu'un Mac soit à disposition, et chaque appel trouvé
reçoit désormais une réponse. L'option sert aux tests. Sans elle, rien ne change.

Les appels que la bibliothèque de macOS a faits, et ce que l'interpréteur fait pour eux :

- `CCRandomGenerateBytes` et `getentropy` : des octets aléatoires, de la même source que `getrandom`
  sous Linux, pour les clés de `HashMap`.
- `pthread_mutex_lock`, `pthread_mutex_trylock` et `pthread_mutex_unlock`, avec `init`, `destroy`
  et les attributs, qui ne font rien : le `Mutex` de la bibliothèque sous macOS. Une requête
  s'exécute sur un seul thread, l'interpréteur note donc quels mutex sont tenus. `trylock` sur un
  mutex tenu répond `EBUSY`, et un second `lock` sur un mutex tenu, qui attendrait indéfiniment, met
  fin à la requête avec un 501.
- `dispatch_semaphore_create`, `dispatch_semaphore_wait`, `dispatch_semaphore_signal`,
  `dispatch_time` et `dispatch_release` : la façon dont la bibliothèque met un thread en attente sous
  macOS. Le compteur est gardé dans la mémoire de la requête. Une attente sans limite de temps avec
  un compteur à zéro, à laquelle aucun autre thread ne pourrait mettre fin, met fin à la requête avec
  un 501, et une attente avec une limite répond que le temps est écoulé.
- `__error` et `strerror_r` : l'emplacement de `errno` et le texte d'une erreur, comme
  `__errno_location` et `__xpg_strerror_r` sous Linux. Le texte est demandé à l'hôte avec le numéro
  de l'hôte.
- `_tlv_atexit` : les destructeurs des valeurs locales au thread, comme `__cxa_thread_atexit_impl`
  sous Linux.
- `pthread_threadid_np` : le numéro du thread, soit le numéro de processus, comme sous Linux.
- `simd_reduce_max` et `simd_reduce_min` sur des voies d'entiers sont traduites en code, parce que
  `vmaxvq_u8` de NEON dans `is_ascii` les utilise.

### Les fichiers sous macOS

Les quinze appels pour les fichiers auxquels la 0.1.6 répond sont ceux de Linux. Sous macOS, la
bibliothèque standard ouvre un fichier avec `open`, demande ses données avec `fstat`, `stat` et
`lstat` et `struct stat` au lieu de `statx`, se positionne avec `lseek`, raccourcit avec
`ftruncate`, et rend `sync_all` et `sync_data` durables avec `fcntl` et `F_FULLFSYNC` (51). Ce sont
désormais des entrées de la table de l'hôte, à côté des appels de Linux, et `struct stat` est écrite
champ par champ selon la disposition de macOS, avec la date de création. Le brouillon de ces appels
avait été écrit dans le worktree de la branche de la plateforme et jamais compilé. Il a été compilé
et vérifié pour cette version.

Les deux systèmes numérotent les choses différemment, et l'interpréteur traduit à la frontière :

- Les drapeaux de `open` et les commandes de `fcntl` sont lus avec les numéros de la cible et
  traduits en ceux de l'hôte : `O_CREAT` vaut `0x200` sous macOS et `0o100` sous Linux,
  `F_DUPFD_CLOEXEC` 67 et 1030. Un drapeau sans équivalent sur l'hôte met fin à la requête avec un
  501 et nomme les drapeaux.
- Une erreur de l'hôte est communiquée à la page avec le numéro que la cible lui donne :
  `EWOULDBLOCK` vaut 35 sous macOS et 11 sous Linux, `ENOTEMPTY` 66 et 39. Treize numéros sont
  traduits, ceux des erreurs des appels pour les fichiers que les deux systèmes numérotent
  différemment, tirés de libc 0.2.191, qu'utilise la bibliothèque standard de la toolchain
  épinglée. `strerror_r` retraduit le numéro avant de demander le texte à l'hôte.
- La cible est lue une fois par processus, pas à chaque requête.

Sur un Mac, l'hôte et la cible sont les mêmes, et rien n'est traduit : les drapeaux de `open` vont
au système tels que la page les a donnés, comme sous Linux pour Linux, si bien qu'un drapeau hors de
la table, comme `O_LARGEFILE`, est transmis comme dans la 0.1.6. Interprétés pour macOS sous
Linux, les 22 cas de `files.rs` répondent comme le programme natif sous Linux, une fois les numéros
d'erreur de sa sortie remplacés par ceux de macOS. Avec `F_FULLFSYNC` retiré de la table, le même
test s'arrête à l'entrée 10 avec un 501 : l'appel est donc atteint.

### La clé de la bibliothèque de threads

`pthread_key_t` a quatre octets sous Linux et huit sous macOS, et `pthread_key_create` en écrivait
quatre. Une clé dont la variable n'était pas à zéro avant l'appel gardait les quatre octets
supérieurs de ce qui s'y trouvait, une valeur fausse sans erreur. Les notes de la branche de la
plateforme l'avaient consigné, et c'est corrigé pour cette version : la clé est écrite dans la
largeur de la cible. `process.rs` fait commencer ses clés à la plus grande valeur et dit si elles
sont petites, comme elles le sont nativement, et avec l'ancienne largeur, la bibliothèque de macOS
interprétée sous Linux répond `false` là où le Rust natif répond `true`. Sous Linux, rien ne change.

### `Instant` avec une horloge qui lui est propre

`clock_gettime` répondait à chaque horloge avec l'heure système, si bien qu'un `Instant` suivait
l'horloge murale et pouvait reculer quand l'horloge était réglée. Seule l'horloge `CLOCK_REALTIME`,
numéro 0 sous Linux et sous macOS, lit désormais l'heure système. Chaque autre horloge compte depuis
le début de la requête en partant d'un jour, de sorte qu'un `Instant` peut être reculé d'un jour au
plus, comme nativement sur une machine qui tourne depuis un jour.

### Une installation neuve, mesurée

La feuille de route demande des chiffres à comparer : l'installation depuis un environnement neuf,
et, séparément les unes des autres, la première requête après le démarrage du serveur, la première
requête après une modification et les requêtes répétées de la page préparée, la mise en place
unique étant indiquée à part. La phase `install` de `measure.py` fait cela. L'agent
« Rusterpret Debugger » a passé en revue sa première version avant qu'aucun chiffre n'en soit tiré
et a trouvé cinq choses qui auraient rendu ses chiffres impossibles à recalculer :

- Elle compilait le programme et lançait l'ancienne version avant de commencer, ce qui réchauffait
  les caches et demandait un second programme. Elle transmettait aussi au serveur l'environnement de
  la session, dans lequel `RUSTERPRET_TARGET` ou `RUSTERPRET_GATE` auraient pu être définies. La
  phase ne compile maintenant plus rien, et chaque étape ainsi que le serveur reçoivent
  l'environnement nettoyé.
- Elle ne regardait pas les réponses : la première requête et les requêtes inchangées jetaient le
  corps, et la « modification » était un commentaire, si bien que l'ancien et le nouveau corps
  valaient tous deux `16`. Chaque réponse est désormais vérifiée pour son statut, sa version, la
  façon dont elle a été préparée et son corps, chaque modification est une nouvelle valeur, et
  chaque réponse est une ligne d'un fichier brut.
- Le premier démarrage incluait la préparation de la bibliothèque standard, et le temps d'un
  rechargement commençait avant que le fichier soit écrit. Les deux sont désormais séparés.
- La médiane était la plus haute des deux valeurs centrales, la méthode du p95 n'était pas nommée,
  et la toolchain était fixée dans le script et absente du rapport. La médiane est maintenant
  `statistics.median`, et le rapport nomme la méthode du p95, `rustc -vV`, le commit et la source
  des exemples.
- Sur un système sans `/proc`, comme macOS, le script se serait arrêté au premier autre processus :
  un attribut et une méthode portaient le même nom. C'est corrigé, et un essai a exécuté sous Linux
  le chemin que prend macOS.

### Tests

80 tests, deux de plus que la 0.1.6 :

- `reductions_over_vector_lanes_answer_like_native_rust` exécute `tests/programs/lanes.rs`, qui
  réduit des vecteurs de six types entiers avec `vmaxvq` et `vminvq` sur `aarch64` et avec des
  itérateurs ailleurs, et interroge `is_ascii`. Interprété pour `aarch64-apple-darwin` sous Linux, il
  concorde avec l'exécution native sur x86_64 pour chaque échantillon.
- `instant_follows_a_clock_of_its_own_like_native_rust` vérifie, par comparaison avec le Rust natif,
  qu'un `Instant` n'est pas l'heure système, qu'il ne recule pas sur de nombreuses lectures, et qu'on
  peut le reculer d'une minute. Avec l'ancienne horloge, la première réponse diffère.
- Modifié : `files_answer_like_native_rust` remplace les numéros d'erreur de la sortie native par
  ceux de macOS quand l'option nomme une cible d'Apple. `files.rs` ouvre aussi, dans son cas 17, un
  fichier avec `O_LARGEFILE` sous Linux sur x86_64. `process.rs` fait commencer les clés de la
  bibliothèque de threads à la plus grande valeur et dit si elles sont petites.
- `testctl.py` a un nouveau domaine, `foreign-target`, dans `nightly` et `full` : tous les tests avec
  `RUSTERPRET_TARGET=aarch64-apple-darwin`. Un test est laissé de côté avec sa raison, parce qu'il
  compare du code vectoriel de x86_64 avec l'exécution native sur x86_64. Le test qui nomme l'appel
  pour le listage d'un dossier y a aussi tourné une fois que `open` a reçu une réponse, et il n'est
  plus laissé de côté.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py`, trois exécutions
chacun, sauf la phase `pause` avec 15 démarrages par ligne et la phase `pages` avec une exécution
par version, après le même démarrage de la machine que les chiffres de la 0.1.1 à la 0.1.6. Le
benchmark, les premiers démarrages et les phases `pause` et `pages` ont été exécutés en alternance
avec `rusterpret` 0.1.6 tel qu'installé depuis crates.io. Pour les quatre voies de l'interface et
pour la mesure `endurance`, les chiffres de la 0.1.6 sont ceux de sa propre section, mesurés la
veille. Les autres processus ont utilisé 0.02 à 0.04 processeur pendant chaque exécution qui les
compte. Une comparaison a été mesurée après coup avec un programme qui lui est propre : la requête
sur une version réutilisée, côte à côte. Les chiffres sont dans [`BENCHMARKS.md`](BENCHMARKS.md)
avec leur méthode.

- **Une installation neuve sous Linux** demande 41 à 44 secondes de mise en place unique : rustup
  en 0.7 s, la toolchain de 1.5 GB en 19 à 22 s, `cargo install` en 6.6 à 6.7 s, et la bibliothèque
  standard en 14.2 à 14.5 s au premier démarrage. La première requête qui suit prend 106 à 111 ms.
- **Le travail avec la commande installée :** après un démarrage du serveur avec la bibliothèque
  préparée, la première requête prend 29.3 à 29.7 ms pour `examples/calculator.rs` et 46.9 à
  47.2 ms pour la page et le module de `examples/vorgaenge`. Une requête inchangée prend 0.27 à
  0.29 ms et 0.37 à 0.50 ms, la première requête après une modification 6.0 à 6.2 ms et 22.0 à
  22.7 ms, comptés depuis la fin de l'enregistrement, avec un client en Python.
- **Les pages répondent aussi vite que dans la 0.1.6.** Une requête après une modification,
  `fib(27)`, la limite de pas, le démarrage, le stockage et les quatre voies de l'interface prennent
  autant de temps que dans la 0.1.6, les préparations de `endurance` autant ou un peu moins, et la
  mémoire est la même. Une ligne était plus haute dans chaque exécution du benchmark, une requête sur
  une version réutilisée d'une page de 7 lignes, 0.161 à 0.204 ms contre 0.142 à 0.160 ms. Côte à
  côte, en quatre tours de 5,000 requêtes, la 0.1.7 a été plus lente dans deux tours et plus rapide
  dans deux.
- **Trois programmes de test ont été plus rapides dans chaque exécution,** avec les mêmes pas :
  `math.rs` de 2.2 à 5.5 pour cent, `integers.rs` de 0.4 à 2.0 pour cent et `abstractions.rs` de
  0.2 à 12.1 pour cent. La 0.1.7 n'a rien changé de ce qu'ils exécutent.
- **Le programme est 1.6 pour cent plus gros :** 1,359,824 octets au lieu de 1,338,992, compilé en
  6.58 secondes au lieu de 6.46. Le premier démarrage avec un dossier de cache vide prend 14.57 à
  14.74 s jusqu'à l'affichage de l'adresse, comme avant.

### Vérification de la 0.1.7

- 80 tests dans `tests/acceptance.rs`, tous sous Linux. 79 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur.
- Nouveaux tests et tests modifiés par rapport à la 0.1.6 : les deux nouveaux tests et les
  modifications listées plus haut. Tous comparent avec le Rust natif : `lanes.rs` et `instant.rs`
  avec les mêmes fonctions appelées nativement, `files.rs` et `process.rs` avec des programmes
  natifs qui leur sont propres.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `4086c12`, dont le
  code est le code publié, avec `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du
  programme et du paquet de fuzzing, les 80 tests, les mêmes tests avec la bibliothèque standard de
  macOS interprétée sous Linux (79 réussis, un laissé de côté avec sa raison), la
  vérification avec le client TypeScript officiel pour MCP (33 vérifications sur chaque
  transport), l'exécution aléatoire approfondie avec la nouvelle graine 1796141905 et 20,000 tours,
  trois minutes de fuzzing pour chacune des quatre cibles (rien trouvé dans ce budget) et
  `cargo package`. Repris d'une exécution antérieure : rien. Omis : Miri et Loom, parce que le
  script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`. Incomplet : rien. Aucune
  planification n'est en place, et l'exécution le dit.
- Une vérification indépendante par l'agent « Rusterpret Debugger » en vrai HTTP, avec une
  compilation qui lui est propre sur `0db80f3`, dont le code est le code publié : une installation
  neuve à partir de `CARGO_HOME` et `RUSTUP_HOME` vides, la première page du README, une
  modification du module de `examples/vorgaenge` avec une erreur de type et sa correction, des
  versions réutilisées et un redémarrage, le stockage de `examples/ablage` avec deux formulaires
  retenus au verrou, un formulaire répété, un redémarrage, un dossier en lecture seule et `--api`,
  le même stockage avec la bibliothèque standard de macOS interprétée sous Linux, `WouldBlock` avec
  le numéro 35 pour macOS et 11 pour Linux, et 20 lignes des fichiers bruts de la phase `install`, à
  partir desquelles il a recalculé la médiane et le p95 d'une ligne de tableau. Les sept critères
  ont tous réussi.
- Les mesures ont été exécutées avec `measure.py` sur le code qui est publié, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail, et a donné le résultat que
  nomme le tableau. Le premier démarrage de la commande installée y a pris 17.8 s, pendant que
  `testctl.py full` tournait à côté. Une ligne n'a pas été répétée : l'ouverture d'une page dans un
  navigateur, parce que le navigateur de cette machine n'a pas le droit d'ouvrir des adresses
  locales.
- Sur un Mac, le propriétaire a exécuté `cargo test` de la version candidate `9396fd0`, dont le code
  est le code publié, sur un Mac du propriétaire avec Apple Silicon : 82 tests, 77 réussis,
  3 échoués, 2 ignorés. `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` lit
  `/proc/locks`, que macOS n'a pas. `documents_and_installer_stay_in_step` a échoué parce que ce
  commit se trouvait au milieu d'une série de traductions, comme il échoue aussi sous Linux. Et
  `pages_lists_what_answers_and_follows_no_link_to_a_folder` a reçu 400 au lieu de 404 pour `/UP`,
  parce que le système de fichiers du Mac ne distingue pas les majuscules des minuscules (voir « Pas
  encore pris en charge »). Les corrections viennent dans la 0.1.8.
- Non exécuté : le reste de la vérification sur un Mac, quoi que ce soit sous Windows, un vrai
  navigateur, un produit d'assistant connecté au serveur MCP, les phases `written` et `long` de
  `measure.py`, une mesure de plusieurs heures, plus de quatre clients à la fois, un stockage sur un
  disque sans pièces mobiles ou sur un système de fichiers en réseau.

### Publication de la 0.1.7

Publié le 2026-12-01 : le commit `5131bab` avec l'étiquette `v0.1.7` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.7 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.7 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 9.2 secondes, la compilation 7.4 secondes. Le premier démarrage de la commande installée a pris 15.3 secondes jusqu'à l'affichage de l'adresse, avec la préparation de la bibliothèque standard. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` depuis un clone neuf : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,359,928 octets, 104 de plus que le build dans le checkout. Cela n'a pas été examiné.
- Le stockage avec la commande installée : sur une copie de `examples/ablage/`, elle a répondu au formulaire pour A-101 par `303 See Other` et `Location: /vorgaenge?erledigt=A-101`, a écrit `A-101` dans `.daten/erledigt.txt`, et a montré A-101 comme réglée après avoir été arrêtée avec SIGINT puis relancée. Avec `.daten` en lecture seule, le formulaire pour A-102 a reçu la réponse 500 avec `Permission denied (os error 13)`, et la liste et le fichier sont restés tels qu'ils étaient. Une fois lancée avec `--api`, elle a répondu au même formulaire par un 501.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.6, l'a remplacé par la 0.1.7 en 7.9 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard et a affiché son adresse au bout de 15.4 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.6 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.7. 29.2 secondes au total, 7.6 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `5131bab` avec l'étiquette `v0.1.7`, a passé `cargo test` avec 80 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. L'interface pour les programmes n'a pas changé dans la 0.1.7 et n'a pas été essayée avec la commande installée. Sur le Mac, le propriétaire exécute à la main l'installeur comme étape suivante de la vérification.

### Pas encore pris en charge dans la 0.1.7

Tout ce qui est listé pour la 0.1.6 reste valable, sauf « Linux seulement » : les appels de macOS
pour les fichiers reçoivent désormais une réponse, et ils sont vérifiés comme le dit cette section.
Pour la seconde plateforme :

- **Vérifié sur un Mac seulement par ses tests.** Les appels de macOS sont vérifiés avec sa
  bibliothèque standard interprétée sous Linux, et le propriétaire a exécuté sur un Mac les tests
  d'une version candidate, dont trois ont échoué. La vitesse d'un Mac et le fonctionnement de
  l'installeur sur un Mac restent ouverts jusqu'à ce que le propriétaire rende compte du reste de la
  vérification.
- **Une adresse sur un système de fichiers qui ignore la casse.** Sur un Mac, dont le système de
  fichiers ne distingue pas par défaut les majuscules des minuscules, l'adresse `/UP` trouve la page
  `UP.RS`, que la liste des pages nomme sans adresse, et de la même façon `/INDEX` trouverait
  `index.rs`. Comme avant, la source d'une page n'est jamais livrée.
- **Treize numéros d'erreur sont traduits** entre Linux et macOS, ceux des appels pour les fichiers
  que les deux systèmes numérotent différemment. Un autre numéro passe tel quel, ce qui ne compte que
  quand la bibliothèque de macOS est interprétée sous Linux.
- **Un test a besoin de Linux :** le test de deux stockages en même temps lit `/proc/locks` pour
  voir que les deux requêtes attendent le verrou. macOS n'a pas de `/proc`.

### Erreurs de la 0.1.7 et leurs enseignements

- **Un brouillon jamais compilé.** Les appels de macOS pour les fichiers ont été écrits le
  2026-11-30 dans le worktree de la branche de la plateforme et y sont restés, ni commités ni
  compilés, quand cette session s'est terminée. Ils ont été trouvés parce que les notes de cette
  session ont été lues avant le début de tout travail, la règle de la 0.1.0. Compilé pour la
  première fois, le brouillon a compilé, et la première exécution des fichiers de macOS sous Linux a
  aussitôt trouvé son premier défaut : le numéro d'erreur était traduit pour la page, mais son texte
  était demandé à Linux avec le numéro de macOS, si bien que `ENOTEMPTY` se lisait « Object is
  remote ». Règle : un numéro qui passe d'un système à l'autre est traduit dans les deux sens, et la
  comparaison montre le numéro et le texte.
- **Une mesure qui ne regardait pas ses réponses.** La première version de la phase `install`
  chronométrait des requêtes, jetait les corps et modifiait un commentaire : un corps faux aurait
  donc été chronométré comme s'il était juste. La revue par l'agent « Rusterpret Debugger » l'a
  trouvé avant qu'aucun chiffre ne soit tiré de la phase. Règle : une mesure vérifie chaque réponse
  qu'elle chronomètre, la garde comme ligne brute, et une modification qu'elle chronomètre change une
  valeur.
- **Un chemin pour un autre système qui n'avait jamais tourné.** Le repli de `measure.py` pour les
  systèmes sans `/proc` se serait arrêté au premier autre processus, parce qu'un attribut et une
  méthode portaient le même nom. Il avait été écrit pour le Mac et jamais exécuté. Règle : un chemin
  écrit pour une autre plateforme est exécuté une fois sur celle-ci, en simulation, avant d'être
  décrit comme fonctionnel.
- **La même erreur à nouveau, le même jour.** Les options qui réduisent un essai de la phase
  `install` définissent un attribut `starts`, et `starts` est aussi une phase. L'essai n'a exécuté
  que `install`, si bien que la mesure de la publication a été la première exécution à demander la
  phase `starts`, et elle s'y est arrêtée avec une `TypeError` après `benchmarks` et `pause`, qu'elle
  avait gardées. Les nombres que fixent ces options portent maintenant d'autres noms, les phases
  restantes ont été exécutées à nouveau à partir du début de `starts`, et `measure.py` vérifie avant
  de commencer que chaque phase qu'on lui demande est une méthode. Règle : une erreur qui vient
  d'être corrigée à un endroit est recherchée dans tout le fichier, et une vérification qui la
  trouve s'exécute avant le long travail.
- **Une traduction qui changeait Linux.** La première version de la table des drapeaux traduisait
  chaque `open`, aussi sous Linux pour Linux, si bien qu'un drapeau hors de la table que la 0.1.6
  transmettait aurait mis fin à la requête avec un 501. Cela a été trouvé en relisant la
  modification avant la mesure, et le cas 17 de `files.rs` ouvre maintenant un fichier avec un tel
  drapeau. Règle : une traduction entre deux systèmes ne fait rien quand ils sont le même système.
- **Une largeur tirée d'une seule plateforme.** La clé de la bibliothèque de threads était écrite
  avec la largeur de Linux. Les tests passaient avec la bibliothèque de macOS parce que leurs clés
  commençaient à zéro. Règle : une valeur que l'interpréteur écrit pour le système a la largeur de
  la cible, et un test remplit d'abord la mémoire où elle est écrite avec autre chose que zéro.

## 0.1.6 (2026-11-30)

La 0.1.6 permet à une page de garder ce qu'on lui envoie. Une page lit et écrit des fichiers avec
`std::fs` sous le dossier que le serveur sert, et ce qu'elle a écrit est là à la requête suivante et
après un redémarrage du serveur. `examples/ablage/` marque des affaires comme réglées à l'aide d'un
formulaire et les garde dans un fichier. Deux clients qui envoient en même temps ne reçoivent chacun
leur confirmation qu'une fois leur affaire stockée, un formulaire envoyé deux fois ne stocke son
affaire qu'une fois, la liste montre les deux affaires après que le serveur a été tué et relancé, et
une écriture qui échoue reçoit une réponse qui en donne la raison, tandis que la liste stockée
auparavant reste lisible. La 0.1.6 corrige aussi ce que reçoit une requête qui arrive pendant que sa
page est en préparation et qu'un module de la page vient d'être enregistré, et le 503 à la limite
d'une préparation indique maintenant combien de temps la requête a attendu un processus d'analyse
libre. Les opérations de l'interface pour les programmes sont inchangées. La 0.1.6 a été développée
et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) et n'a tourné ni sur un Mac ni sous
Windows.

### Ce qui manquait pour stocker

La 0.1.5 traitait un formulaire et ne gardait rien. La plus petite page qui stocke une affaire a
montré ce qui manquait : `std::fs::write` s'arrêtait à son premier appel de la bibliothèque C,
`open64`, avec un 501. Rien d'autre ne manquait pour l'exemple. La création du dossier, le verrou,
le nouveau fichier, le renommage et `sync_all` sont des fonctions ordinaires de la bibliothèque
standard, et l'interpréteur exécute la bibliothèque à partir de son MIR. Ce qui lui manquait,
c'étaient les appels que la bibliothèque fait au système pour les fichiers.

Trois autres voies ont été envisagées et écartées :

- **Un stockage propre à Rusterpret,** une fonction qu'une page appelle avec une clé et une valeur.
  Une page qui l'utilise ne compile plus nativement, et chaque page des tests est comparée avec le
  même fichier compilé par `rustc`.
- **Une base de données comme SQLite.** C'est une bibliothèque écrite en C, et l'interpréteur
  n'exécute pas de code externe.
- **Une valeur gardée dans le serveur entre deux requêtes.** Elle disparaît à un redémarrage, et un
  `static` démarre avec sa valeur initiale à chaque requête.

La 0.1.6 répond donc aux appels que la bibliothèque standard fait pour les fichiers, et le format
des données, le verrou et ce qu'est une affaire restent dans le code Rust de la page.

### Des fichiers dans une page

L'interpréteur répond à 15 fonctions de la bibliothèque C que `std::fs` appelle sous Linux :
`open64`, `read`, `write`, `close`, `fsync`, `fdatasync`, `flock`, `lseek64`, `ftruncate64`,
`statx`, `mkdir`, `rmdir`, `unlink`, `rename`, et `fcntl` pour ce que la bibliothèque lui demande.
Il y répond avec les mêmes opérations de la propre bibliothèque standard du serveur : une erreur a
donc le code et le texte que donne le système, comme dans un programme natif. Ce qu'une page peut
utiliser grâce à elles :

- `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`, `File::create_new`,
  `OpenOptions` avec `append`, `truncate`, `create` et la lecture et l'écriture ensemble, `Read`,
  `Write` et `Seek` sur un fichier, `BufReader` et `BufWriter`, `set_len`, `try_clone`
- `fs::metadata` et `File::metadata` : la longueur, le type, les permissions et les dates
- `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`, `fs::rename`
- `sync_all` et `sync_data`, d'un fichier et d'un dossier
- `File::lock`, `lock_shared`, `try_lock`, `try_lock_shared` et `unlock`

Une requête a sa propre table de fichiers ouverts. Les numéros commencent à 3, comme dans un nouveau
processus, 1,021 fichiers au plus sont ouverts en même temps, et chaque fichier encore ouvert est
fermé quand la requête se termine, y compris après une panique ou à une limite. Un verrou que la
requête tient prend fin avec elle.

**Une page atteint les fichiers sous son dossier.** Un chemin relatif part du dossier que le serveur
sert, y compris pour une page dans un sous-dossier, ou du dossier du fichier quand le serveur sert un
seul fichier. Un chemin qui en sort, avec `..`, comme chemin absolu ou par un lien symbolique, met
fin à la requête avec un 501, comme tout ce que l'interpréteur n'exécute pas, et la réponse nomme le
chemin :

```text
rusterpret: runtime error in `run`: the program reached the file "../outside.txt", which lies outside the served folder: a page reaches only files below its folder
```

Un chemin à l'intérieur du dossier est résolu comme le système le résout : avant chaque `..`, le
dossier atteint jusque-là est recherché, si bien que `missing/../file` n'est pas trouvé et que
`file.txt/` n'est pas un dossier, comme dans un programme natif. Un lien symbolique à l'intérieur du
dossier est suivi, même si sa cible n'existe pas encore, tant que la cible se trouve à l'intérieur du
dossier. Un fichier qui n'est ni un fichier ordinaire ni un dossier, comme un tube nommé, est signalé
par un 501 quand la page l'ouvre.

Le serveur ne livre aucun fichier dont le chemin a une partie qui commence par un point : une page
garde donc ses données dans un dossier comme `.daten`, qu'un navigateur ne peut pas récupérer.

### Les fichiers tant que l'interface est active

Tant que l'interface pour les programmes est active, avec `--api` ou avec `rusterpret mcp`, une page
n'est compilée qu'à partir de fichiers que l'interface elle-même peut lire : le fichier servi seul
quand le serveur sert un seul fichier, sinon les fichiers sous le dossier dont le nom et les
dossiers ne commencent pas par un point. Cette règle de la 0.1.2 empêche un programme qui écrit des
pages de lire ce que la personne ne lui a jamais montré, comme `.env` ou `.git`. Une page en cours
d'exécution qui lit des fichiers aurait pu la contourner ; la même règle vaut donc maintenant pour
`std::fs` : tant que l'interface est active, un chemin dont une partie commence par un point met fin
à la requête avec un 501 :

```text
rusterpret: runtime error in `run`: the program reached the file ".env", which the interface for programs may not read: while that interface is on, a page reaches only the files the interface reaches, the served file alone or the files below the served folder whose names and folders do not start with a dot
```

Quand le serveur sert un seul fichier, l'interface ne lit que ce fichier, et tant qu'elle est
active, une page en cours d'exécution n'atteint elle aussi que ce fichier, et non les autres fichiers
de son dossier. `examples/ablage` garde ses données dans `.daten` et stocke avec
`rusterpret serve`. Quand l'interface est active, il répond à un formulaire par ce 501. Une page qui
doit aussi stocker par l'interface garde ses données dans un dossier sans point, que le serveur livre
alors aussi à un navigateur. Sans l'interface, une page atteint tout fichier sous le dossier.

### L'exemple : des affaires qui restent réglées

`examples/ablage/` a deux fichiers. `vorgaenge.rs` liste trois affaires sous `/vorgaenge`, chaque
affaire ouverte avec un bouton « Erledigt », et stocke une affaire dans `pub fn post`. `speicher.rs`
garde les numéros des affaires réglées dans `.daten/erledigt.txt`, un par ligne. Stocker une
affaire :

1. `create_dir_all(".daten")`, puis `File::lock` sur `.daten/sperre`. Une seconde requête attend ici
   que la première ait terminé.
2. Lire la liste. Si l'affaire s'y trouve, s'arrêter : un formulaire envoyé deux fois ne stocke rien
   une seconde fois.
3. Écrire la liste entière dans un nouveau fichier `.daten/erledigt.txt.neu`, lui appliquer
   `sync_all`, et le renommer avec `rename` par-dessus la liste. Puis `sync_all` du dossier, pour que
   le renommage soit sur le disque.
4. Alors seulement, `post` renvoie `303 See Other` avec `Location: /vorgaenge?erledigt=A-101`. Le
   serveur envoie une réponse quand la fonction est revenue : le navigateur reçoit donc la
   confirmation après le stockage de l'affaire.

La lecture n'a pas besoin de verrou. Le renommage remplace la liste en une seule étape : un lecteur
voit donc l'ancienne liste ou la nouvelle, jamais une partie. Si une étape échoue, `post` répond 500
avec la raison, et la liste qui était stockée reste telle qu'elle était, car elle n'est jamais
remplacée que par une nouvelle liste complète.

Le verrou est nécessaire parce que le serveur exécute chaque requête sur un thread qui lui est
propre, chacun avec son propre interpréteur. Deux requêtes qui stockent en même temps liraient
toutes deux l'ancienne liste, et le second renommage ferait perdre l'affaire de la première. Un
verrou pris avec `flock` appartient à un fichier ouvert : deux requêtes du même serveur s'excluent
donc mutuellement comme le feraient deux processus.

### Une requête après la modification d'un module

Un nouveau contenu de page est préparé une fois. Les requêtes qui arrivent pendant la préparation
l'attendent et en partagent le résultat (`X-Rusterpret-Prepared: shared`). Le texte de la page
décidait seul si une requête pouvait attendre une préparation en cours. Or le résultat dépend aussi
des modules et des fichiers inclus de la page, et un résultat réutilisé est vérifié par rapport à
eux, mais pas un résultat partagé. La revue de la 0.1.4 l'a trouvé : l'analyse d'une page `a.rs`
avec `mod shared;` a été retenue, `shared.rs` a été enregistré avec `2` au lieu de `1`, et une
requête envoyée après l'enregistrement a reçu `1`, version 1, `shared`. Seule la requête suivante a
reçu `2`. La 0.1.4 et la 0.1.5 ont ce défaut.

Quand la préparation se termine, une requête en attente vérifie maintenant les fichiers à partir
desquels son résultat a été construit. Si l'un d'eux a changé, la requête ne prend pas le résultat
et redemande la page : la première des requêtes en attente lance une nouvelle préparation, et les
autres l'attendent. Une requête ne fait cette vérification qu'une fois, car la préparation qu'elle
attend alors a commencé après son arrivée, et son résultat n'est donc jamais plus ancien que la
requête. La requête qui a lancé la première préparation en reçoit toujours le résultat, car elle est
arrivée avant l'enregistrement. Une défaillance du processus du compilateur atteint toujours chaque
requête en attente sans nouvelle préparation, car un tel résultat n'enregistre aucun fichier.

### Le message à la limite d'une préparation

La limite d'une préparation, 30 secondes ou `--analysis-limit`, couvre ensemble l'attente d'un
processus d'analyse libre et l'analyse, et quatre analyses au plus tournent en même temps. Quand la
limite était atteinte, le 503 disait que l'analyse de la page avait duré plus longtemps que la
limite, y compris pour une page qui avait attendu 2.6 des 3 secondes un processus libre. La revue de
la 0.1.4 l'a trouvé aussi. Le 503 nomme maintenant les deux parties, par exemple
`p4.rs was not prepared within the limit of 3 s: 2624 ms went to waiting for a free analysis process and 381 ms to the analysis, which was stopped`.
Si la limite est déjà passée quand un processus se libère, la page
n'est pas analysée, le processus retourne dans la réserve au lieu d'être arrêté, et le 503 dit
qu'aucun processus d'analyse ne s'est libéré dans la limite. Aucun test n'a encore atteint ce
dernier message : dans le test, un processus s'est libéré avant la limite à chaque fois. Le README
disait à deux endroits que la limite est la durée d'une analyse ; il nomme maintenant aussi
l'attente.

### Tests

78 tests, six de plus que la 0.1.5 :

- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` sert `examples/ablage/` et le
  compile dans le programme de test. Le test tient lui-même le verrou du stockage, envoie `A-101` et
  `A-103` en même temps et attend que `/proc/locks` montre les deux requêtes du serveur en attente
  de ce verrou. Aucune n'a alors de réponse, et rien n'est stocké. Quand le test libère le verrou,
  les deux reçoivent 303, et chaque client trouve son affaire dans le fichier au moment où sa
  réponse arrive. Viennent ensuite la confirmation, le même formulaire à nouveau (303, et le fichier
  garde deux lignes), le serveur tué et relancé sur le même port avec le même dossier, la liste sans
  paramètre (A-101 et A-103 réglées, A-102 ouverte), le dossier des données mis en lecture seule et
  A-102 envoyée (500 avec `Permission denied (os error 13)` et sans `X-Rusterpret-Error`, la liste
  lisible et le fichier inchangé), et A-102 envoyée à nouveau une fois le dossier accessible en
  écriture, ce qui la stocke. Chaque réponse est comparée avec ce que les mêmes fonctions
  renvoient nativement pour un dossier qui leur est propre.
- `files_answer_like_native_rust` exécute `tests/programs/files.rs`, 22 cas avec des fichiers, comme
  programme natif dans un dossier qui lui est propre et comme page, deux fois de suite, et compare
  le texte : dossiers, lecture et écriture, fichiers manquants, `create_new`, ajout en fin de
  fichier, renommage, suppression, métadonnées, verrous, positionnement et `set_len`, `sync_all`
  d'un fichier et d'un dossier, 200,000 octets, lignes tamponnées, un dossier lu comme un fichier,
  `try_clone`, écriture dans un fichier ouvert en lecture, UTF-8 invalide, `..` et une barre oblique
  finale. Les résultats, les sortes d'erreurs, leurs codes et leurs textes concordent.
- `a_page_reaches_files_only_inside_its_folder` lit et écrit hors du dossier par `..`, un chemin
  absolu, un lien symbolique et un lien vers un fichier manquant, et attend chaque fois un 501 avec
  le chemin et le fichier extérieur inchangé. À l'intérieur du dossier, il écrit avec `..`, avec un
  chemin absolu et par un lien vers un fichier manquant, et attend un 501 pour un tube nommé. Il
  vérifie aussi que `fs::read_dir` est signalé comme non pris en charge.
- `a_page_reaches_no_hidden_file_while_the_interface_is_on` démarre le serveur avec `--api` et
  attend un 501 avec la raison pour un formulaire vers `examples/ablage` et pour la lecture de
  `.env`, et rien de créé. Une page qui garde ses données dans `daten/` stocke une affaire par `run`
  de l'API HTTP avec un formulaire, et le fichier et la liste la montrent. Un serveur pour un seul
  fichier avec `--api` répond par un 501 à une page qui lit le fichier à côté d'elle, et par son
  texte à une page qui se lit elle-même.
- `request_after_a_module_change_never_gets_the_older_module` retient l'analyse de `a.rs` à la
  barrière, enregistre `shared.rs`, envoie trois requêtes et vérifie que les trois reçoivent `2` en
  version 2, une `fresh` et deux `shared`, et que la requête suivante reçoit `reused`. Avec le code
  de la 0.1.4, il échoue.
- `a_saved_waker_resumes_a_pending_future_like_native_rust` : une future répond à son premier `poll`
  par `Pending` et garde le waker, la page la réveille une fois et l'interroge à nouveau. En natif
  comme en interprété, la page renvoie `first=Pending before=0 after=1 second=Ready(42)`.
- Modifié : `rust_outside_the_scope_is_reported` utilisait la lecture d'un fichier comme exemple
  d'appel non pris en charge. Il utilise maintenant `fs::read_dir`.
  `waiting_for_an_analysis_process_counts_against_the_limit` retient quatre pages à la barrière
  avant de demander la cinquième, comme la revue, et vérifie que le 503 de la cinquième nomme au
  moins une seconde d'attente ou dit qu'aucun processus ne s'est libéré.
  `analysis_that_never_ends_is_stopped_at_the_limit` vérifie le nouveau message.
  `a_form_is_posted_redirected_and_confirmed_like_native_rust` attend la nouvelle phrase de
  `examples/formular`, qui ne dit plus que cette version ne stocke rien.
- Le benchmark a trois nouvelles lignes pour le stockage. Un programme plus ancien, qui ne sait pas
  stocker, les laisse de côté.

### Mesuré

Les chiffres ont été mesurés sur la machine de test Linux avec `measure.py`, trois exécutions
chacun, sauf la phase `pause` avec 15 démarrages par ligne et la phase `pages` avec une exécution
par version, après le même démarrage de la machine que les chiffres de la 0.1.1 à la 0.1.5. Le
benchmark, les premiers démarrages et les phases `pause` et `pages` ont été exécutés en alternance
avec `rusterpret` 0.1.5 tel qu'installé depuis crates.io. Pour les quatre voies de l'interface et
pour la mesure `endurance`, les chiffres de la 0.1.5 sont ceux de sa propre section, mesurés le
même jour trois heures plus tôt. Les autres processus ont utilisé 0.02 à 0.07 processeur pendant
chaque exécution. Deux comparaisons ont été mesurées ensuite avec des programmes à part : le temps
natif du stockage, ainsi que `math.rs` et le démarrage côte à côte. Les chiffres sont dans
[`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **Stocker une affaire prend 66.4 à 67.1 ms, et nativement 67.1 ms.** Le même `speicher.rs`
  compilé avec `rustc -C opt-level=3` et appelé dans un dossier sur le même disque met autant de
  temps, parce que les deux `sync_all` attendent un disque dur rotatif. Un formulaire pour une
  affaire déjà stockée prend 0.47 à 0.50 ms, la liste 0.40 à 0.43 ms.
- **Les pages répondent aussi vite que dans la 0.1.5.** Une requête après une modification prend
  6.37 à 6.61 ms contre 6.43 à 6.54 ms pour une page de 7 lignes et 36.65 à 37.18 ms contre 36.29 à
  36.84 ms pour 196 lignes, les quatre voies de l'interface prennent autant de temps qu'avant ou
  moins, et `fib(27)` et la limite de pas autant qu'avant.
- **Trois des onze programmes de test sont plus lents dans chaque exécution :** `math.rs` de 4.1 à
  7.1 pour cent et `integers.rs` de 1.1 à 3.5 pour cent avec les mêmes pas, et `system.rs` de 0.8 à
  3.2 pour cent. Aucun d'eux n'ouvre de fichier. `math.rs` a été mesuré à nouveau côte à côte : le
  même code source de la 0.1.5 compilé dans une copie de travail était déjà 2.6 à 4.0 pour cent plus
  lent que la 0.1.5 installée, et la 0.1.6 se situait 1.5 à 4.3 pour cent au-dessus de cette
  compilation. Un essai qui sortait le code pour les fichiers de la fonction qui répond aux appels de
  la bibliothèque était encore plus lent et n'a pas été retenu.
- **Le démarrage du processus se situe environ 0.46 ms plus haut dans le benchmark,** 7.24 à
  7.39 ms contre 6.79 à 6.93 ms. Lancés côte à côte, sans les étapes que le benchmark effectue avant
  chaque démarrage, les deux prennent autant de temps, 6.37 à 6.52 ms contre 6.34 à 6.48 ms. La
  différence dans le benchmark n'est pas expliquée.
- **La mémoire est la même** dans `endurance` : le serveur occupait 45.2 à 46.0 MiB avec quatre
  clients, et tous les processus ensemble ont atteint 593 MiB contre 598 MiB. Avec 24 pages, le
  serveur est le même à 0.1 MiB près. Dans le benchmark, le serveur occupait 1.7 à 1.9 MiB de moins
  que celui de la 0.1.5.
- **Le programme est 1.4 pour cent plus gros :** 1,338,992 octets au lieu de 1,321,072, compilé en
  6.46 secondes au lieu de 6.37. Le premier démarrage prépare la bibliothèque standard en 14.44 à
  14.74 s, comme avant.

### Vérification de la 0.1.6

- 78 tests dans `tests/acceptance.rs`, tous sous Linux. 77 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur.
- Nouveaux tests et tests modifiés par rapport à la 0.1.5 : les six nouveaux et les quatre modifiés
  listés plus haut. Trois des nouveaux comparent avec le Rust natif : les stockages de
  `examples/ablage` avec les mêmes fonctions appelées dans le processus de test, les 22 cas de
  `files.rs` avec un programme natif qui leur est propre, et le waker avec la même fonction appelée
  nativement.
- `uv run --no-project testctl.py full` a réussi sur une copie isolée du commit `00af3ca`, dont le
  code est le code publié, avec `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du
  programme et du paquet de fuzzing, les 78 tests, la vérification avec le client TypeScript
  officiel pour MCP (33 vérifications sur chaque transport), l'exécution aléatoire approfondie avec
  la nouvelle graine 1796070099 et 20,000 tours, trois minutes de fuzzing pour chacune des quatre
  cibles (rien trouvé dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien.
  Omis : Miri et Loom, parce que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell`
  dans `src/`. Incomplet : rien. Aucune planification n'est en place, et l'exécution le dit.
- Une vérification indépendante par une seconde session, l'agent « Rusterpret Debugger », en vrai
  HTTP avec une compilation qui lui est propre : sur `c1418e0`, les six critères de la recette et
  trois de plus ont réussi. Après les corrections, il a vérifié `f095aaf`, dont le code est le code
  publié : deux formulaires en même temps retenus au verrou avec deux requêtes en attente dans
  `/proc/locks`, tous deux confirmés seulement une fois stockés, un formulaire répété, un processus
  tué et un redémarrage, la liste sans paramètre, une écriture échouée, les limites du dossier,
  les fichiers cachés et le fichier servi seul tant que l'interface est active, et aucun descripteur
  de fichier ni verrou restant après les requêtes. Tout a réussi.
- Les mesures ont été exécutées avec `measure.py` sur le code qui est publié, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail, dont `examples/ablage` avec
  `curl` : stocké, arrêté avec Ctrl+C, relancé, un dossier en lecture seule, et le même dossier avec
  `--api`. Une ligne n'a pas été répétée : l'ouverture d'une page dans un navigateur. Le navigateur
  de cette machine n'a pas le droit d'ouvrir des adresses locales, si bien que les formulaires ont
  été envoyés par `curl` et par les tests, qui envoient ce qu'envoie un navigateur, mais pas par un
  navigateur.
- Non exécuté : quoi que ce soit sous macOS, quoi que ce soit sous Windows, un vrai navigateur, un
  produit d'assistant connecté au serveur MCP, les phases `written` et `long` de `measure.py`, une
  mesure de plusieurs heures, plus de quatre clients à la fois, un stockage sur un disque sans
  pièces mobiles ou sur un système de fichiers en réseau.

### Publication de la 0.1.6

Publié le 2026-11-30 : le commit `e4a8895` avec l'étiquette `v0.1.6` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.6 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.6 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 8.2 secondes, la compilation 7.2 secondes. Le premier démarrage de la commande installée a préparé la bibliothèque standard en 14.7 secondes. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` depuis un clone neuf : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,343,264 octets, 4,272 de plus que le build dans le checkout. Le crate empaqueté, compilé depuis un dossier du checkout, a la taille du build du checkout, la différence vient donc de la compilation dans le dossier où cargo conserve les crates téléchargés ; pour la 0.1.5, elle était de 120 octets. Cela n'a pas été examiné plus avant.
- Le stockage avec la commande installée : sur une copie de `examples/ablage/`, elle a répondu au formulaire pour A-101 par `303 See Other` et `Location: /vorgaenge?erledigt=A-101`, a écrit `A-101` dans `.daten/erledigt.txt`, et a montré A-101 comme réglée après avoir été arrêtée avec SIGINT puis relancée. Avec `.daten` en lecture seule, le formulaire pour A-102 a reçu la réponse 500 avec `Permission denied (os error 13)`, et la liste et le fichier sont restés tels qu'ils étaient. Une fois lancée avec `--api`, elle a répondu au même formulaire par un 501 avec la raison, et rien n'a été écrit.
- L'interface de la commande installée : lancée sous la forme `rusterpret mcp` sur une copie de `examples/site`, elle a répondu au client TypeScript officiel pour MCP avec onze outils, trois prompts et les fichiers du dossier, et `run` a renvoyé `42` pour `/double` avec `x=21`. Une fois la commande lancée avec `--port`, l'outil `about` a nommé l'adresse, et `curl` y a obtenu `42` pendant que le client était connecté.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.5, l'a remplacé par la 0.1.6 en 7.4 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard, en 14.6 secondes, et la commande a servi `hello.rs` avec `42`. Le dossier de la 0.1.5 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.6. 28 secondes au total, 7.1 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt, sur `e4a8895` avec l'étiquette `v0.1.6`, a passé `cargo test` avec 78 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. La même vérification sur un Mac n'a pas été exécutée : un runner Mac est en vue pour la 0.1.7.

### Pas encore pris en charge dans la 0.1.6

Tout ce qui est listé pour la 0.1.5 reste valable, sauf qu'une page peut maintenant garder des
données. Pour les fichiers :

- **Pas encore de réponse,** et signalés par un 501 et le nom de la fonction : le listage d'un
  dossier (`fs::read_dir`), `fs::copy`, `fs::canonicalize`, le répertoire courant, la modification
  des permissions, la création de liens, et l'entrée standard.
- **Rien hors du dossier,** pas non plus par un lien, ni pour examiner avec `fs::symlink_metadata`
  un lien qui mène au-dehors.
- **Linux seulement.** Sous macOS, la bibliothèque standard appelle d'autres fonctions pour les
  fichiers (`open`, `fstat`, `lseek`), et la 0.1.6 ne répond qu'à celles qu'elle appelle sous Linux.
- **Un verrou n'a pas de limite de temps.** Une requête attend un verrou aussi longtemps qu'une
  autre le tient, et l'attente ne compte aucun pas : la limite de pas n'y met donc pas fin. Une page
  qui prend deux fois le même verrou attend indéfiniment, comme le fait un programme natif, et garde
  son thread du serveur. Il en va de même pour un verrou tenu par un autre programme de la machine.
- **Les données sont des fichiers du dossier.** Le serveur ne les sauvegarde pas et ne change pas
  leur format quand la page change.

### Erreurs de la 0.1.6 et leurs enseignements

- **Un refus qui ressemblait à une réponse.** La première version répondait à un chemin hors du
  dossier par « permission denied ». Un programme peut traiter cette erreur, et le Rust natif en
  donne une autre : la page de la revue qui lit `/definitely/not/here` reçoit `NotFound` en natif.
  Cela a été trouvé quand les pages de la revue qui utilisent des fichiers ont été exécutées à
  nouveau, avant que quoi que ce soit ne soit commité comme terminé. Un tel chemin met maintenant
  fin à la requête avec un 501. Règle : là où Rusterpret fait délibérément moins que le Rust natif,
  la requête se termine avec la raison, et il ne répond jamais par une valeur que le Rust natif ne
  donnerait pas.
- **Une promesse du README a été lue après l'écriture du code.** Les fichiers pour les pages ont été
  écrits, testés et commités une fois avant que la section du README sur ce qu'une page peut lire
  tant que l'interface est active ait été relue. Elle promettait qu'un programme qui écrit des pages
  par l'interface ne peut pas lire les fichiers dont le nom commence par un point, et les nouveaux
  appels rompaient cette promesse pendant qu'une page s'exécute. Cela a été trouvé pendant la mise à
  jour du README, avant que la version soit mesurée ou publiée. Un traducteur a trouvé un second cas
  en vérifiant cette phrase : avec un seul fichier servi, l'interface ne lit que ce fichier, mais une
  page en cours d'exécution atteignait chaque fichier sans point dans le dossier du fichier, ce qui,
  pour un fichier dans le répertoire personnel, est le répertoire personnel. Cela a été corrigé avant
  la publication de la version, et la mesure a été relancée. Règle : une nouvelle capacité d'une
  page en cours d'exécution est vérifiée par rapport à chaque phrase des documents sur ce qu'une
  page peut atteindre, avant son premier commit.
- **Un chemin résolu d'après son texte.** La même première version résolvait `..` en supprimant la
  partie qui le précède : `missing/../file` était donc écrit là où le Rust natif ne trouve rien, et
  une barre oblique finale était abandonnée. Cela a été trouvé pendant la rédaction des raisons pour
  ce journal des modifications, et une revue de cette version par une seconde session a trouvé un
  troisième cas : un lien vers un fichier manquant hors du dossier recevait `NotFound` au lieu
  d'être signalé. Règle : ce que le système décide d'un chemin est demandé au système, étape par
  étape, et chaque règle de ce genre reçoit un cas dans la comparaison avec le Rust natif.
- **Une question, deux réponses.** Savoir si un résultat préparé convient encore à une requête se
  décidait à deux endroits : pour un résultat réutilisé, d'après le texte de la page et les fichiers
  à partir desquels il a été construit ; pour un résultat partagé, d'après le texte seul. Le second
  endroit a été écrit plus tard et n'a repris que la moitié du premier. Règle : là où un cache
  décide à plus d'un endroit si un contenu est le même, chaque endroit utilise la même vérification,
  et un test modifie un fichier dont dépend la page pendant qu'une préparation est en cours.
- **Un test a perdu une ligne du journal.** La première version du test pour le module attendait
  trois lignes du journal d'un type, puis deux d'un autre. L'aide qui lit le journal écarte toute
  ligne qui ne correspond pas. Lors de la première exécution de toute la suite, une ligne du second
  type est arrivée entre deux du premier et a été écartée, et le test a échoué. Il n'attend plus que
  les deux lignes dont il a besoin. Règle : un test attend les lignes du journal de plusieurs threads
  en une seule recherche, jamais en deux tours avec une aide qui écarte ce qu'elle saute.

## 0.1.5 (2026-11-30)

La 0.1.5 permet à une page de répondre à un formulaire HTML. Un développeur écrit une page `.rs` avec
un bouton, le navigateur envoie le formulaire avec `POST` à la même adresse, la page répond avec son
propre statut et un `Location`, et le navigateur suit la redirection jusqu'à une confirmation.
Modifier la page et recharger montre le nouveau code dans le serveur en marche, comme pour toute
autre page. Les pages qui n'ont que `pub fn run` répondent comme avant. L'interface pour les
programmes envoie aussi un formulaire : `run` et `evaluate` acceptent `form`, et `describe` indique
le formulaire d'une page. La 0.1.5 a été développée et testée sous
Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) et n'a tourné ni sur un Mac ni sous Windows.

### Une page répond à un formulaire

L'interface a été déduite de la page qu'écrirait un développeur, `examples/formular/vorgang.rs`.
Cette page affiche une affaire avec un bouton « Erledigt » quand elle est demandée avec `GET`, prend
le numéro de l'affaire dans le formulaire, répond `303 See Other` avec
`Location: /vorgang?erledigt=A-101`, et affiche une confirmation à cette adresse. Il lui fallait
trois choses, et la 0.1.5 ajoute exactement celles-ci :

- **`pub fn post`.** À côté de `run`, une page peut déclarer `pub fn post`, qui répond à un `POST`
  vers son adresse. Ses paramètres sont retrouvés par leur nom dans le formulaire, avec les mêmes
  types et les mêmes règles que les paramètres de `run`, qui sont retrouvés dans l'adresse. La
  fonction qui s'exécute indique la méthode à la page, qui la connaît donc sans paramètre prévu pour
  cela. Une `fn post` privée reste une fonction ordinaire de la page.
- **`Option<&str>` comme paramètre.** La page affiche le formulaire sans `erledigt` et la
  confirmation avec, à la même adresse. Un paramètre de ce type vaut `None` quand la valeur manque,
  au lieu de recevoir un 400.
- **Une réponse de page.** Une fonction peut renvoyer une structure avec les champs `status: u16`,
  `location: Option<String>` et `body: String`, dans n'importe quel ordre et sous n'importe quel nom.
  Le serveur envoie le statut, un `Location` s'il y en a un, et le corps en HTML. Ce sont des types
  de la bibliothèque standard, le même fichier se compile donc toujours nativement et les tests le
  comparent avec le Rust natif.

La traduction lit dans le compilateur la disposition de ces types : où se trouvent les champs de la
structure, et comment `None` s'écrit dans un `Option<&str>` et dans un `Option<String>`. Rien de la
disposition n'est supposé. Une structure avec d'autres champs ou d'autres types, ou une disposition
que le serveur ne peut pas lire ainsi, est refusée à la préparation de la page, avec la règle dans
le message.

### Un formulaire seulement depuis sa propre adresse

Un formulaire modifie des choses, et à partir de la prochaine version, des données. Le serveur
n'accepte donc un formulaire que si `Host` nomme sa propre adresse, `127.0.0.1:<port>` ou
`localhost:<port>`, si un `Origin`, quand le navigateur en envoie un, nomme la même, et si
`Sec-Fetch-Site` n'est ni `cross-site` ni `same-site`. Sinon, il répond 403. Un autre site web ouvert
dans le même navigateur ne peut donc pas envoyer de formulaire à une page, et un nom que le DNS de
quelqu'un d'autre fait pointer vers la machine ne le peut pas non plus. La règle est celle
qu'applique l'interface pour les programmes depuis la 0.1.2, et les deux utilisent désormais le même
code.

### Les limites d'un formulaire

Le serveur appliquait déjà des limites à la lecture d'un corps : 4 MiB pour l'interface pour les
programmes, 5 secondes pour une connexion bloquée, 400 pour un corps qui se termine avant son
`Content-Length`, 400 pour `Transfer-Encoding`. Un formulaire est limité davantage, parce que
personne n'a à prouver qui il est pour en envoyer un :

- **64 KiB.** Un `Content-Length` plus grand reçoit un 413 avant qu'un seul octet du corps soit lu.
- **`application/x-www-form-urlencoded` uniquement.** Les autres types, y compris
  `multipart/form-data`, reçoivent un 415. Un `POST` sans corps et sans type est un formulaire vide.
- **Le décodage** suit celui de la chaîne de requête d'une adresse : `+` est un espace, `%XX` un
  octet, et le résultat doit être de l'UTF-8. Un champ donné deux fois, un champ qui n'est pas de
  l'UTF-8 valide et un champ manquant reçoivent un 400 et le nom du champ.
- **La réponse de la page est vérifiée.** Son statut doit être l'un des 17 que le serveur sait
  nommer, un `Location` doit être un chemin sur ce serveur qui commence par un seul `/` et ne contient
  que des caractères ASCII visibles, et un statut de 300 à 399 en exige un. Une page qui répond
  autrement reçoit un 500 avec la raison, comme pour une erreur d'exécution.

### Un formulaire par MCP et par l'API HTTP

Ce qu'une personne fait dans le navigateur, un programme le fait par l'interface. `run` accepte
`form`, un objet de champs désignés par leur nom. Avec lui, la page est interrogée avec `POST`,
`pub fn post` répond, et le résultat porte le statut et les en-têtes, dont `Location`, comme tout
résultat de `run`. `evaluate` accepte `form` pour un texte source qui n'est pas sur le disque, et
`describe` indique les paramètres de `post` sous `form`. C'est la même chose dans l'API HTTP, dans
MCP sur HTTP et dans MCP sur l'entrée standard, et un test compare les trois.

- **La réponse est celle de la page.** L'interface ne suit pas de redirection. Un programme lit
  `Location` et le demande avec `get`.
- **Les mêmes limites s'appliquent.** Un formulaire de plus de 64 KiB reçoit un 413, une page sans
  `pub fn post` et un fichier un 405, un champ manquant un 400. L'origine du formulaire n'est pas
  vérifiée une seconde fois : sur HTTP, l'interface a déjà vérifié la requête, avec son jeton et sa
  propre vérification de `Host` et de `Origin`, et sur l'entrée standard, la requête vient du
  programme qui a lancé le serveur.
- **`arguments` et `form` s'excluent l'un l'autre,** parce que `post` ne lit que le formulaire.

### Les pages existantes

Une page avec `pub fn run` et des paramètres dans la chaîne de requête répond comme avant, et les
tests qui comparent de telles pages avec le Rust natif s'exécutent sans changement. Trois réponses
ont changé volontairement :

- **Un `POST` vers une page** recevait un 405 avant que quoi que ce soit d'autre soit examiné. C'est
  désormais un formulaire. Envoyé depuis un autre hôte, il reçoit un 403, envoyé sans le type d'un
  formulaire un 415, et envoyé à une page sans `pub fn post` un 405 et `Allow: GET`, comme avant.
- **Une autre méthode que `GET` et `POST`** reçoit un 405 et `Allow: GET, POST`.
- **Un `POST` vers l'interface pour les programmes quand elle est désactivée** reçoit un 405, comme
  avant, et son corps n'est pas lu.

### Tests

72 tests, deux de plus que la 0.1.4 :

- `a_form_is_posted_redirected_and_confirmed_like_native_rust` sert `examples/formular/` et
  compile `vorgang.rs` dans le programme de test. Il compare le statut, le `Location`, le type et le
  corps de `GET /vorgang`, du `POST`, de la confirmation vers laquelle mène la redirection et d'un
  rechargement de celle-ci, d'une affaire inconnue et de quatre numéros erronés avec ce que les
  mêmes fonctions renvoient nativement, et vérifie dans le journal que le rechargement n'a envoyé
  aucun formulaire. Il envoie aussi un numéro écrit avec `%2D`, un formulaire sans le numéro, un
  numéro donné deux fois, interroge `describe` et `run` de l'interface, envoie le formulaire par
  `run` de l'interface et compare la réponse avec celle obtenue par HTTP, interroge une ancienne page
  avec une chaîne de requête, et modifie `vorgang.rs` pendant que le serveur tourne.
- `form_values_and_bodies_have_defined_limits` fait de même avec `tests/programs/form.rs`, dont la
  structure de réponse a ses champs dans un autre ordre : décodage de `+`, de `%XX` et de l'UTF-8, un
  `Option<&str>` manquant, un entier et un `bool` venant d'un formulaire, 400 pour chaque sorte de
  champ erroné, 500 pour un statut que le serveur n'envoie pas, pour un `Location` qui mène ailleurs
  et pour une redirection qui n'en a pas. Il envoie des formulaires depuis une autre origine, depuis
  l'origine `null`, avec `Sec-Fetch-Site: cross-site`, à un autre hôte et sans `Host` (403 chacun),
  de trois autres types (415), sans type (415), de 65,537 octets (413), d'exactement 65,536 octets
  (201), un corps qui se termine trop tôt (400), un qui reste bloqué (408) et un en morceaux (400),
  un formulaire vers une page sans `pub fn post`, vers une page avec une `fn post` privée, vers un
  fichier et vers aucune page, et un `PUT`.
- `mcp_over_http_agrees_with_stdio_and_with_the_api` envoie dix appels de plus par les trois voies
  et les compare : `describe` d'une page avec un formulaire, un formulaire auquel la page répond par
  303, un avec des caractères qui doivent être encodés, un vide, des formulaires vers une page sans
  `pub fn post`, vers un fichier et vers aucune page, `arguments` avec `form`, un `form` qui n'est
  pas un objet, et un formulaire vers une adresse de l'interface elle-même.
  `mcp_results_fit_the_schemas_the_tools_announce` vérifie les résultats de `describe`, `run` et
  `evaluate` avec un formulaire par rapport à leurs schémas et à ce que les fonctions renvoient
  nativement. La vérification avec le client TypeScript officiel pour MCP écrit une page avec
  `pub fn post`, lui envoie un formulaire et attend 303 avec le `Location` : 33 vérifications sur
  chaque transport.
- `http_edges_are_answered` attend désormais un 403 pour un `POST` avec un `Host` étranger et un
  405 pour celui qui a le bon `Host`, `api_is_closed_without_its_switch_its_token_and_its_own_origin`
  un 415 pour un grand `POST` sans type vers une page, qui n'est toujours pas lu, et
  `rust_outside_the_scope_is_reported` le nouveau texte de la règle pour un point d'entrée.

### Mesuré

Tous les chiffres ont été mesurés sur la machine de test Linux avec `measure.py`, trois exécutions
chacun, sauf la phase `pause` avec 15 démarrages par ligne et la phase `pages` avec une exécution
par version, après le même démarrage de la machine que les chiffres de la 0.1.1 à la 0.1.4. Le
benchmark, les premiers démarrages et les phases `pause` et `pages` ont été exécutés en alternance
avec `rusterpret` 0.1.4 tel qu'installé depuis crates.io. Pour les quatre voies de l'interface et
pour la mesure `endurance`, les chiffres de la 0.1.4 sont ceux de sa propre section, mesurés le
même jour environ quatre heures plus tôt. Une vérification d'une autre session a tourné sur la machine pendant
environ une minute à 17:00 ; `measure.py` a répété les deux exécutions qu'elle a perturbées. Les
chiffres sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode. Aucune des pages mesurées
n'a `pub fn post` : les chiffres montrent ce que les formulaires coûtent aux pages existantes.

- **Les pages répondent aussi vite que dans la 0.1.4.** Une requête après une modification prend
  6.34 à 6.54 ms contre 6.33 à 6.55 ms pour une page de 7 lignes et 36.35 à 36.86 ms contre 36.49 à
  36.69 ms pour 196 lignes, et les onze programmes de test prennent autant de temps qu'avant.
- **Une exécution du benchmark de la 0.1.5 a été plus lente dans tout ce qui ne fait que
  calculer,** 174.2 millions de pas par seconde contre 182.0 à 184.3 millions dans toutes les autres
  exécutions des deux versions. Une comparaison directe ensuite, les deux programmes interrogés à
  tour de rôle, a donné le même `fib(27)` pour les deux, 34.51 et 34.52 ms contre 34.62 et
  34.40 ms. L'interpréteur n'a pas changé.
- **Deux chiffres de l'interface se situent plus haut, face à ceux de la 0.1.4 mesurés quatre
  heures plus tôt :** un appel inchangé de la petite page par les trois voies de l'interface, 0.002
  à 0.017 ms de plus, et une modification de la grande page telle qu'un navigateur la demande, par
  l'API HTTP et par MCP sur HTTP, 0.2 à 0.5 ms de plus. Le benchmark, qui a mesuré les deux versions
  en alternance, ne montre aucune différence pour une modification.
- **La mémoire est la même** pour le serveur, 45.1 à 45.5 MiB avec quatre clients, ainsi qu'avec 24
  pages. Tous les processus ensemble ont atteint 598 MiB avec quatre clients contre 574 MiB, parce
  que davantage de processus d'analyse étaient proches de leur taille maximale, 140 MiB dans les
  deux versions, au même relevé.
- **Le programme est 2 pour cent plus gros :** 1,321,072 octets au lieu de 1,291,024, compilé en
  6.4 secondes au lieu de 6.1. Le premier démarrage prépare la bibliothèque standard en 14.53 à
  14.75 s, comme avant.

### Vérification de la 0.1.5

- 72 tests dans `tests/acceptance.rs`, tous sous Linux. 71 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur.
- Nouveaux tests et tests étendus par rapport à la 0.1.4 : les deux nouveaux et les cinq étendus
  listés plus haut. Les deux nouveaux compilent les pages de formulaire dans le programme de test et
  comparent chaque réponse avec ce que les mêmes fonctions renvoient nativement.
- `uv run --no-project testctl.py full` a réussi sur l'état final, sur une copie isolée, avec
  `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du programme et du paquet de fuzzing,
  les 72 tests, la vérification avec le client TypeScript officiel (33 vérifications sur chaque
  transport), l'exécution aléatoire approfondie avec une nouvelle graine, trois minutes de fuzzing
  pour chacune des quatre cibles (rien trouvé dans ce budget) et `cargo package`. Repris d'une
  exécution antérieure : rien. Omis : Miri et Loom, parce que le script n'a trouvé ni `unsafe`, ni
  atomiques, ni `UnsafeCell` dans `src/`. Incomplet : rien. Aucune planification n'est en place, et
  l'exécution le dit.
- Les mesures ont été exécutées avec `measure.py` sur le code qui est publié, comme décrit plus haut.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail, dont le formulaire de
  `examples/formular/` avec `curl` et par l'API HTTP. Une ligne n'a pas été répétée : l'ouverture
  d'une page dans un navigateur. Le navigateur de cette machine n'a pas le droit d'ouvrir des
  adresses locales, si bien que le formulaire a été envoyé par `curl` et par les tests, qui envoient
  ce qu'envoie un navigateur, mais pas par un navigateur.
- Non exécuté : quoi que ce soit sous macOS, quoi que ce soit sous Windows, un vrai navigateur, un
  produit d'assistant connecté au serveur MCP, les phases `written` et `long` de `measure.py`, une
  mesure de plusieurs heures, plus de quatre clients à la fois.

### Publication de la 0.1.5

Publié le 2026-11-30 : le commit `6e1049b` avec l'étiquette `v0.1.5` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.5 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.5 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 9.2 secondes, la compilation 8.2 secondes. Le premier démarrage de la commande installée a préparé la bibliothèque standard en 15.4 secondes. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,321,192 octets, un peu plus que le build dans le checkout, parce que les chemins qui y sont compilés sont plus longs.
- Les formulaires de la commande installée : sur une copie de `examples/formular/`, elle a répondu à `/vorgang` par le formulaire, au formulaire par `303 See Other` et `Location: /vorgang?erledigt=A-101`, deux fois par la confirmation, à `id=B-7` et à un formulaire sans le numéro par 400, et à un formulaire venant de `http://example.com` par 403. Un texte modifié dans `vorgang.rs` est apparu à la requête suivante.
- L'interface de la commande installée : lancée sous la forme `rusterpret mcp` sur une copie de `examples/site`, elle a répondu au client TypeScript officiel pour MCP avec onze outils, trois prompts et les fichiers du dossier, et `run` a renvoyé `42` pour `/double` avec `x=21`. Une fois la commande lancée avec `--port`, l'outil `about` a nommé l'adresse, et `curl` y a obtenu `42` pendant que le client était connecté.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.4, l'a remplacé par la 0.1.5 en 7.1 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard, en 14.8 secondes. Le dossier de la 0.1.4 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.5. 29 secondes au total, 6.8 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt a passé `cargo test` avec 72 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. La même vérification sur un Mac n'est pas possible actuellement : il n'y a pas de Mac pour ce projet.

### Pas encore pris en charge dans la 0.1.5

Tout ce qui est listé pour la 0.1.4 reste valable. Pour les formulaires :

- **Rien n'est stocké.** Une page ne garde rien entre deux requêtes, un formulaire est donc traité
  et son résultat disparaît après la réponse. Un stockage qui survit à une requête et à un
  redémarrage du serveur est la prochaine étape.
- **Pas de fichiers ni de `multipart/form-data`,** pas de cookies et pas d'autres en-têtes que
  `Location`.
- **`Option` seulement autour de `&str`.** Un entier ou un `bool` optionnel n'est pas encore pris en
  charge.

### Erreurs de la 0.1.5 et leurs enseignements

- **Un nouveau nom est entré en conflit avec une ancienne page.** La première forme de `post`
  prenait toute fonction de ce nom au niveau supérieur d'une page pour le point d'entrée d'un
  formulaire. Une page d'avant la 0.1.5 avec une fonction auxiliaire `fn post`, un mot aussi courant
  que dans « un post de blog », aurait alors été refusée à sa préparation. L'erreur a été trouvée en
  relisant la modification une fois encore au regard de la règle selon laquelle les pages déjà
  présentes répondent comme avant, et avant que quoi que ce soit ne soit commité comme terminé.
  Seule `pub fn post` est désormais un point d'entrée, et un test conserve une page avec une
  `fn post` privée. Règle : un nom que le serveur commence à chercher est vérifié par rapport aux
  pages qui l'utilisent peut-être déjà, et un test en conserve une.

## 0.1.4 (2026-11-30)

La 0.1.4 rend plus rapide la première requête après une modification et répond à une plus grande
partie de ce qu'un processus demande au système. Le processus d'analyse envoie au serveur les
fonctions de bibliothèque traduites d'une page une seule fois au lieu de les joindre à chaque
préparation, et une modification de la plus petite page reçoit sa réponse en 6.3 à 6.6 ms au lieu
de 10.0 à 10.2 ms. `std::process::exit`, `std::process::id()`, `is_terminal()` et les textes des
erreurs du système fonctionnent, et une page qui lance un thread reçoit une réponse qui le nomme. Un
nouveau catalogue compare 22,400 appels avec le Rust natif, et une quatrième cible de fuzzing
compare les valeurs des paramètres avec la façon dont Rust les lit. Son écriture a montré qu'un
paramètre non signé acceptait `-0`. L'interface pour les programmes est inchangée. La 0.1.4 a été
développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) et n'a tourné ni sur un Mac ni sous
Windows.

### Les fonctions de bibliothèque conservées sont envoyées une seule fois

Un processus d'analyse conserve les fonctions de bibliothèque qu'il a traduites, pour que la
prochaine préparation d'une page ne les traduise pas de nouveau. Jusqu'à la 0.1.3, chaque page
préparée les transportait pourtant toutes jusqu'au serveur : le processus d'analyse les copiait, les
envoyait par le tube, et le serveur les relisait, soit 973 fonctions à chaque préparation de la plus
petite page. La mesure de la 0.1.3 avait donné environ 0.004 ms pour chacune d'elles.

Désormais, le processus d'analyse les envoie la première fois qu'une page est préparée, et ensuite
seulement celles qu'il a ajoutées. Le serveur garde ce qu'il détient pour chaque page, et
l'interpréteur trouve une fonction soit là, soit parmi les fonctions de la préparation. Les deux
côtés comptent : avec chaque tâche, le serveur dit combien de fonctions il détient pour la page en
provenance de ce processus d'analyse, et le processus d'analyse n'envoie à partir de là que si son
propre compte est le même. Sinon, il envoie tout, comme avant. Cela arrive quand un autre processus
d'analyse prépare la page, quand le processus d'analyse a oublié la page (il en garde 16), et quand
il est reparti de zéro parce que ses fonctions de bibliothèque avaient dépassé leur limite. Pour que
le premier cas reste rare, le serveur confie une page au processus d'analyse qui détient ses
fonctions chaque fois que celui-ci est libre, et à un autre seulement quand il est occupé. Une page
avec son propre allocateur global ne conserve rien et envoie ses fonctions à chaque fois. La ligne
du journal d'une préparation dit combien de fonctions ont été envoyées, par exemple
`ready, 973 library functions kept, 1 translated, 974 sent` la première fois et
`ready, 974 library functions kept, 0 translated, 0 sent` après une modification.

La mesure confirme la cause trouvée pour la 0.1.3 : une modification de la page de 7 lignes prend
6.33 à 6.57 ms au lieu de 10.04 à 10.17 ms, soit 3.5 à 3.8 ms de moins, et on attendait 3.9 ms
pour les 973 fonctions conservées. L'interpréteur, qui trouve désormais une fonction dans deux
listes, est aussi rapide qu'avant.

### Une page qui met fin au processus

`std::process::exit` recevait un 501, parce que la bibliothèque demande à la bibliothèque C où se
trouve la variable `errno` du thread avant de mettre fin au processus. L'interpréteur répond
désormais à cette question, et à la fin du processus elle-même : la bibliothèque vide la sortie
standard, les destructeurs des valeurs locales au thread s'exécutent, comme la bibliothèque C les
exécute lors de `exit`, et la requête reçoit pour réponse un 500 et
`the program ended the process with exit code 3`. Ce que la page a affiché se trouve dans le
journal, comme d'habitude. Un test compare cinq cas avec le programme natif, dont un où le
destructeur d'une valeur locale au thread affiche quelque chose après `exit`.

### Les services du système

- **L'emplacement de `errno`.** Chaque requête en a un, quatre octets sur son tas, à zéro au départ.
  `io::Error::last_os_error()` fonctionne.
- **Le texte d'une erreur du système.** Afficher une `io::Error` qui contient un numéro du système,
  comme celle que crée `io::Error::from_raw_os_error(2)`, demande son texte à la bibliothèque C.
  L'interpréteur le demande à la bibliothèque C du serveur, en passant par la bibliothèque standard
  du serveur, la page lit donc `No such file or directory (os error 2)` comme le fait un programme
  natif sur la même machine. Le texte n'est pas écrit dans l'interpréteur.
- **`strlen`**, que la bibliothèque appelle pour lire un tel texte.
- **`std::process::id()`** renvoie le numéro de processus du serveur. La page s'exécute dans ce
  processus, et un message de panique le nomme déjà comme numéro du thread. Un programme natif
  renvoie le sien.
- **`is_terminal()`** renvoie `false` pour l'entrée standard, la sortie standard et la sortie
  d'erreur standard. Ce qu'une page affiche va dans le journal du serveur, pas dans un terminal.
- **Les fonctions externes sont aussi trouvées par le nom sous lequel elles sont liées.** La
  bibliothèque déclare l'emplacement de `errno` sous le nom `errno_location` et le lie sous le nom
  `__errno_location`, et le texte d'une erreur sous le nom `strerror_r`, lié sous le nom
  `__xpg_strerror_r`.

### Le lancement d'un thread est nommé

Une page qui lance un thread recevait un 501 et le nom `getenv`, parce que la bibliothèque lit la
variable `RUST_MIN_STACK` avant de lancer le thread. Désormais, `std::thread::spawn`,
`thread::Builder::spawn` et `std::thread::scope` se terminent par
`the program reached the start of a thread, which is not supported yet`.

### Un paramètre non signé refuse un signe moins

`?count=-0` pour un paramètre `count: u8` était pris pour zéro. Rust lui-même refuse ce texte :
`"-0".parse::<u8>()` est une erreur, parce qu'un type non signé n'accepte aucun autre signe que `+`.
La réponse est désormais 400, comme pour `-1`. Le défaut a été trouvé pendant l'écriture de
l'oracle de la nouvelle cible de fuzzing.

### Un catalogue d'appels

Ce que l'arithmétique a reçu dans la 0.1.0, les appels l'ont désormais. `tests/programs/calls.rs`
contient 20 sortes d'appel, depuis un appel direct, en passant par des pointeurs de fonction créés à
partir de fonctions et de fermetures, des fermetures derrière `impl Fn`, `&dyn Fn`,
`&mut dyn FnMut`, `Box<dyn FnOnce>` et `Rc<dyn Fn>`, des méthodes d'un trait avec répartition
statique, par `&dyn`, `Box<dyn>` et `Rc<dyn>`, sur un type de taille nulle, après une conversion
vers le second supertrait et avec `self: Box<Self>`, jusqu'à une fonction `#[track_caller]` et un
pointeur de fonction dans une structure et dans un tableau. Chacune est appelée avec dix listes
d'arguments : une valeur ; deux valeurs ; une valeur de taille nulle avant deux valeurs ; `()` entre
deux valeurs ; deux valeurs entre un `u128`, un `f32` et un `char` ; un tableau de 96 octets entre
deux valeurs ; un `&str`, une référence et une valeur ; une slice entre deux valeurs ; une `Box`, une
valeur et une valeur de taille nulle ; et un tuple de deux valeurs avec un `i8`. Chaque liste est
remplie avec 28 types, depuis `()` et chaque taille d'entier, en passant par les nombres à virgule
flottante, `char`, les tuples avec octets de remplissage, les structures, les énumérations avec
données, les tableaux, `&str`, `String`, `Vec`, `Box`, `Rc<str>` et les slices, jusqu'à `Option`
avec une niche et `Result`. Avec quatre valeurs pour chacun, cela fait 22,400 cas, et chacun est
comparé avec le même fichier compilé dans le processus de test. L'exécution habituelle en prend un
sur 29, l'exécution approfondie les prend tous, ce qui dure 45 secondes. Les 22,400 cas concordent
tous. La 0.1.2 ne peut pas du tout exécuter le fichier, parce qu'elle refuse `Rc<dyn Trait>` à la
préparation de la page. La 0.1.3 publiée a reçu 120 cas choisis au hasard et a répondu à chacun
comme le Rust natif.

### Une quatrième cible de fuzzing

La cible `inputs` prend la valeur d'un paramètre dans une chaîne de requête et compare la façon dont
l'interpréteur la lit avec celle dont Rust la lit : `str::parse` pour les huit types entiers jusqu'à
64 bits et pour `bool`, et le texte inchangé. Elle vérifie aussi qu'une valeur passée par
l'encodage-pourcent puis relue redonne la valeur. Les trois autres cibles n'atteignent les valeurs
d'une chaîne de requête que par la ligne de requête.

### Tests

70 tests, cinq de plus que la 0.1.3 :

- `kept_library_functions_are_sent_once_per_page_and_analysis_process` prépare une page, la modifie,
  prépare 16 autres pages pour que le processus d'analyse oublie la première, modifie de nouveau la
  première, puis fait de la dernière une page avec son propre allocateur global et la remet comme
  avant. Il lit dans le journal combien de fonctions de bibliothèque chaque préparation a envoyées,
  et vérifie chaque réponse.
- `a_page_returns_to_the_analysis_process_that_keeps_its_functions` retient le premier processus
  d'analyse à la barrière pendant qu'une seconde page est préparée, de sorte que deux processus
  d'analyse conservent chacun une page, puis modifie les deux pages à tour de rôle, six fois. Aucune
  modification ne doit envoyer de fonction de bibliothèque.
- `the_process_number_is_the_server_and_no_output_is_a_terminal`.
- `a_page_that_ends_the_process_prints_what_the_native_program_prints` compile
  `tests/programs/exit.rs` en un programme natif, l'exécute pour cinq valeurs et compare le code de
  sortie et la sortie avec la réponse et la sortie de la page.
- `catalogue_of_calls_answers_like_native_rust` exécute le catalogue décrit plus haut.
- `library_functions_are_translated_once_per_analysis_process` vérifie aussi combien de fonctions
  chaque préparation a envoyées, `rust_outside_the_scope_is_reported` attend le nouveau message pour
  un thread lancé avec `spawn` et avec `scope`, et `parameters_are_taken_from_the_address_by_name`
  attend un 400 pour `-0` en tant que `u8` et accepte `+2`.
- Parmi les fichiers de la relecture, `pages/d03-io-errors.rs` concorde désormais avec le programme
  natif pour les 19 entrées, `pages/d02-environment.rs` diffère pour 4 au lieu de 5 et
  `pages/e02-output-more.rs` pour 2 au lieu de 3. 141 des 170 fichiers concordent pour chaque
  entrée.

### Mesuré

Tous les chiffres ont été mesurés sur la machine de test Linux pendant qu'elle était au repos, avec
`measure.py`, trois exécutions chacun, sauf la phase `pause` avec 15 démarrages par ligne et la
phase `pages` avec une exécution par version, après le même démarrage de la machine que les
chiffres de la 0.1.1 à la 0.1.3. Le benchmark, les premiers démarrages et les phases `pause` et `pages` ont été
exécutés en alternance avec `rusterpret` 0.1.3 tel qu'installé depuis crates.io. Pour les quatre
voies de l'interface et pour la mesure `endurance`, les chiffres de la 0.1.3 sont ceux de sa propre
section, mesurés la veille au soir. Les autres processus ont utilisé 0.02 à 0.03 processeur pendant
les exécutions. Les chiffres sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **Une requête après une modification prend 3.4 à 5.2 ms de moins :** 6.33 à 6.57 ms contre 10.04
  à 10.17 ms pour une page de 7 lignes, 7.99 à 8.22 ms contre 11.60 à 12.00 ms pour 59 lignes,
  36.13 à 36.40 ms contre 40.89 à 41.28 ms pour un programme de 196 lignes, et 25.09 à 25.21 ms
  contre 28.88 à 29.30 ms pour la page avec un module. Par l'API HTTP et par MCP, c'est la même
  chose.
- **Les préparations de la mesure `endurance` prennent 9 à 14 pour cent de moins :** 36.2 ms contre
  40.8 à 41.5 ms avec un client sur une machine au repos, 102 à 104 ms contre 114 à 116 ms sur une
  machine chargée.
- **L'interpréteur est aussi rapide que dans la 0.1.3.** `fib(27)` prend 34.21 à 34.97 ms contre
  34.14 à 34.73 ms, et une requête inchangée, la première requête d'un processus neuf et les onze
  programmes de test prennent autant de temps qu'avant.
- **Le serveur occupe moins de mémoire :** 45 à 46 MiB avec quatre clients contre 51 à 57 MiB, et
  tous les processus ensemble 517 à 574 MiB contre 616 à 674 MiB. Avec 24 pages, il occupe autant
  qu'avant, environ 3 MiB pour chacune, parce que chaque page reçoit toujours sa propre copie des
  fonctions conservées la première fois.
- **Le programme est 3 pour cent plus gros :** 1,291,024 octets au lieu de 1,254,856, compilé en
  6.1 secondes au lieu de 5.8. Le premier démarrage prépare la bibliothèque standard en 14.16 à
  14.66 s, comme avant.
- **Rien n'est devenu nettement plus lent.** La première requête d'un processus neuf se situait
  plus haut dans le benchmark, 34.81 à 36.15 ms contre 34.41 à 35.24 ms. Elle a été mesurée de
  nouveau directement, 100 démarrages de chaque programme en alternance, trois fois, et les médianes
  étaient les mêmes à 0.11 ms près. Le 95e centile du temps entre le démarrage et l'ouverture du port
  se situe plus haut, 7.8 à 10.0 ms contre 7.2 à 7.5 ms, tandis que les médianes se recoupent, 6.58
  à 6.93 ms contre 6.60 à 6.71 ms. Le démarrage du serveur n'a pas changé dans la 0.1.4, et ce point
  n'a pas été examiné plus avant. Un appel inchangé de la grande page se situe 0.002
  à 0.005 ms plus haut par trois des quatre voies, face à des chiffres de la 0.1.3 mesurés la veille au soir.

### Vérification de la 0.1.4

- 70 tests dans `tests/acceptance.rs`, tous sous Linux. 69 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur.
- Nouveaux tests par rapport à la 0.1.3 : les cinq listés plus haut. L'un compare avec un programme
  natif que le test compile avec `rustc`, un autre avec 22,400 cas d'un fichier compilé dans le
  programme de test.
- `uv run --no-project testctl.py full` a réussi sur l'état final, sur une copie isolée, avec
  `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du programme et du paquet de fuzzing,
  les 70 tests, la vérification avec le client TypeScript officiel sur les deux transports,
  l'exécution aléatoire approfondie avec une nouvelle graine (chaque cas des catalogues
  d'arithmétique et d'appels, chacun des 70 fichiers du compilateur, chacun des 170 fichiers de la
  relecture avec ses 19 entrées, et 20,000 tours chacun pour les autres comparaisons et pour les
  requêtes aléatoires, rien trouvé dans ce budget), trois minutes de fuzzing pour chacune des quatre
  cibles (rien trouvé dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien.
  Omis : Miri et Loom, parce que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell`
  dans `src/`. Incomplet : rien. Aucune planification n'est en place, et l'exécution le dit.
- Les mesures ont été exécutées avec `measure.py` sur le code qui est publié : le benchmark trois
  fois sur la 0.1.3 installée et trois fois sur la 0.1.4, en alternance, la première requête après
  une pause avec 15 démarrages par ligne, le premier démarrage trois fois par version, trois
  exécutions de la phase `interface`, trois exécutions de la mesure `endurance` et une exécution de
  la phase `pages` par version. Chaque chiffre que les documents citent pour la 0.1.4 vient de ces
  exécutions, sauf la comparaison directe de la première requête, qui dit comment elle a été
  mesurée.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail. Une ligne n'a pas été
  répétée : l'ouverture d'une page dans un navigateur. Le navigateur de cette machine n'a pas le droit
  d'ouvrir des adresses locales.
- Non exécuté : quoi que ce soit sous macOS, quoi que ce soit sous Windows, un produit d'assistant
  connecté au serveur MCP, les phases `written` et `long` de `measure.py`, une mesure de plusieurs
  heures, plus de quatre clients à la fois.

### Publication de la 0.1.4

Publié le 2026-11-30 : le commit `e604164` avec l'étiquette `v0.1.4` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.4 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.4 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 7.4 secondes, la compilation 6.6 secondes. Le premier démarrage de la commande installée a préparé la bibliothèque standard en 14.7 secondes. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,291,176 octets, un peu plus que le build dans le checkout, parce que les chemins qui y sont compilés sont plus longs.
- L'interface de la commande installée : lancée sous la forme `rusterpret mcp` sur une copie de `examples/site`, elle a répondu au client TypeScript officiel pour MCP avec onze outils, trois prompts et les fichiers du dossier, et `run` a renvoyé `42` pour `/double` avec `x=21`. Une fois la commande lancée avec `--port`, l'outil `about` a nommé l'adresse, et `curl` y a obtenu `42` pendant que le client était connecté.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.3, l'a remplacé par la 0.1.4 en 6.7 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard, en 14.4 secondes. Le dossier de la 0.1.3 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.4. 29 secondes au total, 6.7 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt a passé `cargo test` avec 70 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. La même vérification sur un Mac n'est pas possible actuellement : il n'y a pas de Mac pour ce projet.

### Pas encore pris en charge dans la 0.1.4

Tout ce qui est listé pour la 0.1.3 reste valable, sauf `std::process::exit`, `std::process::id()`,
`is_terminal()`, le texte d'une erreur du système et `io::Error::last_os_error()`.

### Erreurs de la 0.1.4 et leurs enseignements

- **Une modification par laquelle passe chaque fonction externe a été vérifiée avec le seul cas pour
  lequel elle avait été faite.** Trouver les fonctions externes par le nom sous lequel elles sont
  liées a fait fonctionner `__errno_location`, et le test correspondant a réussi. Cela a aussi fait
  se terminer chaque panique par un 501, parce que la fonction qui signale une panique est liée sous
  un autre nom. Le test suivant avec une panique l'a montré avant que quoi que ce soit ne soit
  commité comme terminé. Le nom de liaison est désormais essayé en premier, et le nom de l'item
  ensuite. Règle : une modification sur un chemin que prennent tous les appels d'une même sorte est
  suivie de toute la suite de tests avant l'étape suivante, et non du seul test du nouveau cas.
- **Une plage comparée à une autre tirée d'autres relevés, et une phrase sur une seule voie étendue
  à toutes.** La première version des chiffres mesurés comparait tous les processus de la 0.1.4
  après 20,004 préparations avec ceux de la 0.1.3 sur tous les relevés à partir de 4,004, et donnait
  l'écart de la voie du navigateur comme celui de chaque voie. Les traducteurs ont trouvé les deux
  en vérifiant les chiffres d'après les tableaux. Règle : une plage citée face à une autre provient
  des mêmes relevés, et une phrase sur plusieurs lignes d'un tableau est vérifiée sur chaque ligne.

## 0.1.3 (2026-11-30)

La 0.1.3 corrige l'interpréteur. Plusieurs de ses erreurs renvoyaient des résultats faux sans aucun
message. Les deux pires : une fermeture utilisée comme pointeur de fonction recevait ses arguments
décalés d'une place, et un objet trait converti vers son second supertrait appelait la mauvaise
méthode. Les deux se trouvent dans chaque version depuis la 0.0.3, ce qui a été vérifié en exécutant
la 0.0.3, la 0.1.0, la 0.1.1 et la 0.1.2. La première a été trouvée par hasard, pendant la
correction d'un défaut plus petit de la liste des travaux ouverts, et elle a conduit à une relecture
de la façon dont l'interpréteur appelle les fonctions et dont une requête se termine. Cette
relecture a trouvé davantage : des messages de panique qui nommaient la mauvaise ligne, des appels
ordinaires à la bibliothèque comme `collect::<Result<Vec<_>, _>>()` et `text.contains("fox")` qui
recevaient un 501, un allocateur global de la page qui n'était jamais appelé, et des valeurs sur la
pile qui n'étaient pas alignées. L'interface pour les programmes est inchangée. La 0.1.3 a été
développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) et n'a tourné ni sur un
Mac ni sous Windows.

### Une fermeture utilisée comme pointeur de fonction renvoyait un résultat faux

```rust
pub fn run(x: i32) -> i32 {
    let first: fn(i32, i32) -> i32 = |a, b| a * 10 + b;
    let second: fn(i32) -> i32 = |a| a + 1;
    first(x, 3) * 1000 + second(x)
}
```

Le Rust natif répond `53006` pour `x=5` et `73008` pour `x=7`. Rusterpret 0.1.2 répondait `30004`
pour les deux, avec le statut 200.

- **La cause.** L'interpréteur remettait les arguments d'un appel à la fonction appelée selon leur
  position. Une fermeture qui ne capture rien est une valeur de taille nulle, et la fonction que le
  compilateur produit pour elle prend cette valeur comme premier paramètre. Un appel par un pointeur
  de fonction ne la transmet pas. Le premier argument arrivait donc à la place de la valeur vide,
  chaque autre argument une place trop tôt, et le dernier paramètre n'était jamais écrit. La fonction
  y lisait ce qu'un appel antérieur avait laissé sur la pile, ou zéro sur une pile neuve.
- **La correction.** Une valeur de taille nulle n'occupe aucune place dans un appel, du côté de
  l'appelant comme du côté de la fonction appelée, comme dans la convention d'appel de Rust
  lui-même. Cela vaut pour chaque appel : direct, par un pointeur, par un objet trait, et avec les
  arguments d'une fermeture que le compilateur transmet sous forme de tuple.
- **Qui était concerné.** Tout programme qui convertit une fermeture en pointeur de fonction : une
  table de valeurs `fn` écrites comme des fermetures, un paramètre de rappel de type `fn(...)` auquel
  on donne une fermeture, et `thread_local!`, parce que la bibliothèque standard conserve la fonction
  d'accès de chaque valeur locale au thread sous la forme d'un tel pointeur, précisément. C'est ainsi
  que l'erreur a été trouvée : une page avec deux valeurs locales au thread se terminait par
  `invalid memory access at address 0x1`, et le `1` était la valeur de la première, lue comme un
  pointeur par la seconde.
- **Pourquoi aucun test ne l'avait vue.** Les tests des pointeurs de fonction utilisaient des items
  de fonction, `fn name`, et jamais une fermeture. Le README disait de son tableau du langage que
  chaque ligne est couverte par un test qui compare avec le Rust natif. C'était vrai de chaque ligne,
  et non de chaque forme que prend une ligne.

### Un objet trait converti vers son second supertrait appelait la mauvaise méthode

```rust
trait Named {
    fn name(&self) -> String;
}

trait Measured {
    fn size(&self) -> i32;
}

trait Figure: Named + Measured {}

struct Disc(i32);

impl Named for Disc {
    fn name(&self) -> String {
        String::from("disc")
    }
}

impl Measured for Disc {
    fn size(&self) -> i32 {
        self.0
    }
}

impl Figure for Disc {}

pub fn run(x: i32) -> i32 {
    let figure: &dyn Figure = &Disc(x);
    let measured: &dyn Measured = figure;
    measured.size()
}
```

Le Rust natif répond `x`. Rusterpret 0.1.2 répondait `4` pour 5, 7 et 21, avec le statut 200.

- **La cause.** Un objet trait porte un pointeur vers la table de ses méthodes. La table de `Figure`
  commence comme la table de son premier supertrait, une conversion vers `Named` peut donc garder le
  pointeur. Pour tout autre supertrait, la table de `Figure` contient un pointeur vers une table
  propre à ce supertrait, et la conversion doit le charger. L'interpréteur gardait l'ancien pointeur
  dans tous les cas, `size` était donc cherchée à la place où la table de `Figure` a `name`.
- **La correction.** La conversion demande au compilateur à quelle place de la table se trouve le
  pointeur du supertrait et le charge de là, comme le fait la génération de code du compilateur
  lui-même. L'erreur a été trouvée en lisant ce code après la première erreur, et non par une page en
  échec.
- **Qui était concerné.** Tout programme qui convertit un objet trait vers un supertrait autre que le
  premier, avec `&dyn`, `Box<dyn>` ou un autre pointeur. Cette conversion fait partie du Rust stable
  depuis la 1.86.

### `Box<dyn FnOnce>` peut être appelée

Une fermeture de la sorte `FnOnce` mise en boîte se terminait par le statut 500 et
`invalid memory access`, que la fermeture capture quelque chose ou non. L'appeler déplace une valeur
de taille inconnue hors de la boîte, et l'interpréteur transmettait cette valeur comme si elle avait
une taille. Une telle valeur est désormais transmise comme ce qu'elle est en Rust compilé : un
pointeur vers elle, accompagné de sa table de méthodes.

### `Rc<dyn Trait>`, `Arc<dyn Trait>` et `Rc<[T]>`

Transformer un `Rc` ou un `Arc` d'une valeur en celui d'un objet trait ou d'une slice recevait
un 501. Dans la toolchain épinglée, le pointeur qu'ils contiennent est un type à motif, un pointeur
qui n'est jamais nul, et la conversion ne regardait pas à travers lui. Elle le fait désormais.
`Box<dyn Trait>` et les références n'étaient pas concernées.

### Les messages de panique nommaient la mauvaise ligne

```rust
            value
                .or(None)
                .unwrap()
```

Pour un appel écrit comme une méthode, l'interpréteur prenait comme position de l'appel l'endroit où
commence l'expression entière, alors que le compilateur prend la position du nom de la méthode. Sur
une seule ligne, cela déplace la colonne. Dans une chaîne sur plusieurs lignes, cela nomme une autre
ligne : avec ces trois lignes comme lignes 27 à 29 d'un fichier et `value` valant `None`, le Rust
natif signale `29:18` et Rusterpret 0.1.2 signalait `27:13`. Chaque `unwrap`, `expect`, `borrow_mut`
et `Location::caller()` derrière un appel de méthode était concerné. L'interpréteur prend désormais
la position que prend la génération de code du compilateur.

Deux autres erreurs avec la position de l'appelant :

- **Une méthode `#[track_caller]` appelée par un objet trait** se terminait par le statut 500 et
  `invalid memory access`. Il suffisait d'indexer un `&dyn Index<usize, Output = u32>` hors de ses
  limites, parce que `Index::index` porte cet attribut. L'appelant ne transmettait pas sa position
  dans un appel par une table de méthodes.
- **`#[track_caller]` sur `run` elle-même** recevait pour réponse `internal interpreter error`. Rien
  dans le programme n'appelle `run`, elle reçoit donc désormais la position de sa propre définition,
  comme une fonction appelée par un pointeur.

### Les constructeurs de la bibliothèque comme fonctions

`Some`, `Ok`, `Err`, `Wrapping`, `Reverse` et les autres constructeurs de types de la bibliothèque,
utilisés comme valeur de fonction comme dans `.map(Some)`, recevaient un 501 et « for which the
compiler has no MIR ». La bibliothèque le fait elle-même dans du code ordinaire, ceux-ci recevaient
donc aussi un 501 : `collect::<Result<Vec<_>, _>>()`, `collect::<Option<Vec<_>>>()`,
`.cycle().skip(n)` et `.chain(..).nth(n)`, les deux derniers seulement quand ils sautent assez loin.
Le compilateur conserve le corps d'un constructeur sous la forme qu'il utilise pour l'évaluation à la
compilation, et l'interpréteur le prend désormais là. Les constructeurs des types propres à la page
fonctionnaient déjà.

### La recherche dans du texte atteignait des instructions vectorielles

`text.contains("fox")` recevait un 501 et le nom `simd_splat` quand le motif avait 2 à 32 octets et
le texte au moins 15 octets de plus que le motif, et `is_ascii()` un 501 et `simd_or` à partir de
64 octets. Sur x86_64, la bibliothèque cherche dans de tels textes avec des instructions
vectorielles, y compris dans la forme sous laquelle Rusterpret la prépare. L'interpréteur exécute
désormais les opérations vectorielles dont la bibliothèque se sert, une voie après l'autre : les
opérations arithmétiques et bit à bit, les comparaisons, `simd_splat`, `simd_bitmask`,
`simd_shuffle`, `simd_select`, `simd_cast`, les réductions par et, par ou et par ou exclusif,
l'addition et la soustraction saturantes, et la lecture et l'écriture d'une voie. Avec elles,
`find`, `rfind`, `matches`, `split` et `replace` avec un motif textuel fonctionnent sur de longs
textes, tout comme 22 fonctions de `std::arch::x86_64` pour SSE2 que le programme de test appelle.
Les opérations vectorielles au-delà de celles-ci, sur les nombres à virgule flottante par exemple,
reçoivent toujours un 501.

### Un allocateur global de la page n'était jamais appelé

Une page avec `#[global_allocator]` s'exécutait avec l'allocateur de l'interpréteur, et un
allocateur qui compte ne comptait rien : le Rust natif répond `1` pour un seul `Box::new`, Rusterpret
0.1.2 répondait `0`. L'interpréteur appelle désormais l'allocateur de la page pour chaque allocation,
et cet allocateur peut transmettre le travail à `std::alloc::System`. Une telle page est préparée
sans les fonctions de bibliothèque conservées, parce que celles-ci ont été traduites pour
l'allocateur de l'interpréteur, sa préparation prend donc plus de temps.

### Les valeurs alignées sur plus de 16 octets sur la pile

Une valeur locale d'un type avec `#[repr(align(128))]` se trouvait à une adresse qui n'était pas un
multiple de 128 : le Rust natif répond `0` pour le reste, Rusterpret 0.1.2 répondait `32` ou `96`.
Sur le tas et dans un `static`, l'adresse était juste. Une fonction avec une telle valeur reçoit
désormais sa partie de la pile à une adresse qui convient, jusqu'à 4096 octets. Au-delà, la page
reçoit un 501.

### Les valeurs locales au thread avec un destructeur

Un `thread_local!` dont le type a un destructeur, un `RefCell<Vec<T>>` ou un `RefCell<String>` par
exemple, recevait un 501 et le nom `pthread_key_create`, quand l'erreur du pointeur de fonction ne
mettait pas d'abord fin à la page. La bibliothèque standard enregistre le destructeur d'une telle
valeur auprès de la bibliothèque C, par `__cxa_thread_atexit_impl`, et, là où cette fonction manque,
avec une clé de la bibliothèque de threads, et c'est ce que nommait le 501. L'interpréteur prend
désormais le premier appel à son compte : il conserve les destructeurs enregistrés et les exécute
quand la requête se termine, le dernier enregistré d'abord, ce qui est l'ordre de la bibliothèque C à
la fin du thread principal. Les valeurs locales au thread sans destructeur fonctionnaient déjà.

### Une requête commence et finit comme un processus

Chaque requête s'exécute dans une mémoire qui lui est propre, comme un programme lancé pour elle.
Ce que le runtime de la bibliothèque standard fait autour de `main` manquait autour de `run` :

- **Avant `run`**, la bibliothèque note quel thread est le thread principal, c'est la première
  instruction de `std::rt::init`. L'interpréteur appelle désormais les deux fonctions de cette
  instruction, `thread::current_id` et `thread::main_thread::set`. Un message de panique commence
  par `thread 'main'` comme dans un programme natif, là où il disait `thread '<unnamed>'`
  auparavant.
- **Après `run`**, la bibliothèque exécute `std::rt::cleanup`, qui écrit ce qui reste dans le tampon
  de la sortie standard. L'interpréteur l'appelle désormais quand `run` a rendu la main et quand une
  panique a quitté `run`, les deux cas où un programme natif le fait. Il exécute ensuite les
  destructeurs des valeurs locales au thread. **Ce qu'une page affiche sans saut de ligne final
  n'est plus perdu**, ce que la relecture de la 0.1.2 avait trouvé.
- **La valeur d'une panique qui quitte `run` est libérée**, avec son destructeur, avant le
  nettoyage, comme le fait le runtime avec une panique qui quitte `main`. Elle n'était jamais libérée
  auparavant.
- **Pas après un arrêt brutal**, comme dans un programme natif, ni quand l'interpréteur arrête
  lui-même une page, à une limite ou devant quelque chose qu'il ne sait pas exécuter. Ce qui se
  trouvait alors dans le tampon n'est pas écrit.
- **`std::thread::current()` fonctionne** et nomme le thread `main` avec le `ThreadId` 1, comme dans
  un programme natif. L'appel recevait un 501. La bibliothèque alloue le handle d'un thread avec
  l'allocateur du système et enregistre son nettoyage avec une clé de la bibliothèque de threads, et
  les deux sont des appels à la bibliothèque C. L'interpréteur prend désormais lui-même en charge
  `malloc`, `calloc`, `realloc`, `free` et `posix_memalign`, sur son propre tas, avec la taille d'un
  bloc conservée devant lui, ainsi que `pthread_key_create`, `pthread_setspecific` et
  `pthread_getspecific`. `std::alloc::System` peut donc aussi être utilisé dans une page. Le
  destructeur d'une clé n'est jamais exécuté : un programme natif ne l'exécute pas non plus à la fin
  de son thread principal, ce que montre le programme de test.
- **Le prix.** Chaque requête exécute 439 pas de la bibliothèque autour de la page, 75 avant elle et
  364 après. `doubled.rs`, la plus petite page du benchmark, compte 447 pas là où elle en
  comptait 8. Ce que cela coûte en temps se trouve sous « Mesuré ». Les fonctions qui s'exécutent
  autour d'une page sont des fonctions privées de la bibliothèque et sont trouvées par leur chemin.
  Un processus d'analyse les cherche une fois et les conserve avec les fonctions de bibliothèque
  traduites.

### Corrections plus petites

- **Une panique interceptée ne retient plus de mémoire.** Pour la réponse à une panique qui quitte
  la page, l'interpréteur écrit le message de chaque panique dans un texte qui lui est propre, et il
  ne libérait jamais ce texte, qui occupe environ deux fois la longueur du message. Après
  20 paniques interceptées avec un message de 10,000 octets, 402,040 octets étaient encore alloués,
  et une page qui en interceptait 5,000 se terminait à la limite du tas, là où le Rust natif renvoie
  son résultat. Le texte est désormais libéré dès que l'interpréteur l'a lu.
- **`std::env::args()` et `std::env::vars()` reçoivent un 501.** Ils ne renvoyaient rien, comme si
  la page était un processus sans arguments et sans environnement, alors qu'un programme natif a au
  moins son propre nom. Demander une seule variable avec `std::env::var` recevait déjà un 501, et
  les trois se comportent désormais de la même façon.
- **`Backtrace::capture()` renvoie une trace d'appels avec le statut `Disabled`**, comme le fait un
  programme natif quand ni `RUST_LIB_BACKTRACE` ni `RUST_BACKTRACE` n'est définie. L'appel recevait
  un 501, parce que la bibliothèque demande la première de ces variables, et que l'interpréteur ne
  répondait que pour la seconde. Il dit désormais des deux qu'elles ne sont pas définies.
- **`fetch_max`, `fetch_min` et `fetch_nand` des types atomiques**, `std::hint::spin_loop()` et
  `std::thread::yield_now()` fonctionnent. Ils recevaient un 501.

### Deux vérifications contre ce genre d'erreur

La première erreur est restée cachée parce que rien ne comparait les deux côtés d'un appel, et parce
que le paramètre jamais écrit donnait souvent zéro à la lecture. Deux choses s'y opposent
désormais :

- **Le nombre d'arguments est vérifié.** Quand une page est préparée, chaque appel direct qu'elle
  contient est comparé avec la fonction qu'il appelle, et un appel par un pointeur est comparé au
  moment où il a lieu. Une différence met fin à la préparation ou à la requête avec
  `internal interpreter error` au lieu de laisser l'exécution se poursuivre. Avec l'ancienne façon de
  transmettre les arguments remise en place pour un essai, la page ci-dessus a répondu
  `a call through a pointer with the wrong number of arguments` au lieu de `30004`. Les fonctions
  externes à nombre variable d'arguments, dont la bibliothèque appelle une seule, font exception.
- **Les tests s'exécutent avec une mémoire marquée.** Quand la variable d'environnement
  `RUSTERPRET_MARK` est définie, chaque octet de la pile et du tas que le programme n'a pas écrit
  contient `0xA5` au lieu de zéro, une valeur lue sans avoir été écrite n'est donc pas plausible par
  hasard. Les tests la définissent pour chaque serveur qu'ils lancent. Sans elle, la mémoire est à
  zéro, comme avant, et un test vérifie les deux.

### Tests

65 tests, neuf de plus que la 0.1.2 :

- `closures_as_function_pointers_and_thread_locals_answer_like_native_rust` exécute
  `tests/programs/pointers.rs` pour 128 valeurs fixes de `x` et 100 valeurs aléatoires issues d'une
  graine et compare chaque réponse avec le même fichier compilé nativement : des fermetures comme
  pointeurs de fonction sans argument, avec un, deux et trois arguments de tailles différentes, avec
  un tuple, avec des arguments de taille nulle à chaque position, des pointeurs de fonction dans une
  structure, dans un tableau, dans une variable statique et comme résultat d'une fonction, un
  pointeur de fonction et un item de fonction passés là où une fermeture est attendue,
  `Box<dyn Fn>`, `Box<dyn FnOnce>` avec et sans valeurs capturées, une liste de fermetures mises en
  boîte appelées par une `Box<dyn FnMut>`, `&dyn Fn`, `Rc<dyn Fn>`, `Arc<dyn Fn>`, `Rc<dyn Trait>`,
  `Rc<[T]>`, un objet trait converti vers son premier et vers son second supertrait en tant que
  référence et en tant que boîte, des valeurs alignées sur 64 et sur 4096 octets sur la pile, sur le
  tas et comme arguments, et quatre valeurs locales au thread, dont deux avec un destructeur.
- `caller_locations_and_constructors_as_functions_answer_like_native_rust` fait de même avec
  `tests/programs/callers.rs` : la ligne et la colonne de `Location::caller()` derrière des appels de
  méthode sur une seule ligne et dans une chaîne sur plusieurs lignes, derrière un pointeur de
  fonction et derrière des objets trait avec et sans `#[track_caller]`, un indice hors limites par
  `&dyn Index`, `#[track_caller]` sur `run`, les constructeurs `Some`, `Ok`, `Wrapping`, `Reverse` et
  `ControlFlow::Break` comme fonctions, `collect` vers `Result` et vers `Option`, `cycle().skip(n)`,
  `chain(..).nth(n)`, et `fetch_max`, `fetch_min` et `fetch_nand`.
- `searches_in_text_and_vectors_of_the_processor_answer_like_native_rust` fait de même avec
  `tests/programs/text.rs` : dix motifs dans un texte de 113 octets et dans trois fois ce texte avec
  `contains`, `find`, `rfind`, `matches` et `split`, `is_ascii` sur six textes et slices de part et
  d'autre de 64 octets, et 22 fonctions de `std::arch::x86_64` sur des vecteurs de 16 octets.
- `a_page_prints_what_the_native_program_prints_until_its_end` compile `tests/programs/printing.rs`
  en un programme natif avec un `main` qui appelle `run`, le lance pour chacun des 21 cas avec sa
  sortie standard et sa sortie d'erreur standard dans un seul fichier, et compare le code de sortie
  et ce fichier avec le statut, la réponse et la sortie de la page. Parmi les cas : une sortie sans
  saut de ligne, après une ligne, plus longue que le tampon, mêlée à la sortie d'erreur standard,
  avec un verrou qui n'est jamais rendu, à travers un `BufWriter`, vidée par la page, autour d'une
  panique interceptée, depuis un destructeur, avant une panique qui quitte la page avec et sans
  message, depuis les destructeurs de valeurs locales au thread dans les deux ordres
  d'enregistrement et après une panique, un `unwrap` à la fin d'une chaîne sur trois lignes, une
  panique à l'intérieur d'une fonction générique de la bibliothèque, et une panique dont la valeur a
  un destructeur. La comparaison laisse de côté deux choses qui diffèrent par nature : le nombre
  entre parenthèses après le nom du thread dans un message de panique, et la ligne
  `note: run with RUST_BACKTRACE=1`, que l'interpréteur n'affiche pas.
- `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` compare
  `tests/programs/process.rs` avec le programme natif de la même façon, dans 7 cas : le nom et le
  `ThreadId` du thread courant, deux clés de la bibliothèque de threads avec un destructeur qui ne
  doit pas s'exécuter, des blocs de six tailles et alignements venant de `std::alloc::System`,
  alloués, mis à zéro, agrandis, réduits et rendus, et une panique après la création du handle du
  thread.
- `a_global_allocator_of_the_page_is_called_like_in_the_native_program` compare
  `tests/programs/allocator.rs` avec le programme natif dans 8 cas : combien de fois l'allocateur de
  la page est sollicité pour allouer, pour allouer de la mémoire mise à zéro, pour redimensionner et
  pour libérer, et pour combien d'octets, pendant qu'une `Box`, un `Vec` qui grandit, un tampon mis à
  zéro, des textes, une liste de textes et un `Rc` sont créés puis libérés, et combien de blocs
  restent après 20 paniques interceptées.
- Le test de ce qui n'est pas pris en charge,
  `rust_outside_the_scope_is_reported`, attend désormais aussi un 501 pour
  `std::env::args()` et pour `std::env::vars()`, et le statut `Disabled` de `Backtrace::capture()`.
- `memory_nobody_wrote_is_marked_in_the_tests_and_zero_otherwise` lit de la mémoire qui vient d'être
  allouée, avec et sans `RUSTERPRET_MARK`.
- `a_value_aligned_beyond_a_page_on_the_stack_is_reported` attend un 501 pour une valeur locale
  alignée sur 8192 octets.
- `pages_of_the_review_answer_like_native_rust_where_they_did` exécute les 170 fichiers de la
  relecture décrite plus bas, qui se trouvent dans `tests/review/`. Il compile chacun en un programme
  natif, l'exécute ainsi que la page avec 19 entrées, et compare comment les deux se terminent, ce
  qu'ils renvoient et ce qu'ils affichent. Pour 140 fichiers, chaque entrée doit concorder. Pour les
  30 autres, le test retient combien d'entrées diffèrent, et échoue quand ce nombre change dans un
  sens ou dans l'autre. L'exécution habituelle prend un fichier sur dix-sept, l'exécution
  approfondie les prend tous, ce qui dure 17 minutes.

### Une relecture indépendante des appels et de la fin d'une requête

Après les premières corrections, un relecteur qui n'avait pas écrit l'interpréteur a attaqué le
programme compilé, comme avant la 0.1.2, cette fois non par l'interface mais par le langage. Le
relecteur disposait d'un outil qui compile une page en un programme natif, l'exécute, exécute la même
page par l'interpréteur et compare comment les deux se terminent, ce qu'ils renvoient et ce qu'ils
affichent. En 94 pages sur chaque façon d'appeler une fonction, sur les formes des arguments et des
résultats, sur l'ordre de l'évaluation et des destructeurs, sur les valeurs locales au thread et sur
la fin d'une requête, le relecteur a trouvé onze différences :

| Trouvé | Nature | Dans la 0.1.3 |
| --- | --- | --- |
| la position d'un appel de méthode dans `Location::caller()` et dans les messages de panique | résultat faux | corrigé |
| un allocateur global de la page n'est jamais appelé | résultat faux | corrigé |
| des valeurs alignées sur plus de 16 octets sur la pile | résultat faux | corrigé |
| une méthode `#[track_caller]` par un objet trait | statut 500 pour du Rust valide | corrigé |
| `#[track_caller]` sur `run` | statut 500 pour du Rust valide | corrigé |
| la valeur d'une panique qui quitte la page n'est pas libérée | sortie manquante | corrigé |
| le chemin de la bibliothèque dans un message de panique | autre texte | reste, voir plus bas |
| les constructeurs de la bibliothèque comme fonctions | 501 | corrigé |
| les opérations vectorielles à l'intérieur de la bibliothèque | 501 | corrigé pour ce que la bibliothèque utilise dans le texte |
| la crate d'une page s'appelle `rusterpret_source` dans `type_name` et `module_path!` | autre texte | reste, voir plus bas |
| la sortie d'une page dans une réponse de l'interface s'arrête après 1 MiB | voulu | reste, `printed_bytes` donne la longueur totale |

Les deux erreurs que le développeur avait trouvées avant la relecture, la fermeture comme pointeur de
fonction et la conversion vers le second supertrait, ont été signalées au relecteur, avec la consigne
de tester durement leurs alentours. Rien de plus n'y a été trouvé. Ce que la relecture a atteint et
que l'interpréteur refuse toujours avec un 501 se trouve dans la liste de ce qui n'est pas pris en
charge.

Dans une seconde passe, le relecteur a quitté les appels et a écrit ce qu'une page contiendrait :
34 programmes de 100 à 250 lignes, parmi lesquels un tableau d'enregistrements, un moteur de
templates, un lecteur et un générateur de JSON, un convertisseur depuis Markdown, un calendrier, des
montants avec arrondi, la mise en page de texte avec Unicode, un index de recherche et une petite
expression régulière, chacun avec 12 entrées. 403 de ces comparaisons concordaient avec le Rust
natif et 5 se sont terminées à la limite de pas. Puis ont suivi les méthodes de la bibliothèque,
avec de longues entrées : la recherche dans des textes allant jusqu'à 1,000 octets, la
classification de chaque caractère jusqu'à `0x40000`, la famille de `sort` pour des listes allant
jusqu'à 1,500 éléments, les collections face à un modèle, environ 70 itérateurs à 12 positions
chacun, le formatage et l'analyse d'entiers et d'environ 4,000 nombres à virgule flottante. Parmi
les pages de la première passe, 78 ont été exécutées de nouveau, avec 1,705 comparaisons qui
concordaient. Cette passe a trouvé :

| Trouvé | Nature | Dans la 0.1.3 |
| --- | --- | --- |
| une panique interceptée retient la mémoire de son message | statut 500 après de nombreuses paniques | corrigé |
| `std::env::args()` et `std::env::vars()` ne renvoient rien | résultat faux | corrigé en 501 |
| `Backtrace::capture()` | 501 | corrigé |
| une `HashMap` avec un hacheur fixe est parcourue dans un autre ordre | autre résultat là où Rust n'en spécifie aucun | reste, voir plus bas |
| `Backtrace::force_capture()` a le statut `Unsupported` | autre résultat | reste, voir plus bas |
| un allocateur global de la page voit plus d'allocations pour une panique | autre résultat | reste, voir plus bas |
| le texte d'un `TypeId` d'un type de la bibliothèque | autre texte | reste, voir plus bas |
| le chemin de la bibliothèque dans un message de panique a deux formes dans un programme natif | autre texte | reste, voir plus bas |

Les pages des deux passes et le plus petit programme pour chaque différence se trouvent dans le
dépôt, dans `tests/review/`, et un test les exécute désormais. L'outil du relecteur et le résultat
d'une exécution se trouvent dans `research/2026-11-29-review/`. Lors d'une nouvelle exécution sur le
code qui est publié, avec 19 entrées pour chacun des 170 fichiers, 2,931 des 3,230 comparaisons
concordent. `results.md`, dans ce dossier, liste les 299 qui ne concordent pas, avec la raison de
chacune : 69 reçoivent un 501, 85 montrent ce qui reste différent (le chemin de la bibliothèque, le
nom de la crate, la table d'une `HashMap`, une trace d'appels forcée, le texte d'un `TypeId`),
76 comptent les allocations d'une panique ou d'une `HashMap`, 41 renvoient ou affichent plus que ce
que l'interface rend en une seule réponse, 27 se terminent à la limite de pas, et une ne peut pas
être comparée.

### Mesuré

Tous les chiffres ont été mesurés sur la machine de test Linux pendant qu'elle était au repos, avec
`measure.py`, en alternance avec `rusterpret` 0.1.2 tel qu'installé depuis crates.io, trois
exécutions chacun, après le même démarrage de la machine que les chiffres de la 0.1.1 et de la
0.1.2. Les autres processus ont utilisé 0.02 à 0.05 processeur pendant les exécutions. Les chiffres
sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **L'interpréteur est aussi rapide que dans la 0.1.2.** `fib(27)` prend 33.19 à 33.83 ms contre
  33.36 à 33.44 ms.
- **Une requête inchangée prend 0.006 à 0.021 ms de plus,** par la voie du navigateur comme par
  l'API HTTP et par MCP : 0.377 à 0.378 ms contre 0.370 à 0.371 ms pour une petite page par l'API.
  C'est le prix des 439 pas autour de chaque page.
- **Une requête après une modification prend 0.1 à 1.1 ms de plus :** 9.98 à 10.07 ms contre 9.68 à
  9.89 ms pour une page de 7 lignes, et 41.15 à 41.21 ms contre 40.40 à 40.80 ms pour un programme
  de 196 lignes. Une cause a été cherchée et trouvée : une page préparée transporte chaque fonction
  de bibliothèque conservée du processus d'analyse au serveur, et la 0.1.3 en conserve 973 dès le
  départ là où la 0.1.2 en conservait 924. Une comparaison directe a donné environ 0.004 ms pour
  chaque fonction conservée, dans les deux versions, soit 0.2 ms pour les 49 de plus. Cela explique
  les petites pages. Pour les plus grandes, cela en explique une partie, et le reste n'a pas été
  isolé. Ce n'est pas corrigé dans cette version. C'est le premier point des travaux ouverts.
- **La première requête d'un serveur fraîchement démarré prend 34.6 à 34.9 ms contre 33.5 à
  34.3 ms,** pour la même raison.
- **Une requête que la limite de pas arrête prend 520 à 525 ms contre 512 à 516 ms.** La cause n'a
  pas été isolée.
- **La mémoire est un peu plus haute.** Avec quatre clients, le serveur occupe 51 à 57 MiB contre
  45 à 56 MiB, et tous les processus ensemble 616 à 674 MiB contre 574 à 653 MiB.
- **Le programme est 3 pour cent plus gros :** 1,254,856 octets au lieu de 1,213,016, compilé en
  5.8 secondes au lieu de 5.6. Le premier démarrage prépare la bibliothèque standard en 13.70 à
  14.55 s, comme avant.
- **Une première série** du seul benchmark avait été exécutée dans l'après-midi, sur un état
  antérieur. Elle a montré les deux coûts, et après elle le processus d'analyse a été modifié pour
  chercher les fonctions autour d'une page une seule fois au lieu de le faire à chaque préparation.
  Cela n'a pas supprimé le second coût.

### Vérification de la 0.1.3

- 65 tests dans `tests/acceptance.rs`, tous sous Linux. 64 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur et refuse un espace réservé resté dans un document.
- Nouveaux tests par rapport à la 0.1.2 : les neuf listés plus haut. Quatre d'entre eux comparent
  avec un programme natif que le test compile avec `rustc`, trois avec le même fichier compilé dans
  le programme de test.
- `uv run --no-project testctl.py full` a réussi sur l'état final, sur une copie isolée, avec
  `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du programme et du paquet de fuzzing,
  les 65 tests, la vérification avec le client TypeScript officiel (32 vérifications sur chaque
  transport), l'exécution aléatoire approfondie avec une nouvelle graine (chaque cas du catalogue
  d'arithmétique, chacun des 70 fichiers du compilateur, chacun des 170 fichiers de la relecture
  avec ses 19 entrées, et 20,000 tours chacun pour les autres comparaisons et pour les requêtes
  aléatoires, rien trouvé dans ce budget), trois minutes de fuzzing pour chacune des trois cibles
  (rien trouvé dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien. Omis :
  Miri et Loom, parce que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans
  `src/`. Incomplet : rien. Aucune planification n'est en place, et l'exécution le dit.
- La relecture décrite plus haut : deux passes par un relecteur qui n'avait pas écrit le code, avec
  le programme compilé et un outil qui compare avec le Rust natif. Le programme n'a pas changé
  depuis le build que le relecteur a exécuté en dernier.
- Les mesures ont été exécutées avec `measure.py` sur le code qui est publié : le benchmark trois
  fois sur la 0.1.2 installée et trois fois sur la 0.1.3, en alternance, la première requête après
  une pause avec 15 démarrages par ligne, le premier démarrage trois fois par version, trois
  exécutions de la phase `interface` et trois exécutions de la mesure `endurance`. Chaque chiffre
  que les documents citent pour la 0.1.3 vient de ces exécutions, sauf les chiffres qu'ils
  présentent comme ceux de la première série et de la comparaison directe des fonctions de
  bibliothèque conservées.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail. Une ligne n'a pas été
  répétée : l'ouverture d'une page dans un navigateur. Le navigateur de cette machine n'a pas le droit
  d'ouvrir des adresses locales.
- Non exécuté : quoi que ce soit sous macOS, quoi que ce soit sous Windows, un produit d'assistant
  connecté au serveur MCP, un client de la révision `2026-07-28` écrit par quelqu'un d'autre, les
  phases `written`, `pages` et `long` de `measure.py`, une mesure de plusieurs heures, plus de
  quatre clients à la fois.

### Publication de la 0.1.3

Publié le 2026-11-30 : le commit `19c4e2f` avec l'étiquette `v0.1.3` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.3 sur crates.io. Tout a été poussé et publié depuis la machine Linux. La version était prête le soir du 2026-11-29, et son exécution complète des tests a réussi à ce moment-là. La publication a attendu le lendemain parce que le développeur n'a pas pu travailler entre-temps, et l'exécution complète des tests a été refaite sur le commit publié.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.3 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 8.6 secondes, la compilation 7.6 secondes. Le premier démarrage de la commande installée a préparé la bibliothèque standard en 19.7 secondes, alors que d'autres travaux tournaient sur la machine. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,254,872 octets, un peu plus que le build dans le checkout, parce que les chemins qui y sont compilés sont plus longs.
- L'interface de la commande installée : lancée sous la forme `rusterpret mcp` sur une copie de `examples/site`, elle a répondu au client TypeScript officiel pour MCP avec onze outils, trois prompts et les fichiers du dossier, et `run` a renvoyé `42` pour `/double` avec `x=21`. Une fois la commande lancée avec `--port`, l'outil `about` a nommé l'adresse, et `curl` y a obtenu `42` pendant que le client était connecté.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.2, l'a remplacé par la 0.1.3 en 6.6 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard, en 14.8 secondes. Le dossier de la 0.1.2 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.3. 54 secondes au total, 6.5 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt a passé `cargo test` avec 65 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. La même vérification sur un Mac n'est pas possible actuellement : il n'y a pas de Mac pour ce projet.

### Pas encore pris en charge dans la 0.1.3

Tout ce qui est listé pour la 0.1.2 reste valable, sauf la sortie perdue faute de saut de ligne et,
parmi les opérations vectorielles, celles nommées plus haut. Trouvé pendant la réalisation de cette
version, et non corrigé dans celle-ci :

- **`std::process::exit` reçoit un 501.** La sortie est vidée avant, comme dans un programme natif,
  mais ce que la requête doit répondre quand une page met fin au processus n'est pas décidé.
- **Ce qui se trouvait dans le tampon de la sortie standard quand l'interpréteur a arrêté une page
  n'est pas écrit.**
- **Un message de panique n'a pas de ligne sur `RUST_BACKTRACE`,** et le nombre entre parenthèses
  après le nom du thread est le numéro de processus du serveur.
- **La crate d'une page s'appelle `rusterpret_source`.** `std::any::type_name` et `module_path!`
  montrent ce nom, là où un build natif montre le nom du fichier.
- **`Backtrace::force_capture()` renvoie une trace d'appels avec le statut `Unsupported`**, là où
  un programme natif en capture une.
- **Une `HashMap` avec un hacheur fixe est parcourue dans un autre ordre que dans un programme
  natif,** et occupe une autre quantité de mémoire. La bibliothèque est préparée dans la forme
  qu'elle a pour Miri, et dans cette forme la table d'une `HashMap` est disposée sans instructions
  vectorielles. Rust ne spécifie pas cet ordre, et avec le hacheur par défaut il diffère de toute
  façon d'une exécution à l'autre.
- **Un allocateur global de la page voit plus d'allocations pour une panique,** six là où un
  programme natif en fait trois : l'interpréteur écrit le message dans un texte pour sa propre
  réponse.
- **Le nombre dans le texte d'un `TypeId`** d'un type de la bibliothèque, tel que `{:?}` le montre,
  n'est pas le même que dans un programme natif, parce que la bibliothèque est préparée dans une
  autre forme que celle qui est distribuée.
- **Une panique à l'intérieur de la bibliothèque nomme toujours le fichier dans le dossier de la
  toolchain.** Un programme natif le fait pour le code de la bibliothèque qui est compilé avec le
  programme, c'est-à-dire les fonctions génériques et les fonctions en ligne, et nomme
  `/rustc/5f4effd579500175af844241eb179e756190f1e7/library/…` pour le code qui a été compilé avec
  la bibliothèque. `Vec::swap_remove` avec un indice trop grand est un cas de la seconde sorte.
  Préparer la bibliothèque avec des chemins réécrits a été essayé puis retiré, parce que cela
  inverse la différence : ce sont alors les fonctions génériques qui diffèrent.
- **Atteint par la relecture, avec un 501 pour réponse :** `Condvar` et `Barrier`, qui attendent dans
  le système, `std::thread::available_parallelism()`, `std::process::id()`, la lecture de l'entrée
  standard, `is_terminal()`, le texte d'une erreur du système (l'affichage d'une `io::Error` créée
  avec `from_raw_os_error`, et `io::Error::last_os_error()`), les fermetures `async`, et les
  opérations vectorielles autres que celles nommées plus haut.
- **Atteint par la seconde passe de la relecture, avec un 501 pour réponse :** `std::thread::sleep`
  pour une durée non nulle, `env::current_dir()`, `env::temp_dir()`, `env::set_var`,
  `env::current_exe()`, `thread::park_timeout`, `Path::exists()`, le nom d'un hôte dans
  `to_socket_addrs`, et `Command`.
- **Une valeur sur la pile peut être alignée sur 4096 octets au plus.**

### Erreurs de la 0.1.3 et leurs enseignements

- **Une ligne était testée dans la forme qui venait à l'esprit.** Les pointeurs de fonction étaient
  testés avec des items de fonction, les fermetures mises en boîte avec `Fn`, les pointeurs partagés
  sans objets trait, les valeurs locales au thread sans destructeur, les conversions vers un
  supertrait avec un seul supertrait. Chacune de ces choses a une seconde forme que le langage traite
  différemment, et chaque seconde forme était cassée. Deux d'entre elles renvoyaient des résultats
  faux. Règle : une fonctionnalité est testée dans chaque forme que le langage lui connaît, tirée de
  la référence et non de la mémoire, comme l'arithmétique l'a été dans la 0.1.0. Les appels sont le
  prochain catalogue.
- **Un 501 honnête peut tout de même être un trou au milieu de code ordinaire.**
  `text.contains("fox")` et `collect::<Result<Vec<_>, _>>()` étaient refusés correctement, avec le
  nom de ce qui manquait, et dans aucune version un test ne les avait demandés, parce que les
  programmes de test utilisaient des textes courts et ne collectaient jamais vers un `Result`.
  Règle : les programmes de test ne sont pas écrits par le seul développeur. Un relecteur à qui l'on
  demande d'écrire le Rust qu'une page contiendrait trouve les appels que le développeur ne fait pas.
- **Le programme du relecteur a été remplacé pendant que le relecteur travaillait.** Le développeur
  a copié deux fois un build plus récent par-dessus pendant la seconde passe, sans un mot, et quatre
  constats ont cessé de se reproduire au milieu du travail du relecteur. Le relecteur a remarqué
  l'heure du fichier et a tout exécuté de nouveau. Règle : le programme en cours de relecture est
  remplacé entre deux passes, ou avec un message au relecteur qui indique l'heure.
- **Une traduction écrite d'après l'apparence du type.** La conversion d'un objet trait gardait le
  pointeur vers la table parce que les deux types sont des objets trait. Le code du compilateur
  lui-même pour la même conversion est court et dit quand c'est juste. Règle : là où l'interpréteur
  fait ce que fait la génération de code du compilateur, ce code est lu d'abord, au commit épinglé.
- **Une réponse fausse qui semblait juste sur une pile propre.** Le paramètre jamais écrit donnait
  zéro à la lecture tant que rien n'avait utilisé la pile auparavant, et zéro était souvent la bonne
  valeur. L'erreur ne se montrait que lorsqu'un appel antérieur y avait laissé autre chose. Règle :
  les tests s'exécutent avec une mémoire marquée au lieu d'être mise à zéro, pour que lire ce que
  personne n'a écrit ne puisse pas donner une valeur plausible.
- **L'affirmation était plus grande que la preuve.** Le README disait que chaque ligne de son tableau
  est couverte par une comparaison avec le Rust natif. Une ligne dont une seule forme est testée
  n'est pas couverte. La phrase dit désormais ce qui est comparé.

## 0.1.2 (2026-11-29)

La 0.1.2 donne à Rusterpret une interface pour les programmes : un serveur MCP et une API HTTP. Ce
qu'une personne fait à la main avec Rusterpret, un assistant ou un script peut désormais le faire
aussi. L'interpréteur et la partie du langage qu'il exécute sont ceux de la 0.1.1. Elle a été
développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) et n'a tourné ni sur un
Mac ni sous Windows.

### Onze opérations

| Opération | Ce qu'une personne fait à la main à la place |
| --- | --- |
| `about` | lire les premières lignes que le serveur affiche |
| `pages` | regarder dans le dossier |
| `describe` | ouvrir la page et lire le diagnostic, ou lire la signature de `run` |
| `run` | ouvrir l'adresse d'une page avec des valeurs dans la chaîne de requête |
| `get` | ouvrir n'importe quelle adresse |
| `evaluate` | enregistrer un fichier, l'ouvrir et le supprimer ensuite |
| `read` | ouvrir un fichier dans l'éditeur |
| `write` | enregistrer un fichier dans l'éditeur, ou copier une image dans le dossier |
| `move` | renommer ou déplacer un fichier |
| `remove` | supprimer un fichier ou un dossier vide |
| `log` | lire le terminal dans lequel le serveur tourne |

- **Une seule implémentation, trois voies d'accès.** L'API HTTP, MCP sur l'entrée standard et MCP sur
  HTTP appellent la même fonction pour chaque opération, et une page est exécutée par la fonction qui
  répond à la requête d'un navigateur. Un test fait les mêmes appels par les trois voies et compare
  les résultats.
- **Une page qui échoue est un résultat.** `run`, `get` et `evaluate` renvoient le statut qu'un
  navigateur reçoit, avec le diagnostic ou le message de la panique dans le corps. Seul ce que
  l'interface elle-même refuse est une erreur, de l'un des cinq types suivants : `invalid`,
  `unauthorized`, `denied`, `missing` et `failed`.
- **`describe` dit ce qu'une page attend.** L'opération prépare la page comme le ferait une requête
  et renvoie les paramètres de `run` avec leurs types Rust et une valeur d'exemple pour chacun, ce
  que `run` renvoie, les fichiers à partir desquels la page a été construite, et le diagnostic du
  compilateur quand elle ne compile pas.
- **`evaluate` exécute une source qui n'est pas sur le disque.** Le texte est analysé par un
  processus d'analyse comme une page, ses modules sont lus dans le dossier servi, et rien n'en est
  conservé.
- **`read` et `write` transportent n'importe quel fichier.** Le texte voyage sous forme de texte. Un
  fichier qui n'est pas du texte brut voyage en base64, et `encoding` dit de laquelle des deux formes
  il s'agit.
- **`log` renvoie ce que montre le terminal.** Le serveur conserve désormais les 2,000 dernières
  lignes de son journal, 512 KiB de texte au plus, dans un tampon circulaire alloué une seule fois
  au démarrage du serveur. Un appelant qui transmet le numéro de la dernière ligne qu'il a vue ne
  reçoit que ce qui est venu après. Une ligne de plus de 1,024 octets est coupée et se termine par
  sa longueur totale, une page qui affiche beaucoup ne peut donc pas remplir la mémoire du serveur.
- **Les fichiers restent à l'intérieur du dossier servi.** Un chemin qui en sort, un nom qui commence
  par un point et un lien qui mène au-dehors sont refusés. `move` ne remplace rien, et `remove` prend
  un seul fichier ou un seul dossier vide, aucun appel ne détruit donc à lui seul plus d'un fichier.
  Quand un fichier est servi au lieu d'un dossier, seul ce fichier peut être lu et écrit.

### Le serveur MCP

- **`rusterpret mcp <folder>`** parle MCP sur l'entrée standard et la sortie standard, et c'est ainsi
  qu'un client lance un serveur local. Rien n'écoute sur un port. Le journal va sur la sortie
  d'erreur standard.
- **`rusterpret mcp <folder> --port <port>`** sert aussi le site à un navigateur, une personne
  regarde ainsi les pages qu'un assistant écrit. `about` renvoie l'adresse.
- **Outils.** Les onze opérations, chacune avec un schéma d'entrée et un schéma de sortie. Un
  résultat arrive sous forme de `structuredContent` et sous forme du même JSON dans un bloc de texte.
  Une opération refusée est un résultat avec `isError` et sans `structuredContent`, parce que le
  schéma de sortie décrit le résultat réussi et qu'un client vérifie par rapport à ce schéma.
- **Ressources.** Chaque fichier du dossier servi sous son adresse `file://`, et un modèle pour un
  fichier désigné par son chemin.
- **Prompts.** `new-page`, `fix-page` et `explain-page` guident un assistant à travers les outils. Un
  test vérifie que chaque outil et chaque membre d'un résultat qu'un prompt nomme existent.
- **Deux générations du protocole.** Une requête dont le `_meta` nomme la révision `2026-07-28`
  reçoit sa réponse sans poignée de main, avec `resultType`, des indications de mise en cache et
  l'identité du serveur. Toute autre requête reçoit la réponse qu'attendent les révisions avec
  `initialize` : `2025-11-25`, `2025-06-18`, `2025-03-26` et `2024-11-05`.
- **Sur HTTP**, le même serveur répond sous `/.rusterpret/mcp`, avec une réponse JSON pour chaque
  `POST` qui en demande une, et le statut 202 sans corps pour les autres. Les en-têtes
  `MCP-Protocol-Version`, `Mcp-Method` et `Mcp-Name` de la révision la plus récente doivent
  concorder avec le corps.
- **Absents :** les notifications, `subscriptions/listen` et `resources/subscribe`,
  l'échantillonnage, l'élicitation, la complétion et les tâches. Un client apprend qu'un fichier a
  changé quand il redemande.

### L'API HTTP

- **`--api` l'active.** Sans cette option, chaque adresse sous `/.rusterpret/` répond comme avant :
  par 404 pour `GET` et par 405 pour toute autre méthode.
- **Il faut un jeton.** `RUSTERPRET_TOKEN` le définit. Sans cette variable, Rusterpret lit à chaque
  démarrage 16 octets dans la source d'aléa du système et les affiche comme jeton.
- **`GET` ou `POST`.** Une opération qui ne modifie rien accepte une chaîne de requête ou un objet
  JSON. Une opération qui modifie des fichiers n'accepte que `POST`. `GET /.rusterpret/api` liste les
  opérations avec leurs schémas.
- **Les requêtes ont désormais un corps.** Le serveur lit un corps de 4 MiB au plus pour une adresse
  de l'interface, et seulement après que la requête a passé les vérifications du jeton, de l'hôte et
  de l'origine. Sans `--api`, aucun corps n'est lu, et une page n'accepte toujours que `GET`.
- **Ce qu'une réponse transporte est borné.** Un corps et le texte qu'une page a affiché sont coupés
  à 1,048,576 octets, `read` refuse un fichier plus long, et `write` accepte autant que `read`
  renvoie. Le serveur conserve une ligne de son journal jusqu'à 1,024 octets.

### Qui peut atteindre l'interface

Le serveur n'écoute que sur `127.0.0.1`, comme avant. Une page web ouverte dans un navigateur sur le
même ordinateur peut envoyer des requêtes à cette adresse, l'interface sur HTTP ne répond donc qu'à
une requête qui porte le jeton, s'adresse à `127.0.0.1` ou à `localhost` avec le port du serveur, et
ne nomme aucune autre origine. La comparaison du jeton ne s'arrête pas au premier octet qui diffère.
MCP sur l'entrée standard n'a besoin de rien de tout cela : seul le processus qui a lancé Rusterpret
détient son entrée.

### Une page ne lit rien hors du dossier tant que l'interface est active

Du code source Rust peut faire entrer d'autres fichiers et l'environnement pendant sa compilation,
avec `include_str!`, `include_bytes!`, `#[path]` et `option_env!`. Un programme qui écrit des pages
par l'interface aurait pu lire ainsi n'importe quel fichier de l'utilisateur, ainsi que les variables
de l'environnement du serveur, dont le jeton. Tant que l'interface est active, avec `--api` ou avec
`rusterpret mcp` :

- **L'analyse ne lit que ce que l'interface peut lire :** les fichiers à l'intérieur du dossier servi
  dont le nom ne commence pas par un point, et, quand un seul fichier est servi, ce fichier seul.
  Tout autre fichier, même derrière un lien à l'intérieur du dossier, est refusé avec une raison, et
  le compilateur signale qu'il n'a pas pu le lire. Un chemin est d'abord ramené à sa forme simple,
  `..` ne peut donc pas servir à demander si un dossier existe ailleurs. Les sources de la
  bibliothèque standard restent lisibles, parce que les diagnostics les citent.
- **Les processus d'analyse démarrent avec un environnement vide.**
- **Sans l'interface, rien ne change.** `rusterpret serve` sans `--api` compile les pages comme
  avant.
- **Test.** Un test demande un fichier hors du dossier de six façons et un fichier caché de cinq, par
  l'API, par une page écrite par l'API et par MCP, avec un dossier et avec un seul fichier, et
  vérifie que le contenu n'apparaît jamais. Il vérifie aussi que la même page répond avec le contenu
  quand l'interface est désactivée.

### JSON, écrit à la main

Rusterpret n'a aucune dépendance, il lit et écrit donc le JSON lui-même. Le lecteur est strict : il
refuse un nom qui apparaît deux fois dans un objet, la moitié d'une paire de substitution, un nombre
que JSON n'autorise pas et plus de 64 niveaux d'imbrication. Un nombre est conservé sous la forme du
texte avec lequel il a été écrit et ne devient jamais un flottant, la valeur destinée au paramètre
d'une page arrive donc telle que l'appelant l'a écrite.

### Tests

- **Dix nouveaux tests,** 56 en tout : les opérations par l'API, l'interface fermée (option, jeton,
  `Host`, `Origin`, méthode, type de média, un corps qui n'est pas lu), le déplacement et la
  suppression, MCP sur l'entrée standard dans les deux générations, MCP sur HTTP comparé à l'entrée
  standard et à l'API, chaque résultat par rapport au schéma de sortie que son outil annonce, les
  prompts, `mcp` avec un port, les fichiers et les variables qu'une page demande à sa compilation, et
  la liste des pages avec des liens en cercle, des noms qui ne répondent nulle part et des pages dont
  le fichier a disparu.
- **Les résultats sont vérifiés par rapport aux schémas par un second lecteur.** Le test a son propre
  lecteur JSON et sa propre vérification de schéma, ce n'est donc pas le lecteur du programme qui
  juge la sortie du programme.
- **Deux cibles de fuzzing de plus.** `json` : ce que le lecteur JSON lit est écrit puis relu et
  donne la même valeur, et base64 et l'encodage-pourcent rendent ce qui y a été mis. `message` : des
  messages MCP entiers et des requêtes entières à l'interface HTTP s'exécutent sur un site dans le
  dossier temporaire, où la lecture, l'écriture, le déplacement et la suppression sont réellement
  effectués. Après chaque entrée, les fichiers hors du site et les fichiers cachés qu'il contient
  doivent être ce qu'ils étaient, et chaque réponse doit être une ligne de JSON valide.
- **Le client officiel.** `tests/reference/check.mjs` pilote le serveur avec le SDK TypeScript pour
  MCP, version 1.32.2, sur les deux transports : 32 vérifications chacun. Ce client vérifie chaque
  résultat par rapport au schéma de sortie de l'outil avec son propre validateur. Le SDK ne fait pas
  partie du dépôt, `testctl.py` exécute donc ce domaine là où il est installé et le signale comme
  omis ailleurs.

### Une relecture indépendante avant la publication

Avant la publication de la 0.1.2, un second relecteur, qui n'avait pas écrit le code, l'a lu et a
attaqué le programme compilé : en tant que page web dans le navigateur, en tant que client sans le
jeton, et en tant que client qui l'a. Les contrôles d'accès ont tenu. Quatorze points ont été
trouvés. Tous sont corrigés, et chacun a un test :

| Trouvé | Corrigé |
| --- | --- |
| Par `evaluate`, `include_str!(".env")` renvoyait un fichier caché du dossier, et, avec un seul fichier servi, chaque fichier du dossier qui l'entoure | l'analyse ne lit que ce que `read` renvoie |
| `pages` et la liste des ressources ne se terminaient pas quand des liens du dossier formaient un cercle | un dossier qui est un lien est listé, et l'on n'y entre pas |
| Le serveur gardait pour toujours le programme préparé de chaque page, même des pages supprimées | un programme préparé est abandonné quand son fichier a disparu. `about` dit combien sont gardés |
| Un nom qui commence par `@` faisait lire au compilateur un fichier d'arguments | un tel nom parvient au compilateur sous la forme `./@…` |
| `describe` et `pages` nommaient des fichiers sous une forme que `read` refuse : des chemins absolus, le nom donné sur la ligne de commande, un nom sans son dossier | ils nomment les fichiers sous la forme que `read` accepte |
| La réponse à un corps trop grand n'arrivait pas quand le client envoyait réellement le corps | le serveur lit jusqu'à 8 MiB de ce qu'il n'utilise pas avant de fermer, et répond à `Expect: 100-continue` |
| `..` derrière un dossier hors du site révélait si ce dossier existe | un chemin est ramené à sa forme simple avant que le système de fichiers soit interrogé |
| Un lien du dossier vers un fichier caché ouvrait ce fichier à `read` et à `write` | le nom vers lequel mène un lien est vérifié comme le nom qui a été demandé |
| L'analyse gardait quatre variables de l'environnement | elle n'en garde aucune |
| Un corps coupé à 1,048,576 octets au milieu d'un caractère arrivait en base64 | la coupe se fait au caractère précédent |
| `read` renvoyait un mégaoctet d'octets nuls sous la forme de six mégaoctets de texte, que `write` refusait | un texte avec de tels caractères de contrôle arrive en base64 |
| `pages` nommait des adresses qui ne répondent pas, pour `UP.RS` et pour un programme à côté d'un fichier du même nom | chaque adresse est demandée au même code qui répond à une requête. Un fichier auquel ce code n'en donne pas n'en a aucune |
| La révision `2025-03-26` était proposée, et ses tableaux de messages étaient refusés | les tableaux reçoivent une réponse |
| Une valeur d'en-tête contenant une tabulation était écartée sans un mot | une tabulation fait partie d'une valeur |

La cible de fuzzing `message` a ensuite trouvé une erreur de plus, dans sa propre vérification : elle
attendait une seule réponse là où un tableau de messages reçoit un tableau de réponses. L'entrée est
conservée comme graine et comme cas des tests.

Le programme corrigé est retourné chez le relecteur, qui a confirmé les quatorze corrections et
trouvé huit points plus petits, la plupart dans les corrections elles-mêmes :

- **Un tableau de messages pouvait demander une réponse de n'importe quelle taille.** Un tableau
  transporte désormais 16 messages au plus.
- **Un fichier refusé restait refusé.** Une page qui avait demandé un fichier qu'elle n'a pas le
  droit de lire gardait son diagnostic quand le fichier devenait lisible. Une telle page est
  désormais préparée de nouveau à chaque requête.
- **Un diagnostic trompeur.** Avec un seul fichier servi, `mod helper;` recevait pour réponse le
  conseil de créer un fichier qui existe. Le diagnostic se termine désormais par les fichiers qui
  n'ont pas été lus.
- **`pages` ne nommait aucune adresse pour un fichier dont le nom complet répond,** pour `twin.html`
  à côté d'un fichier `twin`. L'opération essaie désormais l'adresse courte, puis l'adresse complète.
- **Un message de la révision `2026-07-28` dans un tableau échappait à la comparaison avec les
  en-têtes.** Cette révision n'a pas de tableaux, un tel message y est donc refusé.
- **`move` pouvait faire en sorte qu'un lien mène au-dehors,** et plus rien ne pouvait y toucher
  ensuite. `move` ne déplace plus aucun lien, et `remove` supprime le lien lui-même, où qu'il mène.
- **L'analyse pouvait lire chaque fichier de la toolchain,** et pas seulement les sources de la
  bibliothèque standard. Ce sont désormais ces sources seules.
- **Ce qu'une page affiche sans saut de ligne final est perdu.** C'est plus ancien que l'interface et
  ce n'est pas corrigé dans la 0.1.2. C'est listé parmi les limites connues.

Une troisième passe a confirmé ces corrections et trouvé deux choses de plus. La ligne qui nomme les
fichiers qui n'ont pas été montrés au compilateur apparaissait aussi pour un nom de fichier mal
saisi, parce que le compilateur regarde un dossier plus haut pour faire une suggestion : la ligne
dit désormais ce qui s'est passé, et non pourquoi la page échoue. Et une notification de la révision
`2026-07-28` dans un tableau recevait une réponse, ce qu'une notification ne reçoit jamais.

### Mesuré

Tous les chiffres ont été mesurés sur la machine de test Linux pendant qu'elle était au repos, avec
`measure.py`, en alternance avec `rusterpret` 0.1.1 tel qu'installé depuis crates.io, trois
exécutions chacun, après le même démarrage de la machine que les chiffres de la 0.1.1. Les autres
processus ont utilisé 0.02 à 0.06 processeur pendant les exécutions. Les chiffres sont dans
[`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **Une requête prend autant de temps que dans la 0.1.1.** La première requête d'un serveur
  fraîchement démarré prend 33.7 à 34.4 ms contre 33.5 à 34.1 ms, une requête après une modification
  9.4 à 9.9 ms pour une page de 7 lignes et 40.2 à 41.1 ms pour un programme de 196 lignes.
- **`fib(27)` est ressorti plus lent de 1 à 3 pour cent,** 33.73 à 33.85 ms contre 32.91 à 33.40 ms,
  et la page avec un module de 0.1 à 0.7 ms. L'interpréteur a le même code source, et la cause n'a
  pas été isolée. Une première série, avec un autre build de la 0.1.2, ne l'avait pas montré pour
  `fib(27)`.
- **Un appel par l'interface coûte à peine plus que la requête d'un navigateur :** 0.02 à 0.08 ms de
  plus par l'API HTTP, 0.05 à 0.11 ms de plus par MCP sur HTTP. MCP sur l'entrée standard est la
  voie la plus rapide, avec 0.08 à 0.10 ms pour une petite page, parce qu'aucune connexion n'est
  ouverte.
- **Une modification par l'interface coûte à peu près ce qu'elle coûte à la main.** `write` et `run`
  prennent ensemble 9.3 à 10.7 ms pour une petite page et 41.3 à 42.3 ms pour 196 lignes.
  Enregistrer le fichier puis demander la page à la manière d'un navigateur prend 10.2 ms et 41.0 à
  41.2 ms.
- **La mémoire en est au même point,** après que la première série avait montré un serveur de 75 à
  80 MiB avec quatre clients (voir les erreurs ci-dessous). Dans la forme publiée, le serveur y
  occupe 45 à 56 MiB, contre 46 à 54 MiB dans la 0.1.1, et tous les processus ensemble 574 à
  653 MiB contre 592 à 644 MiB.
- **Le programme est 30 pour cent plus gros :** 1,213,016 octets au lieu de 934,160, compilé en
  5.6 secondes au lieu de 3.9. Le premier démarrage prépare la bibliothèque standard en 14.13 à
  14.63 s, comme avant.

### Vérification de la 0.1.2

- 56 tests dans `tests/acceptance.rs`, tous sous Linux. 55 d'entre eux lancent le vrai programme et
  lui parlent en HTTP ou par son entrée standard, un maintient en phase les six langues et
  l'installeur et refuse un espace réservé resté dans un document. Les comparaisons avec le Rust
  natif sont celles de la 0.1.0.
- Nouveaux tests par rapport à la 0.1.1 : les dix tests de l'interface listés plus haut. Là où un
  test de l'interface exécute une page, il compare la réponse avec le même fichier compilé
  nativement, comme le font les tests des pages.
- `uv run --no-project testctl.py full` a réussi sur l'état final, sur une copie isolée, avec
  `RUSTERPRET_REFERENCE` défini. Exécuté : formatage et lint du programme et du paquet de fuzzing,
  les 56 tests, la vérification avec le client TypeScript officiel (32 vérifications sur chaque
  transport), l'exécution aléatoire approfondie avec une nouvelle graine (chaque cas du catalogue
  d'arithmétique, chacun des 70 fichiers du compilateur, et 20,000 tours chacun pour les autres
  comparaisons et pour les requêtes aléatoires, rien trouvé dans ce budget), trois minutes de
  fuzzing pour chacune des trois cibles (rien trouvé dans ce budget) et `cargo package`. Repris
  d'une exécution antérieure : rien. Omis : Miri et Loom, parce que le script n'a trouvé ni
  `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`. Incomplet : rien. Aucune planification n'est
  en place, et l'exécution le dit.
- La relecture décrite plus haut : trois passes par un relecteur qui n'avait pas écrit le code, avec
  le programme compilé. Après la troisième passe, le programme a changé en deux endroits, la
  formulation d'une ligne d'un diagnostic et la réponse à une notification dans un tableau, et les
  deux ont un test.
- Les mesures ont été exécutées avec `measure.py` sur le code qui est publié : le benchmark trois
  fois sur la 0.1.1 installée et trois fois sur la 0.1.2, en alternance, trois exécutions de la
  mesure `endurance`, le premier démarrage trois fois par version, la première requête après une
  pause avec 15 démarrages par ligne, et trois exécutions de la phase `interface`. Chaque chiffre
  que les documents citent pour la 0.1.2 vient de ces exécutions, sauf les chiffres qu'ils
  présentent comme ceux de la première série et de la courte exécution de la phase `long` qui a
  comparé la mémoire du serveur.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail. Une ligne n'a pas été
  répétée : l'ouverture d'une page dans un navigateur. Le navigateur de cette machine n'a pas le droit
  d'ouvrir des adresses locales.
- Non exécuté : quoi que ce soit sous macOS, quoi que ce soit sous Windows, un produit d'assistant
  connecté au serveur MCP, un client de la révision `2026-07-28` écrit par quelqu'un d'autre, les
  phases `written` et `pages` de `measure.py` et sa phase `long` sur plus de 8,000 préparations,
  une mesure de plusieurs heures, plus de quatre clients à la fois.

### Publication de la 0.1.2

Publié le 2026-11-29 : le commit `1236962` avec l'étiquette `v0.1.2` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.2 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.2 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 7.4 secondes, la compilation 6.0 secondes. Le premier démarrage de la commande installée a préparé la bibliothèque standard en 15.5 secondes, alors que d'autres travaux tournaient sur la machine. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 1,213,952 octets, un peu plus que le build dans le checkout, parce que les chemins qui y sont compilés sont plus longs.
- L'interface de la commande installée : lancée sous la forme `rusterpret mcp` sur une copie de `examples/site`, elle a répondu au client TypeScript officiel pour MCP avec onze outils, trois prompts et les fichiers du dossier, et `run` a renvoyé `42` pour `/double` avec `x=21`. Une fois la commande lancée avec `--port`, l'outil `about` a nommé l'adresse, et `curl` y a obtenu `42` pendant que le client était connecté.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.1, l'a remplacé par la 0.1.2 en 6.3 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard, en 14.9 secondes. Le dossier de la 0.1.1 est resté dans le dossier de cache à côté du nouveau, avec 101 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.2. 27 secondes au total, 6.1 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt a passé `cargo test` avec 56 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. La même vérification sur un Mac n'est pas possible actuellement : il n'y a pas de Mac pour ce projet.

### Pas encore pris en charge dans la 0.1.2

Tout ce qui est listé pour la 0.1.1 reste valable. La 0.1.2 n'ajoute rien au langage. Pour
l'interface :

- **Ce qu'une page affiche sans saut de ligne final est perdu,** sauf si la page vide le tampon de sa
  sortie standard. La relecture de l'interface l'a trouvé, et cela vaut aussi pour le journal du
  serveur.
- **Aucun assistant n'a été connecté.** Le serveur MCP a été vérifié par ses propres tests et par le
  client TypeScript officiel, qui parle la révision `2025-11-25`. Aucun produit d'assistant n'a été
  essayé, et aucun client tiers qui parle `2026-07-28` n'était disponible.
- **Pas de notifications.** Le serveur ne dit à aucun client qu'un fichier a changé.
- **Une page n'accepte que `GET`,** l'interface n'a donc aucun moyen d'envoyer un corps à une page.
- **Les longues listes sont coupées.** `pages` et les ressources listent au plus 5,000 fichiers et
  disent quand il y en a davantage. Il n'y a aucun moyen de demander le reste.

### Erreurs de la 0.1.2 et leurs enseignements

- **Un journal qui retenait la mémoire des threads de requête.** La première forme du journal
  conservait chaque ligne comme une petite allocation à part, faite dans le thread qui répondait à
  la requête. Ces allocations vivent longtemps, et elles se trouvaient entre les grandes
  allocations brèves du même thread, l'allocateur ne pouvait donc rien rendre de cette mémoire.
  Avec quatre clients, le serveur occupait 75 à 80 MiB au lieu de 46 à 54 MiB, soit 21 à 34 MiB de
  plus. La mesure `endurance` l'a montré, une exécution sans les lignes conservées a confirmé la
  cause, et le journal est désormais un tampon circulaire alloué une seule fois. La règle de la
  0.1.1 a tenu : ce qu'une version dégrade est examiné avant sa publication. Règle ajoutée : ce qui
  vit longtemps n'est pas alloué morceau par morceau sur le chemin d'une requête.
- **Trois exécutions dans un seul fichier.** La phase de `measure.py` pour l'interface a été essayée
  avec une exécution, puis portée à trois. Une variable de boucle portait le nom de la variable qui
  désignait le fichier de résultats, chaque exécution a donc été écrite dans le même fichier et deux
  sur trois ont été perdues. La phase a été exécutée de nouveau. Règle : un script de mesure tourne
  une fois dans sa forme finale avant qu'on lui consacre le créneau où la machine est au repos.
- **Une frontière écrite et testée par la même personne.** La règle selon laquelle une page ne lit
  rien hors du dossier a été écrite avec un test qui demandait un fichier au-dehors de six façons, et
  les six ont été refusées. Un fichier caché à l'intérieur du dossier n'en faisait pas partie, alors
  que l'opération `read` refuse exactement cela. Le relecteur a demandé `.env` en premier. Règle : un
  code qui reçoit ses entrées d'un programme est attaqué par quelqu'un qui ne l'a pas écrit, avant
  d'être publié, et une frontière est testée contre tout ce que la frontière voisine refuse.
- **Un code de statut que le client ne pouvait pas lire.** La première version répondait à chaque
  erreur JSON-RPC sur HTTP par le statut 400. Le client officiel ne lit une erreur que dans une
  réponse de statut 200, et il signalait une connexion rompue au lieu de « unknown tool ». Les tests
  du projet avaient réussi, parce qu'ils attendaient ce que le programme faisait. Règle : un
  protocole est vérifié avec une implémentation écrite par quelqu'un d'autre avant d'être publié.
- **Une vérification qui comparait l'ordre des noms.** La vérification des capacités comparait deux
  objets JSON en tant que texte et échouait alors que les deux contenaient les mêmes membres. Règle :
  une vérification compare ce que le protocole définit, et l'ordre des membres d'un objet n'en fait
  pas partie.
- **Un schéma de sortie change ce qu'une erreur peut transporter.** Avec les schémas, une opération
  refusée ne pouvait plus renvoyer sa raison sous forme de `structuredContent` : le client vérifie ce
  membre par rapport au schéma du résultat réussi et aurait rejeté chaque refus. Cela a été trouvé en
  lisant les sources du client avant l'écriture des schémas, et non par un test en échec.

## 0.1.1 (2026-11-29)

La 0.1.1 durcit la 0.1.0 et exécute la même partie du langage. Elle annule le seul ralentissement
apporté par la 0.1.0, celui de la première requête d'un serveur fraîchement démarré, elle fait entrer
les scripts des mesures dans le dépôt, et elle corrige une indication de l'installeur. Elle a été
développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) et n'a tourné ni sur un
Mac ni sous Windows.

### La première requête n'attend plus les fonctions de bibliothèque d'une panique

Depuis la 0.1.0, chaque processus d'analyse traduit à son démarrage les fonctions de bibliothèque
d'une panique, environ 900, pour que chaque page puisse partir d'elles. Cela prenait environ 80 ms,
et une requête qui arrivait au moment où le serveur avait ouvert son port devait l'attendre : 112 à
116 ms au lieu des 34 à 35 ms de la 0.0.3, dans la mesure de la 0.1.0.

Un processus d'analyse écrit désormais ces fonctions traduites dans le dossier de cache, à côté de la
bibliothèque standard préparée, et le processus d'analyse suivant les lit au lieu de les traduire.

- **Le fichier appartient à un programme et à une bibliothèque.** Son nom contient un hachage du
  programme `rusterpret` qui l'a écrit, et il se trouve dans le dossier de la bibliothèque à partir
  de laquelle il a été traduit. Un autre build du programme ne le lit pas.
- **Un fichier endommagé ne coûte que du temps.** Le fichier se termine par un hachage de son
  contenu. Un fichier dont le hachage ne correspond pas est ignoré, les fonctions sont traduites
  comme avant, et le fichier est remplacé. Il est d'abord écrit sous un autre nom puis renommé, aucun
  processus ne lit donc un fichier à moitié écrit.
- **Les trois fichiers les plus récents sont conservés,** les builds qui se succèdent pendant le
  développement ne remplissent donc pas le dossier.
- **Ce que cela coûte.** La traduction au démarrage était aussi le premier travail du compilateur
  dans ce processus. Sans elle, la première préparation d'un processus d'analyse prend 25.9 à 26.7 ms
  au lieu de 22.1 à 24.4 ms quand la requête arrive 0.2 seconde ou plus après le démarrage. Seule
  cette préparation-là est concernée.
- **Test.** Un test lance un serveur sur son propre dossier de cache et vérifie que le fichier
  apparaît, qu'un second serveur le lit et ne l'écrit pas de nouveau, et qu'un fichier endommagé et
  un fichier dont un octet a été changé sont remplacés. La page du test intercepte des paniques, les
  fonctions qui ont été lues sont donc celles qui s'exécutent.

### Les mesures sont dans le dépôt

Les chiffres de la 0.1.0 ont été mesurés avec des scripts qui se trouvaient hors du dépôt.
`measure.py` les réunit : il exécute le benchmark en alternance avec un programme plus ancien, fixe
l'état du cache de pages avant chaque exécution, additionne ce qu'utilisent les autres processus de
la machine, et mesure le premier démarrage, la première requête après une pause, la mémoire avec de
nombreuses pages et au fil de 100,000 préparations. Sa dernière phase affiche la valeur la plus basse
et la plus haute des exécutions, c'est-à-dire les lignes des tableaux de
[`BENCHMARKS.md`](BENCHMARKS.md). `CONTRIBUTING.md` décrit chaque phase avec sa durée. Les chiffres
de la 0.1.1 ont été mesurés avec `measure.py` lui-même.

### L'installeur nomme le bon dossier

Lancé avec `--root <folder>`, l'installeur se terminait par l'indication d'ajouter `~/.cargo/bin` au
PATH, alors que la commande avait été placée dans `<folder>/bin`. La vérification de l'installation
de la 0.1.0 l'a constaté. L'indication nomme désormais le dossier demandé.

### Mesuré

Tous les chiffres ont été mesurés sur la machine de test Linux pendant qu'elle était au repos, avec
`measure.py`, en alternance avec `rusterpret` 0.1.0 tel qu'installé depuis crates.io, trois
exécutions chacun, après le même démarrage de la machine que les chiffres de la 0.1.0. Les autres
processus ont utilisé 0.03 à 0.08 processeur pendant les exécutions. Les chiffres sont dans
[`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode.

- **La première requête d'un serveur fraîchement démarré prend 33.5 à 33.8 ms au lieu de 114.5 à
  115.5 ms.** C'est de nouveau le temps de la 0.0.3, qui était de 34.3 à 35.1 ms.
- **Une requête qui arrive 0.2 seconde ou plus après le démarrage prend 25.9 à 26.7 ms au lieu de
  22.1 à 24.4 ms,** parce qu'elle est désormais le premier travail du compilateur dans le processus
  d'analyse.
- **Un processus d'analyse neuf a besoin de 86 à 94 ms pour sa première préparation d'un programme
  de 196 lignes au lieu de 156 à 158 ms,** et il occupe jusque-là 30 MiB au lieu de 123 à 124 MiB.
- **Une requête après une modification prend autant de temps que dans la 0.1.0 :** 9.8 à 9.9 ms pour
  une page de 7 lignes, 40.8 à 41.3 ms pour un programme de 196 lignes et 28.7 à 29.1 ms pour une
  page avec un module.
- **L'interprétation a le même code source, et deux programmes sont ressortis plus lents.**
  `fib(27)` prend 33.3 à 33.5 ms, comme dans la 0.1.0. `integers.rs` et `math.rs`, les deux
  programmes de test qui calculent le plus, se situent 0.3 à 2.7 pour cent au-dessus de la 0.1.0
  dans deux exécutions sur trois et 8.7 à 11.8 pour cent dans la troisième. La 0.1.0 installée et le
  build de la 0.1.1 dans la copie de travail sont des builds différents, et le build de la 0.1.0
  dans la copie de travail s'était trouvé aussi loin au-dessus de son build installé que le sont les
  deux exécutions ordinaires. L'unique exécution lente de chaque programme n'est pas expliquée.
- **Sur une machine chargée,** avec chacun des 32 processeurs maintenu occupé, une préparation du
  programme de 196 lignes prend 113 à 116 ms au lieu de 41 à 42 ms, et la plus lente de 4,500 a pris
  160 ms.
- **Avec quatre clients, la mémoire en est au même point :** le serveur et ses quatre processus
  d'analyse occupaient ensemble 592 à 644 MiB au fil de 20,004 préparations, contre 587 à 658 MiB
  dans la 0.1.0. Avec un seul client, le processus d'analyse avait 121 à 142 MiB au lieu de 126.3 à
  126.5 MiB. Il ne grossit pas, et pourquoi sa taille bouge désormais n'a pas été recherché.
- **Le premier démarrage prépare la bibliothèque standard en 14.15 à 14.62 s,** comme avant. Le
  binaire occupe 934,160 octets au lieu de 902,376, et le fichier dans le dossier de cache
  716,455 octets.

### Vérification de la 0.1.1

- 46 tests dans `tests/acceptance.rs`, tous sous Linux. 45 d'entre eux s'exécutent sur le vrai serveur,
  en vrai HTTP, un maintient en phase les six langues et l'installeur et refuse un espace réservé
  resté dans un document. Le nouveau test est celui du fichier dans le dossier de cache. Les
  comparaisons avec le Rust natif sont celles de la 0.1.0.
- `uv run --no-project testctl.py full` a réussi sur l'état final, sur une copie isolée. Exécuté :
  formatage et lint du programme et du paquet de fuzzing, les 46 tests, l'exécution aléatoire
  approfondie avec une nouvelle graine (chaque cas du catalogue d'arithmétique, chacun des
  70 fichiers du compilateur, et 20,000 tours chacun pour les autres comparaisons et pour les
  requêtes aléatoires, rien trouvé dans ce budget), trois minutes de fuzzing de l'analyseur HTTP
  (rien trouvé dans ce budget) et `cargo package`. Repris d'une exécution antérieure : rien. Omis :
  Miri et Loom, parce que le script n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans
  `src/`. Incomplet : rien. Aucune planification n'est en place, et l'exécution le dit.
- Les mesures ont été exécutées avec `measure.py` sur le code qui est publié : le benchmark trois
  fois sur la 0.1.0 installée et trois fois sur la 0.1.1, en alternance, trois autres exécutions avec
  une bibliothèque fraîchement écrite, trois exécutions de la mesure `endurance`, le premier
  démarrage trois fois par version, et la première requête après une pause avec 15 démarrages par
  ligne. Chaque chiffre que les documents citent pour la 0.1.1 vient de ces exécutions. Une première
  série avait été mesurée avant que le fichier reçoive le hachage de son contenu. Elle n'est pas
  citée.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail. Une ligne n'a pas été
  répétée : l'ouverture d'une page dans un navigateur. Le navigateur de cette machine n'a pas le droit
  d'ouvrir des adresses locales.
- Non exécuté : quoi que ce soit sous macOS, quoi que ce soit sous Windows, les phases `pages` et
  `long` de `measure.py` (la mémoire avec 24 pages et au fil de 100,000 préparations, mesurée pour la
  dernière fois pour la 0.1.0), une mesure de plusieurs heures, plus de quatre clients à la fois, et
  le fuzzing d'autre chose que l'analyseur HTTP.

### Publication de la 0.1.1

Publié le 2026-11-29 : le commit `dc3f250` avec l'étiquette `v0.1.1` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.1 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.1 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 5.2 secondes, la compilation 4.4 secondes. Avec `--root`, l'installeur se termine désormais par le dossier où la commande a été placée. Le premier démarrage de la commande installée a préparé la bibliothèque standard en 14.8 secondes, alors que d'autres travaux tournaient sur la machine. Avant la publication, il avait pris 14.15 à 14.62 secondes dans les trois démarrages mesurés et 14.71 secondes avec le crate empaqueté, et le README donne les deux en une seule plage. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 934,376 octets, un peu plus que le build dans le checkout, parce que les chemins qui y sont compilés sont plus longs. Après le premier démarrage, le dossier de cache contenait la bibliothèque préparée et le fichier des fonctions de bibliothèque traduites.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.1.0, l'a remplacé par la 0.1.1 en 4.8 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard, en 14.8 secondes. Le dossier de la 0.1.0 est resté dans le dossier de cache à côté du nouveau, avec 100 MB et 101 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.1. 27 secondes au total, 4.4 secondes pour la compilation. L'installeur de rustup a de nouveau signalé que le répertoire personnel n'était pas celui de l'utilisateur, et a continué. Sans `--root`, l'installeur se termine par l'indication d'ajouter `~/.cargo/bin` au PATH, et c'est bien là que la commande a été placée. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt a passé `cargo test` avec 46 tests.

À part le stock où cargo conserve lui-même les crates qu'il télécharge, rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. La même vérification sur un Mac n'est pas possible actuellement : il n'y a pas de Mac pour ce projet.

### Pas encore pris en charge dans la 0.1.1

Tout ce qui est listé pour la 0.1.0 reste valable. La 0.1.1 n'ajoute rien au langage.

### Erreurs de la 0.1.1 et leurs enseignements

- **Des chiffres issus de scripts que personne d'autre n'a.** Les mesures de la 0.1.0 venaient de
  scripts placés dans un dossier temporaire, et le document de travail décrivait en mots ce qu'ils
  faisaient. Ce document dit aussi que rien du projet n'est conservé hors du dépôt. Règle : un script
  qui produit un chiffre publié est commité avant que le chiffre soit publié.
- **Ralenti en connaissance de cause, et pas corrigé avant la publication.** La 0.1.0 a été publiée
  avec une première requête trois fois plus lente que dans la 0.0.3. Le journal des modifications le
  disait, et les travaux ouverts nommaient la solution. Cette solution a pris une heure, quelques
  heures après la publication. Règle : avant qu'une version soit publiée, tout ce qu'elle ralentit
  est examiné une fois de plus, à la recherche d'une correction qui tienne dans la même version.
- **Un numéro de version que le propriétaire n'attendait pas.** La 0.1.0 a suivi la 0.0.3, parce que
  la règle en vigueur laissait le développeur donner un nouveau numéro mineur quand un jalon de la
  feuille de route était atteint. Le propriétaire attendait la 0.0.4 et a jugé ce saut erroné. Un
  numéro publié ne peut pas être repris, la 0.1.0 reste donc. Règle : chaque publication prend le
  numéro de correctif suivant, sans trou, et un nouveau numéro mineur demande l'accord du
  propriétaire, en toutes lettres.

## 0.1.0 (2026-11-29)

La 0.1.0 a été développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Elle n'a
tourné ni sur un Mac ni sous Windows.

La 0.1.0 est la première version avec un numéro mineur. La feuille de route donne un tel numéro quand
une série a réussi sa preuve, et c'est le cas de deux séries avec cette version : la base de la 0.0.x
est durcie, et l'arithmétique de la 0.1.x est prouvée face au Rust natif. Deux sessions y ont
travaillé en même temps, chacune sur sa propre branche : l'une sur le durcissement et sur la preuve,
l'autre sur le déroulement de la pile et sur une préparation plus rapide. Les branches ont été
réunies, et tout ce qui suit a été testé et mesuré sur le code réuni.

### L'arithmétique est prouvée

La série 0.1.x de la feuille de route demande un catalogue de valeurs limites par type et une
référence native avec les mêmes vérifications de dépassement de capacité.

- **Un catalogue de 25,456 cas.** `tests/programs/arithmetic.rs` contient les douze types entiers
  avec 28 groupes d'opérations sur 8 × 8 valeurs limites, la négation et la valeur absolue des types
  signés, les conversions depuis chaque type entier, `f32` et `f64` avec dix groupes sur 12 × 12
  valeurs limites dont NaN, les infinis et les deux zéros, ainsi que les caractères, les booléens,
  les affectations composées, les décalages de bits par d'autres types, `Wrapping`, `Saturating` et
  `NonZero`. Dans 2,952 des cas, le Rust natif panique, avec douze messages différents (le
  dépassement de capacité d'un opérateur, la division par zéro, `MIN / -1`, un décalage trop large,
  le logarithme de zéro), et là le message doit être le même. Aucun cas ne diffère.
- **Le catalogue trouve de vraies erreurs.** Une forme antérieure du catalogue, avec 24,624 cas, a
  aussi été exécutée sur la copie de travail de l'après-midi du 2026-11-28, avant les corrections de
  `f32` et des fonctions mathématiques que contient la 0.0.3. Elle y a signalé 1,218 écarts dans
  22 groupes, elle aurait donc trouvé ces erreurs elle aussi.
- **Les fichiers de test du compilateur lui-même.** `tests/suite/numbers-arithmetic` contient les
  70 fichiers Rust de `tests/ui/numbers-arithmetic` du compilateur au commit épinglé, inchangés. Un
  test compile chacun nativement avec les options de l'interpréteur (édition 2024, vérifications de
  dépassement de capacité et assertions de débogage activées), l'exécute, et demande à Rusterpret le
  même fichier auquel un point d'entrée est ajouté. Les deux doivent se terminer de la même façon :
  par un succès, par la même panique à la même ligne et à la même colonne, ou par un diagnostic.
  66 des 70 concordent. Les quatre autres sont listés dans le test avec ce que répond Rusterpret, à
  savoir le statut 501 pour chacun : deux lancent des threads, un utilise `f16` et `f128`, un utilise
  les intrinsèques fast-math. Aucun n'est un résultat faux.
- **Avec la 0.0.3, seuls 59 concordaient.** Six fichiers ont besoin de la crate `test` pour son
  `black_box`, et la bibliothèque standard préparée ne contenait pas cette crate. Elle la contient
  désormais. Un fichier a besoin de `catch_unwind`, qui fonctionne depuis cette version.
- **À quelle fréquence ils s'exécutent.** Le test habituel exécute un cas du catalogue sur 29 et un
  fichier sur sept. L'exécution approfondie, `random-deep` de `testctl.py`, les exécute tous.

Chaque version prépare sa propre bibliothèque standard à son premier démarrage, la 0.1.0 le fait donc
une fois après une mise à jour, comme le fait une nouvelle installation. Le dossier d'une version
plus ancienne reste dans le dossier de cache jusqu'à ce qu'il soit supprimé à la main.

Ce que dit le numéro 0.1.0 : l'arithmétique du langage stable sur le compilateur épinglé se comporte
comme le Rust natif partout où elle a été comparée, avec les mêmes vérifications de dépassement de
capacité, sous Linux sur x86_64. Ce qu'il laisse ouvert : rien n'a tourné sous macOS ni sous Windows,
`f16`, `f128` et les intrinsèques fast-math reçoivent un 501, et l'arithmétique à l'intérieur des
threads n'en fait pas partie, parce que les threads n'en font pas partie non plus.

### Une analyse qui ne se termine jamais est arrêtée

Jusqu'ici, une requête attendait son analyse aussi longtemps que l'analyse durait. Un processus
d'analyse bloqué retenait ses requêtes indéfiniment.

- **Une limite.** Une préparation peut durer 30 secondes, ou ce qu'indique
  `--analysis-limit <seconds>`, de 1 à 3600. Le temps compte à partir du moment où la requête demande
  un processus d'analyse, l'attente d'un processus libre en fait donc partie.
- **Passé la limite**, le processus d'analyse est tué et remplacé. La requête qui attendait et toutes
  celles qui attendaient avec elle reçoivent la même réponse : le statut 503 du type `compiler`, avec
  la limite et l'option qui la modifie. Le résultat n'est pas conservé, la requête suivante réessaie
  donc avec un nouveau processus d'analyse. Les pages préparées continuent de répondre pendant tout
  ce temps.
- **Sans `unsafe`.** L'échange avec le processus d'analyse s'exécute dans un thread à portée limitée,
  et le thread de la requête attend sur un canal avec un délai d'attente. Une mesure de la session
  qui l'a construit n'a trouvé aucun coût de ce thread dans une préparation. Elle est dans
  [`BENCHMARKS.md`](BENCHMARKS.md).
- **Pourquoi 30 secondes.** La préparation la plus lente mesurée a pris 1.04 seconde : la première
  d'un processus d'analyse neuf, alors que la bibliothèque préparée n'était pas dans le cache de
  pages. Avec tous les processeurs de la machine occupés, la préparation la plus lente d'un programme
  de 196 lignes a pris 158 ms. 30 secondes représentent plus de 28 fois la première et plus de
  180 fois la seconde, et moins que les 60 secondes après lesquelles les outils courants abandonnent
  une requête.
- **Tests.** Deux tests retiennent des analyses à la barrière. Dans le premier, des requêtes
  rejoignent l'analyse retenue d'une page pendant qu'une page préparée continue de répondre. Dans le
  second, cinq pages demandent quatre processus d'analyse, la cinquième attend donc d'abord un
  processus, et les cinq se terminent à la limite.

### Petits durcissements

- **Le port est ouvert avant que la bibliothèque standard soit préparée.** Au tout premier démarrage,
  le serveur préparait la bibliothèque standard pendant environ 15 secondes et n'essayait le port
  qu'ensuite, un port occupé n'était donc signalé qu'après ces 15 secondes. Un test lance le serveur
  avec un dossier de cache vide sur un port déjà pris. Le test échouait après 14.7 secondes avant le
  changement et réussit en 0.1 seconde.
- **Un serveur se termine avec le test qui l'a lancé.** Un test tué laissait derrière lui son serveur
  et les processus d'analyse. Quand `RUSTERPRET_TETHER` est définie, le serveur lit son entrée
  standard dans un thread et se termine quand l'entrée se ferme. Les tests lancent chaque serveur de
  cette façon. Sans la variable, une entrée fermée ne change rien, et un test le vérifie aussi.
- **La charge d'une mesure se termine avec son test.** La mesure `endurance` occupe chaque processeur
  avec un processus. Ces processus cherchent désormais leur parent à chaque tour. Un test tué en
  avait laissé 32 en marche.

### L'analyseur HTTP est soumis au fuzzing, et deux erreurs de la redirection sont corrigées

Le paquet `fuzz/` contient une cible de fuzzing pour libFuzzer qui inclut `src/main.rs`. Le type
`Fuzz`, qui n'existe que lorsque le programme est compilé pour le fuzzing, analyse la ligne de
requête, résout l'adresse sur un petit site avec des fichiers cachés, un fichier hors du dossier et
des liens qui en sortent, et construit la réponse. Une liste fixe dit quels fichiers peuvent être
choisis, la vérification ne répète donc pas la logique qu'elle vérifie. Une redirection doit rester
sur le serveur, et aucune ligne de l'en-tête ne peut contenir de caractère de contrôle. `cargo-fuzz`
n'est pas nécessaire : la cible est compilée avec cargo et les options de couverture du compilateur.
Le paquet de fuzzing ne fait pas partie de la crate publiée, qui n'a toujours aucune dépendance.

La première découverte est arrivée après environ 40,000 entrées. C'étaient les deux erreurs que le
journal des modifications de la 0.0.3 liste comme connues, toutes deux présentes depuis la 0.0.1 : un
saut de ligne dans l'adresse atteignait l'en-tête `Location` d'une redirection de dossier comme une
ligne d'en-tête à part entière, et `//blog` était redirigé vers `//blog/`, qu'un navigateur lit comme
le nom d'un hôte.

**Correctif.** L'analyseur refuse une ligne de requête avec un caractère de contrôle, avec une autre
version que `HTTP/1.0` et `HTTP/1.1` ou avec une méthode vide, et répond 400. Une redirection
commence par exactement une barre oblique. Chaque valeur d'en-tête perd ses caractères de contrôle en
un seul endroit, quelle que soit son origine.

**Tests.** Trois graines pour le fuzzer, huit lignes de requête qui doivent recevoir un 400, deux
redirections, et une page dont le nom de fichier contient un saut de ligne.

**Une seconde découverte était une erreur de la cible de fuzzing elle-même.** Dans une exécution de
`full` sur les documents terminés, après 37 millions d'entrées en tout, le fuzzer a demandé
`/sub/page.html`. Dans son site, un programme `page.rs` se trouve à côté de ce fichier. Le programme
répond sous `/sub/page`, et le fichier reste livré sous son propre nom. Il en est ainsi depuis la
0.0.1, et un test l'exige. La liste fixe de la cible de fuzzing ne le permettait pas, le fuzzer a
donc signalé un fichier qui ne doit pas être choisi. La liste a été corrigée, l'entrée est conservée
sous la forme de deux graines, telle que le fuzzer l'a écrite et comme requête complète, et le README
dit dans une phrase à part ce qu'il advient d'un tel fichier.

### Une panique déroule la pile

Jusqu'ici, une panique mettait fin à la requête aussitôt : les destructeurs ne s'exécutaient pas, et
`catch_unwind` exécutait sa fermeture mais ne pouvait rien intercepter. Désormais, une panique
déroule la pile comme en Rust natif.

- **Le traitement des paniques de la bibliothèque elle-même s'exécute.** L'interpréteur prend
  toujours le message dans le `PanicInfo` de la bibliothèque, pour la réponse d'une panique que rien
  n'intercepte. Puis il remet la panique au gestionnaire de la bibliothèque : le hook s'exécute
  (celui par défaut affiche le message, qui va dans le journal du serveur), et le runtime de panique
  lance le déroulement de la pile.
- **L'interpréteur effectue le déroulement.** Les blocs de nettoyage du MIR sont traduits comme tous
  les autres blocs. Chaque appel qui peut dérouler la pile revient à un point qui lui est propre, et
  une fonction garde une table qui associe ces points à leur nettoyage. Le déroulement quitte cadre
  après cadre jusqu'à ce que l'un d'eux ait une entrée, exécute son nettoyage et continue, jusqu'à ce
  que `catch_unwind` prenne la panique ou que la page soit quittée.
- **Ce qui fonctionne :** `catch_unwind`, `resume_unwind`, `panic_any`, les charges utiles de type
  `&str`, `String` et de tout autre type, les destructeurs dans l'ordre natif,
  `std::thread::panicking()` à l'intérieur d'un destructeur, `set_hook` et `take_hook`. Une panique
  dans un destructeur pendant le déroulement arrête brutalement la requête, comme elle arrête
  brutalement un programme natif.
- **Une panique que rien n'intercepte répond comme avant,** avec le statut 500 et le message, après
  l'exécution de ses destructeurs.
- **La boucle principale de l'interpréteur n'a pas changé.** Lancer, poursuivre et intercepter une
  panique sont des appels à l'hôte, pas de nouvelles sortes d'instruction, et la table des points
  d'atterrissage est en dehors des instructions. La 0.0.3 avait montré qu'une sorte d'instruction de
  plus coûte 10 pour cent.
- **Tests.** `tests/programs/unwinding.rs` termine un appel imbriqué de six façons (une panique avec
  un texte, avec un texte formaté, avec un nombre comme charge utile, un indice hors limites, un
  dépassement de capacité, un retour), avec sur le chemin des destructeurs qui notent s'ils
  s'exécutent pendant le déroulement, et avec une panique interceptée puis relancée. Il est comparé
  avec le Rust natif pour 128 entrées fixes et 100 entrées aléatoires issues d'une graine. Trois
  autres pages vérifient une panique que rien n'intercepte (le destructeur s'exécute, le hook écrit
  sa ligne dans le journal), une panique à l'intérieur d'un destructeur pendant le déroulement (la
  requête est arrêtée brutalement) et un hook défini par la page.

Ce que l'interpréteur fournit lui-même pour cela, et pourquoi :

| Opération | Pourquoi elle ne peut pas venir du MIR de la bibliothèque | Vérifié par |
| --- | --- | --- |
| Le début du déroulement (`_Unwind_RaiseException`) | le dérouleur de pile est une bibliothèque externe qui parcourt les cadres machine | `unwinding.rs`, comparé avec le Rust natif |
| `gettid`, à travers `syscall` | un appel au système d'exploitation, qui reçoit pour réponse le numéro de processus du serveur. Le hook par défaut l'affiche | le test d'une panique que rien n'intercepte lit la ligne du hook dans le journal |
| `getenv` pour `RUST_BACKTRACE` | un appel au système d'exploitation. L'interpréteur répond que la variable n'est pas définie. Toute autre variable continue de mettre fin à la requête avec un 501 | le même test, et une page qui lit une autre variable |
| La taille et les cadres d'une trace d'appels (`miri_backtrace_size`, `miri_get_backtrace`) | la bibliothèque est préparée avec `--cfg miri` et demande donc une trace d'appels à Miri. Rusterpret répond à sa place, avec une trace d'appels vide | le test avec une panique à l'intérieur d'un destructeur |

Une fonction que la bibliothèque ne fait que déclarer et qu'elle définit dans une autre de ses
crates, comme `__rust_start_panic`, est reliée à sa définition, comme le ferait un éditeur de liens.
Le hook par défaut ajoute à son texte deux notes sur les traces d'appels. Rusterpret n'a pas de trace
d'appels, les notes sont donc omises du journal.

### Les fonctions de bibliothèque sont traduites une seule fois

Chaque préparation traduisait de nouveau les fonctions de bibliothèque qu'une page atteint, alors
qu'elles sont les mêmes d'une préparation à l'autre. Dans la 0.0.3, pour un programme de 196 lignes,
cela représentait 547 des 581 fonctions et 24 des 55 ms. Un processus d'analyse conserve désormais
la traduction de chaque fonction de bibliothèque dont l'instance ne nomme aucun type de la page,
avec les constantes et les variables statiques qu'elle utilise, et la préparation suivante de cette
page part de ce stock. Un programme reste envoyé au serveur en entier. La requête pour le programme
de 196 lignes est devenue plus rapide de 15 à 16 ms, pas de 24 : trouver les fonctions conservées et
les remettre au programme coûte une partie de ce qui est économisé.

- **Par page.** Un stock commun à toutes les pages faisait porter à chaque programme toutes les
  fonctions conservées : après dix programmes différents sous un même nom, il contenait
  3,138 fonctions, et la plus petite page était préparée 3 ms plus lentement. Chaque page a donc son
  propre stock, pour les seize pages qu'un processus d'analyse a préparées en dernier.
- **Une graine.** Avec le déroulement de la pile, chaque page a besoin d'environ 900 fonctions de
  bibliothèque pour une panique. Un processus d'analyse prépare une petite page à son démarrage et
  utilise le résultat comme début de chaque stock.
- **Visible dans le journal.** Une préparation dit combien de fonctions de bibliothèque ont été
  conservées et combien ont été traduites, et un test le lit.
- **Mesuré et non retenu :** le mode incrémental du compilateur (`-Cincremental`). Il n'épargne la
  vérification des types, 10 ms d'un programme de 196 lignes, que si aucune ligne avant la
  modification ne bouge, et il coûte 4 à 5 ms pour écrire son état à chaque préparation.

### Les tests approfondis s'exécutent sur une copie isolée

`testctl.py` exécute `nightly` et `full` sur un instantané de la copie de travail, fichiers suivis et
non suivis, extrait comme worktree git dans `.teststatus/deep`. Une modification pendant une longue
exécution ne l'atteint pas, et un résultat n'appartient à un commit que si la copie de travail était
propre. À chaque exécution, le script cherche dans `src/` les `unsafe`, les atomiques et les
`UnsafeCell` et signale que Miri et Loom n'ont toujours rien à vérifier, il vérifie le formatage et
le lint du paquet de fuzzing, et il signale si une planification est active. `nightly` et `full`
soumettent l'analyseur HTTP au fuzzing pendant trois minutes et ajoutent les entrées à un corpus qui
est conservé. Aucune planification n'est active : les exécutions démarrent quand quelqu'un les lance.

### Mesuré

Tous les chiffres ont été mesurés sur la machine de test Linux pendant qu'elle était au repos, après
le même démarrage de la machine que les chiffres de la 0.0.3, et ils sont dans
[`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode. Le benchmark a été exécuté en alternance sur la
0.0.3 installée et sur le nouveau build, trois exécutions chacun. Un script lançait chaque exécution,
retirait auparavant les bibliothèques préparées du cache de pages et additionnait ce que tous les
autres processus de la machine utilisaient pendant ce temps : 0.03 à 0.04 processeur.

- **La première requête après une modification d'une petite page prend moitié moins de temps.** 9.8 à
  10.0 ms au lieu de 19.1 à 19.4 ms pour une page de 7 lignes. Son 95e centile est de 10.5 à 11.1 ms,
  le premier objectif de la feuille de route, 15 ms, est donc atteint pour les petites pages. Un
  programme de 196 lignes prend 40.8 à 41.7 ms au lieu de 56.6 à 56.8 ms, et une page avec un module
  29.6 à 30.1 ms au lieu de 33.7 à 33.8 ms. Les deux manquent encore l'objectif.
- **La toute première requête est devenue plus lente.** Une requête qui arrive au moment où le
  serveur a ouvert son port prend 112 à 116 ms au lieu de 34 à 35 ms, parce qu'un processus d'analyse
  traduit désormais les fonctions de bibliothèque d'une panique à son démarrage. Une requête qui
  arrive 0.2 seconde plus tard prend 22 ms, contre 31 ms dans la 0.0.3.
- **L'interprétation n'a pas changé.** `fib(27)` prend 32.7 à 34.0 ms, une page de 7 lignes préparée
  0.15 à 0.17 ms et une page ordinaire préparée 0.2 à 1.0 ms, comme dans la 0.0.3. Chaque programme
  sauf le plus petit exécute 1.2 à 1.9 pour cent de pas en plus, parce qu'un appel qui a quelque
  chose à nettoyer est suivi d'un pas de plus.
- **Le cache de pages décide de jusqu'à 3.7 ms de chaque préparation.** Une préparation est 0.5 à
  3.7 ms plus lente quand les processus d'analyse ont été les premiers à toucher à la bibliothèque
  préparée que quand ses fichiers avaient été écrits ou lus en entier auparavant. La comparaison
  montre l'état le plus lent pour les deux versions. Les chiffres de la section de la 0.0.3 se
  situent entre les deux.
- **Sur une machine chargée,** avec chacun des 32 processeurs maintenu occupé, une préparation du
  programme de 196 lignes prend 114 à 115 ms au lieu de 42 ms, et la plus lente de 4,500 a pris
  158 ms.
- **La mémoire reste dans une bande.** Une page modifiée 5,000 fois laisse le serveur à 34.5 MiB et
  son processus d'analyse à 126.5 MiB. Avec quatre clients sur quatre pages, le serveur et ses quatre
  processus d'analyse avaient ensemble entre 613 et 660 MiB au fil de 100,000 préparations, sans
  tendance. La 0.0.3 avait 527 à 610 MiB dans les 20,000 premières de la même exécution, la majeure
  partie de cette mémoire est donc celle du compilateur.
- **Une page préparée coûte plus de mémoire qu'avant.** Le serveur garde 2.8 MiB pour chaque page
  préparée au lieu de 1.2 MiB, parce que chaque programme porte désormais les fonctions de
  bibliothèque d'une panique. Un processus d'analyse détient 25 à 60 MiB de plus qui lui sont propres
  que dans la 0.0.3, pour les fonctions de bibliothèque qu'il conserve.
- **Le premier démarrage prépare la bibliothèque standard en 14.3 à 14.5 s,** comme avant. La
  bibliothèque occupe 100 MB au lieu de 98 MB et le binaire 902,376 octets au lieu de 757,920.

### Vérification de la 0.1.0

- 45 tests dans `tests/acceptance.rs`, tous sous Linux. 44 d'entre eux s'exécutent sur le vrai serveur,
  en vrai HTTP, un maintient en phase les six langues et l'installeur et refuse un espace réservé
  resté dans un document. Onze programmes de test sont compilés nativement dans le test et
  interprétés, chacun pour 128 entrées fixes et 100 entrées aléatoires issues d'une graine, y compris
  les entrées sur lesquelles le Rust natif panique : `unwinding.rs` est le nouveau. Le catalogue
  d'arithmétique et les 70 fichiers du compilateur sont deux comparaisons de plus avec le Rust natif,
  et `exotic.rs` et `hook.rs` ont des attentes fixes.
- Nouveaux tests par rapport à la 0.0.3 : le catalogue, les fichiers du compilateur, une analyse qui
  ne se termine jamais, l'attente d'un processus d'analyse, un serveur dont le lanceur a disparu, un
  port déjà pris au premier démarrage, les lignes de requête refusées et les redirections, les
  fonctions de bibliothèque conservées d'une modification à l'autre et d'une page à l'autre, les
  paniques interceptées avec leurs destructeurs, et une page qui lit l'environnement ou lance un
  thread.
- `uv run --no-project testctl.py full` a réussi sur l'état final, sur une copie isolée. Exécuté :
  formatage et lint du programme et du paquet de fuzzing, les 45 tests, l'exécution aléatoire
  approfondie avec une nouvelle graine (chaque cas du catalogue, chacun des 70 fichiers, et
  20,000 tours chacun pour les autres comparaisons et pour les requêtes aléatoires, rien trouvé dans
  ce budget), trois minutes de fuzzing de l'analyseur HTTP (rien trouvé dans ce budget) et
  `cargo package`. Repris d'une exécution antérieure : rien. Omis : Miri et Loom, parce que le script
  n'a trouvé ni `unsafe`, ni atomiques, ni `UnsafeCell` dans `src/`. Incomplet : rien. Aucune
  planification n'est en place, et l'exécution le dit.
- Deux exécutions antérieures de `full` ont échoué. La première, avant la rédaction des documents, a
  échoué dans l'exécution aléatoire approfondie : elle a trouvé l'entrée de la liste des fichiers qui
  diffèrent que le déroulement de la pile avait rendue fausse (voir les erreurs plus bas). La
  seconde, sur les documents terminés, a échoué dans le fuzzer, qui avait trouvé dans la liste de sa
  propre cible l'erreur décrite plus haut. Les tests habituels ont réussi les deux fois. Entre la
  seconde et la dernière exécution, seuls cette liste, deux graines et les documents ont changé, et
  le programme compilé est le même, à l'octet près, que celui qui a été mesuré.
- Le benchmark a été exécuté trois fois sur la 0.0.3 et trois fois sur la 0.1.0, en alternance, sur
  le code qui est publié. Neuf autres exécutions ont mesuré les états du cache de pages, trois
  exécutions la mesure `endurance`, et deux scripts la mémoire au fil de 100,000 préparations et avec
  24 pages. Le premier démarrage avec un dossier de cache vide a été mesuré trois fois par version,
  et la première requête après une pause avec 15 démarrages par ligne. Chaque chiffre que les
  documents citent pour la 0.1.0 vient de ces exécutions.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail. Une ligne n'a pas été
  répétée : l'ouverture d'une page dans un navigateur. Le navigateur de cette machine n'a pas le droit
  d'ouvrir des adresses locales.
- Non exécuté : quoi que ce soit sous macOS, quoi que ce soit sous Windows, une mesure de plusieurs
  heures, plus de quatre clients à la fois, et le fuzzing d'autre chose que l'analyseur HTTP.

### Publication de la 0.1.0

Publié le 2026-11-29 : le commit `1b03fe3` avec l'étiquette `v0.1.0` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.1.0 sur crates.io. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.1.0 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 5.6 secondes, la compilation 4.2 secondes. Le premier démarrage de la commande installée a préparé la bibliothèque standard en 14.6 secondes, un peu plus que les 14.3 à 14.5 secondes mesurées avant la publication. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 902,496 octets, un peu plus que le build dans le checkout, parce que les chemins qui y sont compilés sont plus longs. Avec `--root`, l'installeur se termine encore par l'indication d'ajouter `~/.cargo/bin` au PATH, qui nomme le mauvais dossier dans ce cas.
- Une mise à jour : la même ligne, exécutée pour un répertoire qui contenait `rusterpret` 0.0.3, l'a remplacé par la 0.1.0 en 4.7 secondes. Le premier démarrage qui a suivi a préparé de nouveau la bibliothèque standard, en 14.6 secondes. Le dossier de la 0.0.3 est resté dans le dossier de cache à côté du nouveau, avec 98 MB et 100 MB.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.1.0. 50 secondes au total, 4.4 secondes pour la compilation. L'installeur de rustup a signalé que le répertoire personnel n'était pas celui de l'utilisateur, ce qui est exactement ce que fait la simulation, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt a passé `cargo test` avec 45 tests.

Rien n'a été modifié sur la machine en dehors des répertoires de cette vérification. La même vérification sur un Mac n'est pas possible actuellement : il n'y a pas de Mac pour ce projet.

### Pas encore pris en charge dans la 0.1.0

- Une trace d'appels pour une panique.
- Les fichiers, les répertoires, l'environnement, les processus et les sockets. Atteindre l'un d'eux
  donne un 501.
- Les threads. Les atomiques, `Mutex`, `OnceLock` et `Arc` fonctionnent sur l'unique thread dont
  dispose une requête. Une page qui lance un thread reçoit un 501 et le nom `getenv`, parce que c'est
  la première fonction externe que la bibliothèque atteint sur son chemin vers un thread.
- Les fermetures `async` et un runtime venant d'une crate. `async fn`, `.await` et les futures écrites
  à la main fonctionnent avec un exécuteur écrit dans la page, comme le montre `waiting.rs`.
- L'état entre les requêtes. Chaque requête démarre avec une mémoire neuve, un `static` retrouve donc
  sa valeur initiale. Un serveur natif la conserverait.
- Les crates autres que la bibliothèque standard. Et avec elles les scripts de build et les macros
  procédurales.
- Les fonctions externes autres que celles des tableaux de ce journal des modifications, l'assembleur
  en ligne, SIMD, `f16`, `f128` et les intrinsèques fast-math.
- La détection du comportement indéfini. Les vérifications propres à la bibliothèque pour les
  préconditions du code unsafe sont désactivées.
- Le texte écrit avec `print!` sans fin de ligne à la fin d'une requête est perdu.
- Une horloge qui ne recule jamais. `Instant` tire sa valeur de l'heure système.
- macOS et Windows. Rien de la 0.1.0 n'a tourné sous l'un ni sous l'autre.

### Erreurs de la 0.1.0 et leurs enseignements

- **Demander le calme, puis faire du bruit.** Pour les mesures de la 0.0.3, il a été demandé à
  l'autre session du projet de ne rien lancer de lourd. Une heure plus tard, la session même qui
  l'avait demandé a exécuté des builds et des tests pendant vingt minutes alors que l'autre mesurait,
  et n'a demandé qu'après coup. Une série entière de l'autre session a dû être répétée. Règle : avant
  tout ce qui calcule, regarder si une mesure est en cours et demander, y compris pour un build de
  quelques secondes et un test sur un seul thread.
- **Un nom, deux fonctions.** Le stock de fonctions de bibliothèque traduites était indexé par le nom
  de symbole. Une fonction que la bibliothèque ne fait que déclarer et la fonction qui la définit ont
  le même nom de symbole, à dessein, le gestionnaire de panique a donc été trouvé sous la clé de sa
  propre déclaration et s'est appelé lui-même jusqu'à la limite de profondeur. Règle : une clé qui
  tient lieu d'identité est vérifiée par rapport aux paires qui la partagent par conception.
- **Un stock pour tout le monde.** La première forme du stock était un stock par processus d'analyse.
  Il grandissait avec chaque page, et chaque programme le portait en entier. Règle : ce qui est
  conservé se mesure avec de nombreuses pages différentes, pas avec la seule page du benchmark.
- **Une liste d'exceptions qui a survécu à sa raison d'être.** La liste des fichiers du compilateur
  qui ne se terminent pas comme les programmes natifs nommait un fichier qui a besoin de
  `catch_unwind`. Le déroulement de la pile est arrivé sur l'autre branche, et le test habituel est
  resté vert, parce qu'il exécute un fichier sur sept et que ce fichier n'en fait pas partie. Règle :
  quand une capacité arrive, les listes de ce qui est connu pour différer sont exécutées en entier,
  avant d'écrire quoi que ce soit sur le résultat.
- **« À la main » dans un tableau de vérifications.** Le premier texte sur le déroulement de la pile
  disait que la ligne du hook de panique dans le journal avait été vérifiée à la main, et les
  réponses pour une page qui lit l'environnement et pour une page qui lance un thread n'avaient été
  exécutées que pour le README. La règle de la 0.0.3 dit qu'une phrase qui promet un comportement a
  un test. Les trois sont désormais des tests. Règle, plus stricte : « à la main » dans une liste de
  vérifications est une tâche, pas une vérification.
- **Un espace réservé dans un document commité.** Le document de travail a été commité avec un espace
  réservé là où un chiffre restait à mesurer, et la session qui l'avait écrit s'est tue avant la
  mesure. Règle : un chiffre qui n'est pas encore mesuré s'écrit comme une phrase qui le dit. Le test
  des documents refuse désormais un espace réservé resté dans l'un d'eux.
- **Deux sessions, une version.** Une session avait préparé la 0.1.0 et s'était arrêtée avec deux
  fichiers modifiés et non commités. L'autre a repris les modifications dans un commit à part, avec
  un message qui dit d'où elles viennent, et a construit la version à partir des deux. Règle : une
  session commite ce qu'elle a avant de lancer une longue mesure, de sorte que ce qu'elle laisse
  derrière elle soit un commit et non une copie de travail.
- **Une comparaison dans le mauvais profil.** Deux tests de comparaison ont été exécutés avec
  `--release` et ont échoué : la référence native avait rebouclé là où l'interpréteur paniquait sur
  un dépassement de capacité, parce que le profil release n'a pas de vérifications de dépassement de
  capacité. L'interpréteur n'était pas en cause. Règle : les tests s'exécutent dans le profil que
  nomme le document de travail, et le document de travail dit désormais pourquoi.
- **Un oracle qui contredisait un test.** La liste de la cible de fuzzing qui dit quels fichiers
  peuvent être livrés a été écrite d'après une idée de ce que « masqué » veut dire. Un test de la
  0.0.1 dit ce que cela veut dire, et il dit autre chose. Il a fallu 37 millions d'entrées pour que
  le fuzzer demande le seul fichier sur lequel les deux diffèrent, une heure avant la publication
  prévue. Règle : l'oracle d'une cible de fuzzing est comparé avec les tests existants du même
  comportement avant de tourner.
- **Une attente qui s'est trouvée elle-même.** Les mesures devaient commencer quand une exécution de
  fuzzing d'un autre projet sur la même machine serait terminée. La commande qui attendait cherchait
  un processus d'après une partie de sa ligne de commande, et cette partie figurait aussi dans la
  ligne de commande de la commande en attente, elle aurait donc attendu indéfiniment. Cela a été
  remarqué au bout de dix minutes, avant la fin de l'autre exécution. C'est la quatrième erreur de ce
  genre dans le projet. Règle : une commande ne cherche jamais des processus d'après un texte que sa
  propre ligne de commande contient.
- **Une commande qui a mis fin à son propre shell.** Une mesure restée en marche a été arrêtée
  d'après une partie de sa ligne de commande. Le motif correspondait aussi au shell qui exécutait la
  commande. Le shell s'est arrêté avec elle, et les étapes suivantes n'ont jamais été exécutées. La
  règle existait pour les serveurs et n'a pas été appliquée aux tests. Règle : un processus est
  arrêté d'après son numéro, et le numéro vient d'une recherche qui ne peut pas se trouver elle-même.
- **Des processus qui ont survécu à leur test.** La mesure occupe tous les processeurs avec 32 petits
  processus. Quand le test a été arrêté de l'extérieur, ils ont continué de tourner, et la mesure
  suivante se serait exécutée sur une machine chargée sans le dire. Un serveur dont le test avait été
  arrêté de l'extérieur restait en marche de la même façon. Désormais, chacun des processus de charge
  vérifie que son parent existe encore. Et les tests tiennent l'entrée standard du serveur qu'ils
  lancent : quand `RUSTERPRET_TETHER` est définie, le serveur se termine quand cette entrée se ferme,
  ce qui arrive dès que le test a disparu, quelle que soit la façon dont il s'est terminé. Un test
  couvre les deux cas, un serveur attaché et un serveur qui continue de servir après la fermeture de
  son entrée.
- **Un fichier copié portait une autre modification.** Une modification a été vérifiée sur une copie
  séparée du dernier commit. Un fichier entier y a été copié depuis le dossier partagé, et il a
  apporté un numéro de version qu'une autre session venait d'augmenter. La vérification a échoué pour
  la mauvaise raison. Règle : une modification arrive dans une copie de test comme un correctif de
  ses propres lignes, jamais comme la copie d'un fichier.
- **Deux colonnes qui dépendaient des voisins.** Le tableau de la mesure de mémoire a d'abord eu une
  colonne pour la taille proportionnelle de l'arbre de processus, puis une pour sa taille privée. Les
  deux changeaient avec ce que faisaient d'autres processus de la machine, alors que les processus
  mesurés faisaient le même travail : entre deux relevés, la première est tombée de 169 à 120 MiB,
  et la seconde est montée de 64 à 108 MiB. Les deux comptent des pages de la bibliothèque du
  compilateur, et le fait qu'une telle page compte comme partagée dépend de qui d'autre a ouvert le
  fichier. La colonne contient désormais la mémoire anonyme, celle que les processus mesurés ont
  allouée eux-mêmes.
- **Une avance qui était le cache de pages.** La première comparaison de la branche de durcissement
  seule, qui ne change rien à une préparation, la montrait plus rapide de deux millisecondes que la
  0.0.3 à chaque préparation, dans trois exécutions sur trois. Ce n'était pas la branche. La
  bibliothèque de l'un des builds avait été écrite quelques minutes plus tôt et celle de l'autre
  relue depuis le disque après un redémarrage, et Linux ne sert pas les deux de la même façon. Une
  copie fraîche de l'une ou l'autre bibliothèque rendait les deux builds aussi rapides l'un que
  l'autre, et retirer une bibliothèque du cache de pages rendait son build lent. Règle : avant de
  comparer deux builds, leurs bibliothèques préparées sont amenées dans le même état, et une
  différence qui n'a pas de cause dans le code est démontée avant d'être consignée.
- **Des documents écrits deux fois.** La session qui a durci la base avait rédigé sa partie du
  journal des modifications et des benchmarks, dans les six langues, en dehors du dépôt. La session
  qui a réuni les branches a lu les commits et non ces brouillons. Elle a réécrit les documents, les
  a fait retraduire, et a trouvé les brouillons une heure avant la publication. Cinq des leçons
  ci-dessus, deux faits sur le catalogue et une mesure en ont alors été repris. Règle : ce qu'une
  session prépare pour une version est commité sur sa branche, même inachevé, et une session qui
  reprend un travail lit d'abord les notes de l'autre.

## 0.0.3 (2026-11-28)

La 0.0.3 a été développée et testée sous Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Elle n'a
pas tourné sur un Mac, et depuis le jour de sa publication la machine Linux détient la seule copie de
travail du projet.

La 0.0.3 est le passage d'une partie minuscule du langage au Rust ordinaire. Une fonction avec ses
propres types de données, ses modules et du code de bibliothèque est reprise telle quelle :
structures, énumérations, `match`, références, déplacements et destructeurs, tableaux, slices, `Vec`,
`String`, `Option`, `Result` et `?`, génériques, traits et objets trait, fermetures, itérateurs et
`for`, `async fn` et `.await`, tous les types entiers, flottants et `char`, `format!` en entier.
L'interpréteur de la 0.0.1 et de la 0.0.2 a été remplacé, pas étendu.

### Un nouveau cœur d'interpréteur

L'interpréteur de la 0.0.2 connaissait dix sortes de valeurs typées, et une erreur venait exactement
de là : un type avec deux représentations. Le nouveau cœur n'a aucune valeur typée. La mémoire est un
bloc d'octets par requête, et une valeur est les octets que le compilateur dit qu'elle est.

- **Les dispositions en mémoire viennent du compilateur.** La taille, l'alignement, les décalages des
  champs, l'étiquette d'une énumération et ses niches sont demandés à `layout_of`, jamais décidés par
  Rusterpret. `Option<&T>` est un seul pointeur, comme en Rust natif, parce que c'est le même code qui
  le calcule.
- **Les fonctions sont traduites par instance.** En partant de `run`, chaque fonction atteignable est
  traduite avec ses arguments génériques renseignés, comme le fait la compilation native. Les appels
  de méthodes de traits sont résolus par le compilateur. Les appels à travers `dyn` lisent la fonction
  dans la vtable, qui est la vtable du compilateur lui-même, copiée dans l'image mémoire.
- **La mémoire est plate.** Une page nulle, puis les constantes, les variables statiques et les
  vtables, puis la pile, puis le tas. Un pointeur est une adresse dans ce bloc, une référence à une
  variable locale est l'adresse de son emplacement dans le cadre. Chaque accès est vérifié par rapport
  au bloc dans son ensemble, aucun programme ne peut donc toucher à la mémoire du serveur. Un accès par
  un pointeur fou à l'intérieur du bloc n'est pas détecté : le comportement indéfini n'est pas
  diagnostiqué.
- **Les instructions travaillent sur des emplacements.** Les opérandes sont des décalages dans le
  cadre courant ou dans les constantes, la plupart des opérations n'ont donc pas besoin d'arithmétique
  de pointeurs à l'exécution.

### La bibliothèque standard s'exécute à partir de son propre MIR

`Vec`, `String`, `format!`, les itérateurs, le tri, `BTreeMap`, `HashMap`, `Rc`, `RefCell` et
l'analyse de nombres ne sont pas des copies faites pour l'interpréteur. C'est la bibliothèque
standard, interprétée.

La bibliothèque standard livrée avec une toolchain ne contient du MIR que pour les fonctions
génériques et inline. Rusterpret prépare donc la sienne une fois : au premier démarrage, il compile la
bibliothèque standard à partir du composant `rust-src` avec `cargo check -Zbuild-std`, avec
`-Zalways-encode-mir` pour que chaque fonction garde son MIR, et avec `--cfg miri` pour que la
bibliothèque évite le code propre à un processeur. Aucun code machine n'est généré. Les dépendances de
la bibliothèque standard sont prises dans les copies présentes dans `rust-src`, l'étape n'a donc pas
besoin du réseau. Sur la machine de test Linux, elle prend environ 15 secondes et 98 MB dans le
dossier de cache (`~/.cache/rusterpret`, ou `RUSTERPRET_CACHE`). Elle a lieu avant que le serveur
réponde à sa première requête, jamais pendant une requête.

Ce que l'interpréteur fournit lui-même, et pourquoi :

| Opération | Pourquoi elle ne peut pas venir du MIR de la bibliothèque | Vérifié face au Rust natif par |
| --- | --- | --- |
| Allocation (`__rust_alloc`, `__rust_dealloc`, `__rust_realloc`, mise à zéro) | l'allocateur est une fonction externe derrière la bibliothèque | chaque programme de test qui utilise `Vec` ou `String` |
| La fin d'une panique (`panic_impl`) | le gestionnaire appartient au runtime. Le message est toujours produit par du code de la bibliothèque : l'interpréteur appelle `to_string` sur le `PanicInfo` de la bibliothèque elle-même | messages de dépassement de capacité, division, indice, `unwrap`, `expect`, `assert_eq!`, `unreachable!` |
| Intrinsèques du compilateur, environ 60 (tailles, décalages de pointeurs, comptage de bits, arithmétique saturante, atomiques sur un seul thread, `write_bytes`, `copy`) | ils n'ont pas de corps, par définition | `numbers.rs`, `collections.rs`, `shapes.rs` |
| Fonctions mathématiques, 33 en tout, chacune pour `f64` et pour `f32` (`sqrt`, `floor`, `pow`, `sin`, `mul_add`, `powi` et les autres) | la bibliothèque appelle pour elles la bibliothèque C ou une routine du compilateur | `math.rs` : chacune d'elles pour les deux largeurs, comparée bit à bit |
| Octets aléatoires pour `HashMap` (`getrandom`) | un appel au système d'exploitation | `system.rs`, qui remplit une `HashMap` et un `HashSet` |
| `write` sur la sortie standard et la sortie d'erreur standard | un appel au système d'exploitation. Le texte de `println!` va dans le journal du serveur | le test des paramètres lit le journal |
| `clock_gettime` | un appel au système d'exploitation. Les deux horloges de la bibliothèque tirent leur valeur de l'heure système, `Instant` revient donc en arrière quand l'horloge de la machine est reculée | `clock.rs`, et un test qui compare les secondes lues par une page avec l'horloge du test |

Tout le reste de ce qui sortirait du programme, comme ouvrir un fichier, lire l'environnement ou
lancer un thread, met fin à la requête avec le statut 501 et nomme la fonction qui a été atteinte.

### Les paniques sont celles de la bibliothèque

Un dépassement de capacité n'a plus de message écrit par Rusterpret. La vérification dans le MIR
appelle la même fonction de bibliothèque que dans un build debug natif, et la requête se termine par
ce que dit cette fonction :

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Les tests comparent ce message avec celui du programme compilé nativement, pour chaque entrée sur
laquelle le Rust natif panique. Une panique met fin à la requête. La pile n'est pas déroulée : les
destructeurs ne s'exécutent pas après une panique, et `catch_unwind` exécute sa fermeture mais ne peut
rien intercepter.

### Paramètres par nom

`run` prend ses paramètres dans l'adresse d'après leurs noms. Les entiers de toute largeur jusqu'à
64 bits, `bool` et `&str` sont acceptés. Un paramètre manquant, une valeur hors de la plage de son
type et une valeur donnée deux fois reçoivent un 400 et une phrase qui nomme le paramètre et, pour un
paramètre manquant, un exemple avec l'adresse de la page elle-même. Un paramètre que la page ne prend
pas est ignoré. `run` peut renvoyer n'importe quel type entier, `String` ou `&'static str`.

### Plusieurs fichiers

Une page peut déclarer des modules (`mod records;`) et inclure des fichiers (`include_str!`). Le
processus d'analyse les lit lui-même et signale chaque fichier qu'il a lu et chaque fichier qu'il a
cherché sans le trouver, chacun avec un hachage de son contenu. Avant qu'une page préparée soit
réutilisée, ils sont comparés avec le disque. Ainsi :

- une modification d'un module partagé fait préparer de nouveau chaque page qui l'utilise, et aucune
  autre
- un fichier de module qui manquait et qui existe maintenant est trouvé : le compilateur avait cherché
  `later.rs` et `later/mod.rs`, les deux sont mémorisés comme manquants, et la page est préparée de
  nouveau dès que l'un des deux apparaît
- un fichier texte inclus est suivi de la même façon

### La première recette pratique

`examples/vorgaenge/` est un petit site : la page `vorgaenge.rs` et le module `records.rs` avec trois
enregistrements et une fonction de filtre. Le test le sert, demande `/vorgaenge?status=offen` et attend
exactement A-101 et A-103, caractère par caractère ce que renvoie la page compilée nativement. Puis il
passe A-103 à l'état terminé dans `records.rs` pendant que le serveur tourne, et la requête suivante ne
montre plus que A-101. Puis il écrit une erreur de type dans le module, attend le diagnostic du
compilateur avec le nom du fichier de module, la corrige et attend de nouveau 200, le tout sur un seul
processus serveur.

### Un logo

Rusterpret a un logo : une couronne dentée rouge autour de la lettre R, avec une invite de terminal à
l'intérieur de la lettre. Le fichier est `docs/logo.png`, 512 × 512 pixels sur fond transparent, et il
figure en tête du README dans les six langues. GitHub l'affiche depuis le dépôt. crates.io n'a pas de
logo propre à un crate : il affiche le README d'une version publiée et charge l'image depuis le
dépôt. La page de la 0.0.2 est figée, le logo apparaît donc sur crates.io avec la 0.0.3.

### Ce que les tests avant la publication ont trouvé

Le premier état complet de la 0.0.3 réussissait ses 32 tests. Avant la publication, chaque opération
que l'interpréteur fournit lui-même a été comparée avec le Rust natif, et pas seulement celles qu'un
programme de test se trouvait utiliser, et les requêtes ont été mesurées avec des pages ordinaires, et
pas seulement avec la plus petite. Cela a révélé cinq erreurs et un chemin lent. Trois de ces erreurs
donnaient des réponses fausses avec le statut 200.

- **`f64::powf` était faux.** `2.0_f64.powf(10.0)` répondait `2.000000473111868` au lieu de `1024`.
  L'opération du compilateur s'appelle `powf` pour toutes les largeurs. L'interpréteur lisait le `f`
  à la fin de ce nom comme la marque de `f32` et calculait sur les quatre octets de poids faible des
  deux nombres.
- **Les fonctions mathématiques sur `f32` étaient fausses.** `2.0_f32.sqrt()` répondait `0`,
  `(-2.0_f32).abs()` répondait `-2` et `2.0_f32.sin()` répondait `2`. Les noms `sqrt`, `fabs`, `sin`
  et les autres ne portent aucune largeur, et l'interpréteur prenait huit octets pour eux.
- **`round_ties_even`, `mul_add`, `powi`, `acosh`, `asinh` et `abs_sub` mettaient fin à la requête
  avec un 501.** La bibliothèque atteint pour elles les fonctions C `roundeven`, `fma`, `__powidf2`,
  `acosh`, `asinh` et `fdim`, et l'interpréteur ne les fournissait pas.
- **`checked_ilog2` et `checked_ilog10` sur `u128` mettaient fin à la requête avec une erreur
  interne.** Elles utilisent une `Option` d'un nombre de 128 bits qui ne peut pas valoir zéro. Son cas
  vide est stocké dans le nombre lui-même, et l'interpréteur lisait cette marque avec huit octets au
  plus.
- **`f16` et `f128` étaient calculés comme des `f64`.** Les deux types sont instables et listés comme
  non pris en charge, mais une page peut les activer avec `#![feature(f16, f128)]`. Une fonction
  mathématique, une négation ou une conversion d'un tel nombre répondait alors un nombre faux avec le
  statut 200, là où le README promet que ce qui ne peut pas être exécuté est signalé.

**Correctif.** La largeur d'une opération mathématique vient du type de son argument, jamais de son
nom. Les six fonctions manquantes sont fournies. La marque d'un cas vide est lue sur toute sa largeur.
Cette dernière correction a d'abord été écrite comme une nouvelle instruction de l'interpréteur, et le
benchmark a montré que chaque programme était 10 pour cent plus lent avec elle. Elle est désormais
construite à partir d'instructions qui existaient déjà. Les fonctions mathématiques, les négations et
les conversions de `f16` et de `f128` mettent fin à la requête avec un 501, comme le faisait déjà leur
arithmétique.

**Tests.** Cinq programmes de test et six tests sont nouveaux, et chacun des quatre premiers
programmes s'exécute pour 128 entrées fixes et 100 entrées aléatoires issues d'une graine :

- `tests/programs/math.rs` appelle chaque fonction mathématique pour `f64` et pour `f32` et compare
  les bits de 96 résultats par largeur, et avec eux l'arithmétique, les comparaisons, les conversions,
  l'affichage et l'analyse des flottants.
- `tests/programs/integers.rs` exécute 58 opérations sur chacun des douze types entiers, 12 de plus
  sur les types signés, 8 de plus sur les types non signés et 23 sur des nombres de 128 bits dont les
  deux moitiés sont utilisées. Les fonctions sont générées avec `macro_rules!` à l'intérieur de la
  page.
- `tests/programs/details.rs` couvre des parties du langage que le README nomme et qu'aucun programme
  de test n'avait utilisées : les motifs avec `@`, les motifs de slice, `while let`, les fermetures
  passées comme `FnOnce`, les clauses `where`, `isize`, `const fn`, `VecDeque` et les fonctions sur le
  texte.
- `tests/programs/clock.rs` utilise `Instant` et `SystemTime`. Un test lit aussi les secondes depuis
  une page et les attend entre deux lectures de sa propre horloge.
- `tests/programs/exotic.rs` exécute 17 opérations sur `f16` et `f128` pour sept entrées chacune.
  Chaque réponse doit être le statut 501 ou le nombre que calcule le Rust natif.
- Un test sert des dossiers de modules imbriqués sous les deux formes et une page dans un sous-dossier
  avec son propre module, et modifie chaque module.

### Les requêtes gardent leur mémoire

La mémoire d'une requête est un seul bloc, et la 0.0.3 conserve les blocs terminés pour la requête
suivante au lieu de demander chaque fois un nouveau bloc au système. La mesure qui justifiait cela
utilisait la page de 7 lignes, qui n'alloue jamais. Un tableau de pages ordinaires, ajouté au benchmark
avant la publication, a montré que ces pages n'en profitaient pas : une page qui construit du texte
agrandit son bloc, un bloc agrandi était jugé trop grand pour être conservé, et il était rendu au
système. Chacune de ces requêtes payait environ 0.3 ms pour un nouveau bloc. Un bloc a désormais de la
place pour 1 MiB de tas dès le départ, et un bloc qui a grandi au-delà est réduit au lieu d'être
rendu. La page de l'exemple de recette est passée de 0.58 ms à 0.28 à 0.30 ms. Les chiffres avant et
après sont dans [`BENCHMARKS.md`](BENCHMARKS.md).

### Mesuré

Tous les chiffres ont été mesurés sur la machine de test Linux pendant qu'elle était au repos, par
séries de trois exécutions, et ils sont dans [`BENCHMARKS.md`](BENCHMARKS.md) avec leur méthode. La
machine a été redémarrée avec un nouveau noyau le jour de la mesure, et la même 0.0.2 a alors mis 19 à
29 pour cent de temps en plus qu'avant pour une préparation. La 0.0.2 a donc été mesurée de nouveau, et
la comparaison porte sur deux builds après le même démarrage de la machine.

- **L'interprétation est devenue plus rapide.** `fib(27)` prend 34.1 à 35.9 ms au lieu de 80.5 à
  80.9 ms, soit 178 à 187 millions de pas par seconde au lieu de 95.
- **La préparation est devenue plus lente.** La première requête après une modification prend 18.0 à
  18.3 ms pour une page de 7 lignes au lieu de 5.8 à 6.1 ms, 32.4 à 32.7 ms pour l'exemple de recette
  avec son module et 54.9 à 55.4 ms pour un programme de 196 lignes. Chaque préparation traduit
  désormais aussi les fonctions de la bibliothèque que la page atteint, et elles sont traduites de
  nouveau à chaque fois. Le premier objectif de la feuille de route, un 95e centile de 15 ms, est
  manqué. Conserver les fonctions de bibliothèque traduites est le prochain travail.
- **Une page préparée répond en 0.13 à 0.15 ms** quand il s'agit de la page de 7 lignes, comme avant,
  et en 0.2 à 1.0 ms quand il s'agit de l'une des pages ordinaires des programmes de test.
- **Face au Rust natif**, `fib(27)` est 57 à 66 fois plus lent et les pages ordinaires environ 100 à
  250 fois. Un état antérieur de ce texte et des benchmarks indiquait 29 à 30 fois pour `fib(27)`. Ce
  chiffre venait d'une mesure native sur un processeur qui avait abaissé sa fréquence, et il était
  faux.
- **Le premier démarrage prépare la bibliothèque standard en 14.4 à 14.6 s,** une fois par
  installation.

### Vérification de la 0.0.3

- 38 tests dans `tests/acceptance.rs`, tous sous Linux. 37 d'entre eux s'exécutent sur le vrai serveur,
  en vrai HTTP, un maintient en phase les six langues et l'installeur. Dix programmes de test sont
  compilés nativement dans le test et interprétés (`numbers.rs`, `shapes.rs`, `collections.rs`,
  `abstractions.rs`, `system.rs`, `waiting.rs`, `details.rs`, `integers.rs`, `math.rs`, `clock.rs`).
  Chacun est comparé pour 128 entrées fixes et 100 entrées aléatoires issues d'une graine, y compris
  les entrées sur lesquelles le Rust natif panique : là, le message doit être le même. Un onzième
  programme, `exotic.rs`, vérifie les opérations sur `f16` et `f128`.
- Nouveaux tests par rapport à la 0.0.2 : la recette ci-dessus, un module partagé avec un fichier de
  module manquant et un fichier inclus, les dossiers de modules imbriqués, les paramètres par nom avec
  leurs sept sortes de refus, le texte de `println!` dans le journal, l'horloge, les flottants de
  largeur inhabituelle, et les comparaisons des dix programmes.
- Les tests de la 0.0.2 pour le cache et pour un processus du compilateur défaillant réussissent sans
  changement.
- `uv run --no-project testctl.py full` a réussi sur le code final. Exécuté : formatage, lint, les
  38 tests, l'exécution aléatoire approfondie avec une nouvelle graine (20,000 tours chacun pour les
  comparaisons avec le Rust natif et pour les requêtes aléatoires, rien trouvé dans ce budget) et
  `cargo package`. Repris d'une exécution antérieure : rien. Omis : Miri (le programme n'a pas de
  `unsafe` et a besoin de la bibliothèque du compilateur, de sockets et de processus enfants), le
  fuzzing (`cargo-fuzz` n'est pas installé) et Loom (aucune synchronisation écrite à la main).
  Incomplet : rien.
- Le benchmark a été exécuté trois fois pendant que la machine était au repos, et trois fois de plus
  sur le binaire publié après le dernier changement. Chaque chiffre que les documents citent pour la
  0.0.3 vient de ces six exécutions, et la 0.0.2 a été mesurée de nouveau le même soir.
- Chaque commande du tableau « Ce qui a réellement été exécuté » du README a été exécutée sur le code
  final, avec la crate empaquetée installée hors de la copie de travail. Une ligne n'a pas été
  répétée : l'ouverture d'une page dans un navigateur. Le navigateur de cette machine n'a pas le droit
  d'ouvrir des adresses locales.
- Non exécuté : quoi que ce soit sous macOS, quoi que ce soit sous Windows, aucun cas de la suite de
  tests du compilateur lui-même, aucun fuzzing de cette version (`cargo-fuzz` n'est pas installé, et
  le fuzzer appartient à la prochaine version), et aucune mesure des processus d'analyse sur de
  nombreuses préparations.

### Publication de la 0.0.3

Publié le 2026-11-28 : le commit `1b63aea` avec l'étiquette `v0.0.3` dans le dépôt https://github.com/LEVOGNE/rusterpret, la release associée à cette étiquette, et le crate `rusterpret` 0.0.3 sur crates.io. C'est la première version publiée sans accord séparé du propriétaire, qui a levé cette étape le même jour. Tout a été poussé et publié depuis la machine Linux.

Ensuite, l'installation a été exécutée comme un nouvel utilisateur l'exécute, en dehors du checkout, sous Linux :

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.0.3 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 4.5 secondes, la compilation 3.7 secondes. Le premier démarrage de la commande installée a préparé la bibliothèque standard en 14.6 secondes. Elle a ensuite servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/vorgaenge/` : A-101 et A-103 pour `/vorgaenge?status=offen`. La commande installée fait 758,008 octets, un peu plus que le build dans le checkout, parce que les chemins qui y sont compilés sont plus longs.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain avec les sources de la bibliothèque standard (1.5 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.0.3. 27 secondes au total, 3.9 secondes pour la compilation. L'installeur de rustup a signalé que le répertoire personnel n'était pas celui de l'utilisateur, ce qui est exactement ce que fait la simulation, et a continué. Un nouveau bash dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
- Un clone neuf du dépôt a passé `cargo test` avec 38 tests.

Rien n'a été remplacé sur la machine. La même vérification sur un Mac n'est pas possible actuellement : il n'y a pas de Mac pour ce projet.

### Pas encore pris en charge dans la 0.0.3

- Le déroulement de la pile. Une panique met fin à la requête, `catch_unwind` ne peut rien
  intercepter, les destructeurs ne s'exécutent pas après une panique.
- Les fichiers, les répertoires, l'environnement, les processus et les sockets. Atteindre l'un d'eux
  donne un 501.
- Les threads. Les atomiques, `Mutex`, `OnceLock` et `Arc` fonctionnent sur l'unique thread dont
  dispose une requête.
- Les fermetures `async` et un runtime venant d'une crate. `async fn`, `.await` et les futures écrites
  à la main fonctionnent avec un exécuteur écrit dans la page, comme le montre `waiting.rs`.
- L'état entre les requêtes. Chaque requête démarre avec une mémoire neuve, un `static` retrouve donc
  sa valeur initiale. Un serveur natif la conserverait.
- Les crates autres que la bibliothèque standard. Et avec elles les scripts de build et les macros
  procédurales.
- Les fonctions externes autres que celles du tableau ci-dessus, l'assembleur en ligne, SIMD, `f16`,
  `f128`.
- La détection du comportement indéfini. Les vérifications propres à la bibliothèque pour les
  préconditions du code unsafe sont désactivées.
- Le texte écrit avec `print!` sans fin de ligne à la fin d'une requête est perdu.
- Une horloge qui ne recule jamais. `Instant` tire sa valeur de l'heure système.
- macOS. Rien de la 0.0.3 n'a tourné sur un Mac.

### Erreurs connues de la 0.0.3

Deux erreurs dans la redirection d'une adresse de dossier ont été trouvées après que le code de la
0.0.3 a été mesuré, pendant le travail sur la prochaine version, qui soumet l'analyseur HTTP au
fuzzing. Le fuzzer ne fait pas partie de la 0.0.3. Les deux erreurs existent depuis la 0.0.1, les deux
ont été reproduites avec la 0.0.3, et la prochaine version les corrige. Le serveur n'écoute que sur
`127.0.0.1`.

- **Un saut de ligne dans l'adresse atteint l'en-tête `Location`.** Une requête pour un dossier sans
  son `/` final reçoit une redirection qui répète l'adresse. Si l'adresse contient un saut de ligne
  brut, le reste de l'adresse devient une ligne d'en-tête à part entière : la ligne de requête
  `GET /blog?a<LF>Injected:1 HTTP/1.1` reçoit pour réponse `Location: /blog/?a` et une ligne suivante
  `Injected:1`. Un navigateur ne peut pas envoyer cette adresse, parce qu'il écrit `%0A` pour un saut
  de ligne. Un programme qui écrit lui-même la requête le peut.
- **`//blog` est redirigé vers `//blog/`** quand `blog` est un dossier du site, et un navigateur lit
  `//blog/` comme le nom d'un hôte.

### Erreurs de la 0.0.3 et leurs enseignements

- **Un nom retenu de mémoire au lieu d'être lu.** `String` a été recherché comme un diagnostic item,
  comme l'est le trait `ToString`. C'est un language item. Chaque page répondait que la bibliothèque
  standard n'avait pas de `String::as_str`. La règle existait déjà : les interfaces du compilateur se
  lisent, elles ne se retiennent pas de mémoire. Elle vaut aussi pour les attributs à l'intérieur de
  la bibliothèque.
- **La même mauvaise commande une seconde fois.** Un serveur resté en marche a de nouveau été arrêté
  d'après une partie de sa ligne de commande, une heure après que la règle qui l'interdit a été
  écrite. Règle, plus stricte : les scripts qui lancent un serveur pour une vérification gardent son
  numéro de processus et terminent exactement celui-là.
- **Une variable définie pour une seule commande.** Une vérification a lancé le serveur sans le
  dossier de cache des tests, et le serveur a commencé à préparer la bibliothèque standard dans le
  répertoire personnel. Règle : ce dont une vérification a besoin dans son environnement est défini
  dans le script qui lance le serveur, pas sur la ligne précédente.
- **Une constante censée être partagée.** Une `const` de type `OnceLock` est copiée à chaque
  utilisation, rien n'a donc jamais été partagé. Le compilateur avait averti. L'horloge n'a désormais
  plus besoin d'aucun état partagé.
- **Une largeur lue dans un nom.** Les résultats faux de `powf` et des fonctions sur `f32` venaient
  d'une seule ligne qui tirait la taille d'un nombre du nom de l'opération. La règle avait été écrite
  pour les dispositions en mémoire et n'a pas été appliquée ici. Règle : une taille vient du type, et
  un nom n'est jamais lu pour quelque chose que le type indique.
- **Listé comme non comparé, et laissé ainsi.** Ce journal des modifications disait que les fonctions
  mathématiques autres que `floor` et `sqrt` n'étaient pas encore comparées avec le Rust natif. La
  phrase était vraie, et la version attendait sa publication avec elle. Les comparer a pris une heure
  et a révélé trois erreurs. Règle : ce que l'interpréteur fournit lui-même est comparé avec le Rust
  natif avant qu'une version soit publiée. Une phrase qui dit que ce n'est pas comparé est une tâche,
  pas une description.
- **Une promesse sans test.** Le README dit que tout ce que Rusterpret ne sait pas exécuter est signalé
  et jamais exécuté de travers. Pour `f16` et `f128`, aucun test ne vérifiait cette phrase, et trois
  sortes d'opérations calculaient des nombres faux. Règle : une phrase du README qui promet un
  comportement a un test.
- **Une optimisation mesurée uniquement sur le cas pour lequel elle a été faite.** La réutilisation de
  la mémoire des requêtes a été vérifiée avec la plus petite page, et elle ne fonctionnait que pour ce
  genre de page. Règle : une mesure qui justifie une optimisation utilise des pages ordinaires.
- **Une comparaison avec un chiffre mesuré à fréquence réduite.** Le benchmark chronométrait le
  `fib(27)` natif trente fois juste après avoir attendu le serveur. Le processeur avait abaissé sa
  fréquence, l'exécution native prenait 1.1 ms au lieu de 0.6 ms, et le facteur face au Rust natif
  ressortait à 29 à 30. Il est de 57 à 66. Règle : le code natif est chronométré après avoir tourné un
  moment, et un chiffre dérivé qui a bonne allure est vérifié par rapport aux deux chiffres dont il
  provient.
- **Deux versions comparées de part et d'autre d'un redémarrage.** La machine a été redémarrée avec un
  nouveau noyau à 17:40. La même 0.0.2 a alors mis 19 à 29 pour cent de temps en plus pour une
  préparation qu'avant le redémarrage. Règle : deux versions ne sont comparées que si les deux ont été
  mesurées après le même démarrage de la machine, et la plus ancienne est mesurée de nouveau.
- **Des mesures perturbées par la seconde session du projet lui-même.** Trois exécutions du benchmark
  ont eu lieu pendant qu'une autre session du projet chargeait les 32 processeurs pour sa propre
  mesure. Elles ont été écartées. Règle : un script ne lance une exécution que lorsque la charge est
  faible et note la charge avant et après, et les sessions s'annoncent mutuellement les exécutions
  lourdes.
- **Un script de vérification qui a laissé son serveur derrière lui.** Un script pour les commandes du
  README lançait le serveur, et sortait sans l'arrêter quand une étape intermédiaire échouait. La
  vérification suivante aurait parlé à l'ancien serveur. Règle : un tel script arrête son serveur sur
  chaque chemin de sortie.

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

- L'installeur en une ligne du README, récupéré sur GitHub, a installé `rusterpret` 0.0.1 depuis crates.io dans un répertoire vide (`--root`). La toolchain était déjà sur la machine. L'exécution complète a pris 7 secondes, la compilation 5.4 secondes. La commande installée a servi un nouveau `hello.rs` : `42`, puis `48` après avoir remplacé `6 * 7` par `6 * 8`. Elle a aussi servi `examples/site/` : la page d'accueil avec `21 doubled is 42.`, et `42` pour `/double?x=21`.
- Sur une machine sans Rust, simulée par un répertoire personnel vide et un environnement minimal : la même ligne a installé rustup 1.29.3, puis la toolchain (1.0 GB), dont rustup a fait la toolchain par défaut, puis `rusterpret` 0.0.1. 113 secondes au total, surtout le téléchargement, 6.1 secondes pour la compilation. Un nouveau zsh dans ce répertoire personnel a trouvé `rusterpret`, et `hello.rs` a répondu `42`, puis `48`.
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
