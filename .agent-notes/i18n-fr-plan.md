# Plan de tâches — Traductions françaises WinRust

## Objectif

Compléter les traductions françaises des 27 catalogues, puis les injecter dans les chaînes Rust réellement utilisées (`fr:` dans les macros et `src/installer_fr.rs`). Réussite : catalogues cohérents et complets, placeholders conservés, injection reproductible et idempotente avec `--dry-run`, validations Python et `--check` réussies, puis `cargo check --target x86_64-pc-windows-msvc` réussi sur un environnement équipé. Aucun changement d’architecture i18n.

## Source du cadrage

Décisions validées : les JSON seuls ne sont pas lus à l’exécution ; conserver les bras français inline et `src/installer_fr.rs`, ajouter une injection scriptée ; les textes partagés doivent avoir une traduction cohérente sous `--check`. Le glossaire T2 doit être soumis à validation avant toute traduction. `cargo test` n’est pas retenu localement.

## Budget de contexte global

Une tâche de traduction traite un petit lot cohérent, sans charger tout le dépôt. Sources ciblées définies par `scripts/i18n_catalog.py` et fichiers `translations/catalog/<composant>/<domaine>.json`; charger le glossaire, les tests et le script d’injection seulement quand nécessaires. Préserver les changements préexistants non liés, en particulier `plugins/rust-search/src/bin/rs-launcher.rs`. Les occurrences répétées entre catalogues sont intentionnelles.

## Suivi

| ID | Titre | Dépend de | Statut |
| --- | --- | --- | --- |
| T1 | Baseline et état initial | — | [x] |
| T2 | Glossaire français | T1 | [x] |
| T3 | Validateur de placeholders | T2 | [x] |
| T4 | Injection idempotente dans Rust | T3 | [x] |
| T5 | Traduire l’installeur — UI et installation | T4 | [x] |
| T6 | Traduire l’installeur — CLI | T5 | [x] |
| T7 | Traduire topbar | T6 | [x] |
| T8 | Traduire rtaskmgr — dessin et application | T7 | [x] |
| T9 | Traduire rtaskmgr — modèle, boost et divers | T8 | [x] |
| T10 | Traduire rust-settings — principal et réseau | T9 | [x] |
| T11 | Traduire rust-settings — système | T10 | [x] |
| T12 | Traduire rust-search | T11 | [x] |
| T13 | Traduire rust-explorer | T12 | [x] |
| T14 | Traduire debloat, rs-du et purge | T13 | [x] |
| T15 | Traduire photoview et wiztree | T14 | [x] |
| T16 | Revue globale et cohérence des catalogues | T15 | [x] |
| T17 | Injecter et vérifier toutes les sources Rust | T16 | [x] |
| T18 | Vérification finale Windows/MSVC | T17 | [x] |
| T19 | Documentation et clôture | T18 | [x] |

## Détail des tâches

### T1 — Baseline et état initial
- **Objectif :** consigner les contrôles avant traduction, sans modifier les sources.
- **Périmètre :** catalogues, tests, état Git et disponibilité de Cargo.
- **Hors périmètre :** toute édition ou génération.
- **Dépend de :** —
- **Critères d’acceptation :** `--check` réussi ; tests Python réussis ; branche et changements préexistants relevés ; disponibilité de Cargo et limites d’environnement consignées.
- **Vérification :** `python3 -B scripts/i18n_catalog.py --check && python3 -B -m unittest discover -s tests -v`; `cargo check --target x86_64-pc-windows-msvc` dans un shell Nix avec `gcc` et `llvm`.
- **Précondition locale :** ajouter `~/.cargo/bin` au `PATH` ; entrer dans `nix shell nixpkgs#gcc nixpkgs#llvm` pour disposer de `cc` et `llvm-rc`.
- **Budget indicatif :** petit.

### T2 — Glossaire français
- **Objectif :** établir les choix terminologiques communs avant les traductions.
- **Périmètre :** `.agent-notes/i18n-fr-glossary.md` et termes du produit/UI.
- **Hors périmètre :** modifier catalogues ou sources.
- **Dépend de :** T1.
- **Critères d’acceptation :** termes, variantes à éviter et règles de ton documentés ; glossaire soumis à validation et approuvé avant T3–T15.
- **Vérification :** revue humaine et décision consignée ici.
- **Décision :** glossaire `.agent-notes/i18n-fr-glossary.md` approuvé par l’utilisateur le 2026-11-12 ; T2 terminée.
- **Budget indicatif :** petit à moyen.

### T3 — Validateur de placeholders
- **Objectif :** détecter toute perte ou altération des marqueurs de formatage.
- **Périmètre :** tests et utilitaire de validation Python dans `scripts/`.
- **Hors périmètre :** traduction et injection.
- **Dépend de :** T2 (glossaire approuvé).
- **Critères d’acceptation :** formes présentes (`{}`, `{name}`, `{0}`, etc.) prises en charge ; erreurs explicites ; tests positifs/négatifs ; vérification des chaînes traduites et anglaises.
- **Vérification :** `python3 -B -m unittest discover -s tests -v`.
- **Budget indicatif :** moyen.

### T4 — Injection idempotente dans Rust
- **Objectif :** propager les traductions validées des catalogues aux sources compilées.
- **Périmètre :** script d’injection dans `scripts/`, tests, macros `t!`/`tf!` concernées et `src/installer_fr.rs`.
- **Hors périmètre :** changement d’architecture ou suppression du fallback anglais.
- **Dépend de :** T3.
- **Critères d’acceptation :** `--dry-run` sans écriture ; mise à jour déterministe des deux formes ; second `--update` sans diff ; aucune traduction divergente écrasée silencieusement ; tests d’idempotence et de conflit.
- **Vérification :** tests Python, diff après deux exécutions `--update` et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen à grand.


### T5 — Traduire l’installeur — UI et installation
- **Objectif :** compléter les catalogues `installer/ui` et `installer/install`.
- **Périmètre :** ces deux JSON seulement.
- **Hors périmètre :** autres domaines et injection globale.
- **Dépend de :** T4.
- **Critères d’acceptation :** aucune traduction vide/manquante ; placeholders conservés ; terminologie conforme au glossaire ; doublons cohérents.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen.

### T6 — Traduire l’installeur — CLI
- **Objectif :** compléter `installer/cli`.
- **Périmètre :** `translations/catalog/installer/cli.json`.
- **Hors périmètre :** autres domaines.
- **Dépend de :** T5.
- **Critères d’acceptation :** catalogue complet ; commandes, options et noms propres inchangés ; placeholders valides ; textes partagés cohérents.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** petit à moyen.

### T7 — Traduire topbar
- **Objectif :** compléter `topbar/fly`, `settings`, `main` et `divers`.
- **Périmètre :** quatre JSON topbar.
- **Hors périmètre :** code de comportement.
- **Dépend de :** T6.
- **Critères d’acceptation :** aucune entrée française vide ; placeholders, raccourcis et libellés système préservés ; cohérence entre domaines.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen.

### T8 — Traduire rtaskmgr — dessin et application
- **Objectif :** compléter `rtaskmgr-win32/draw` et `app`.
- **Périmètre :** deux JSON du gestionnaire des tâches.
- **Hors périmètre :** logique/UI Rust.
- **Dépend de :** T7.
- **Critères d’acceptation :** catalogues complets, vocabulaire cohérent, placeholders et termes techniques intacts.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen.

### T9 — Traduire rtaskmgr — modèle, boost et divers
- **Objectif :** compléter `rtaskmgr-win32/model`, `boost` et `divers`.
- **Périmètre :** trois JSON restants de rtaskmgr.
- **Hors périmètre :** autres composants.
- **Dépend de :** T8.
- **Critères d’acceptation :** catalogues complets ; termes harmonisés avec T8 ; variables, unités, noms de processus et commandes conservés.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen.

### T10 — Traduire rust-settings — principal et réseau
- **Objectif :** compléter `rust-settings/main` et `network`.
- **Périmètre :** deux JSON rust-settings.
- **Hors périmètre :** changements de fonctionnalités/réseau.
- **Dépend de :** T9.
- **Critères d’acceptation :** entrées complètes ; termes réseau homogènes ; protocoles, unités et placeholders intacts.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen.

### T11 — Traduire rust-settings — système
- **Objectif :** compléter `rust-settings/system` et harmoniser avec T10.
- **Périmètre :** `translations/catalog/rust-settings/system.json`.
- **Hors périmètre :** autres composants.
- **Dépend de :** T10.
- **Critères d’acceptation :** catalogue complet ; termes Windows/audio/alimentation cohérents ; placeholders conservés.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen.

### T12 — Traduire rust-search
- **Objectif :** compléter `rust-search/launcher`, `script` et `store`.
- **Périmètre :** trois JSON rust-search.
- **Hors périmètre :** modifications du launcher, notamment le diff préexistant.
- **Dépend de :** T11.
- **Critères d’acceptation :** catalogues complets ; syntaxes, noms de commandes/raccourcis et placeholders intacts ; changements préexistants préservés.
- **Vérification :** validateur, `python3 -B scripts/i18n_catalog.py --check` et revue `git diff -- plugins/rust-search/src/bin/rs-launcher.rs`.
- **Budget indicatif :** moyen.

### T13 — Traduire rust-explorer
- **Objectif :** compléter `rust-explorer/main`, `divers` et `ui`.
- **Périmètre :** trois JSON rust-explorer.
- **Hors périmètre :** changements de comportement.
- **Dépend de :** T12.
- **Critères d’acceptation :** catalogues complets ; vocabulaire uniforme ; raccourcis, chemins, variables et placeholders intacts.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen.

### T14 — Traduire debloat, rs-du et purge
- **Objectif :** compléter `debloat/apps`, `rs-du/clean`, `rs-du/divers` et `purge/apps`.
- **Périmètre :** quatre JSON utilitaires.
- **Hors périmètre :** altérer le sens des avertissements ou les actions des outils.
- **Dépend de :** T13.
- **Critères d’acceptation :** catalogues complets ; avertissements réversibles/irréversibles non ambigus ; commandes, noms de produits et placeholders conservés.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** moyen.

### T15 — Traduire photoview et wiztree
- **Objectif :** compléter `photoview/viewer` et `wiztree/tree`.
- **Périmètre :** deux JSON restants.
- **Hors périmètre :** autres domaines.
- **Dépend de :** T14.
- **Critères d’acceptation :** toutes les entrées des 27 catalogues disposent d’une traduction non vide ; placeholders conservés ; glossaire respecté.
- **Vérification :** validateur et `python3 -B scripts/i18n_catalog.py --check`.
- **Budget indicatif :** petit.

### T16 — Revue globale et cohérence des catalogues
- **Objectif :** éliminer contradictions et lacunes avant génération Rust.
- **Périmètre :** 27 catalogues et résultats du validateur.
- **Hors périmètre :** réécrire les traductions validées sans motif.
- **Dépend de :** T15.
- **Critères d’acceptation :** aucun champ français vide ; textes anglais répétés traduits identiquement ; placeholders exacts ; erreurs de registre/orthographe corrigées.
- **Vérification :** `python3 -B scripts/i18n_catalog.py --check`, tests Python et validateur global.
- **Budget indicatif :** moyen.

### T17 — Injecter et vérifier toutes les sources Rust
- **Objectif :** rendre les traductions effectives dans les exécutables par injection depuis les catalogues.
- **Périmètre :** script d’injection, sources avec macros `fr:` et `src/installer_fr.rs`.
- **Hors périmètre :** refonte i18n et changements fonctionnels.
- **Dépend de :** T16.
- **Critères d’acceptation :** `--dry-run` ne modifie rien ; `--update` injecte tout ; second passage sans diff ; `--check` passe ; diff limité aux changements attendus et modifications antérieures intactes.
- **Vérification :** tests Python ; diff avant/après deux `--update` ; `python3 -B scripts/i18n_catalog.py --check`; revue `git diff`.
- **Budget indicatif :** grand.

### T18 — Vérification finale Windows/MSVC
- **Objectif :** vérifier les sources générées avec la cible Rust réelle du projet.
- **Périmètre :** workspace et contrôles i18n.
- **Hors périmètre :** `cargo test` local non retenu.
- **Dépend de :** T17.
- **Critères d’acceptation :** `cargo check --target x86_64-pc-windows-msvc`, tests Python, `--check`, placeholders et idempotence réussis ; échecs dus à l’environnement signalés explicitement.
- **Vérification :** exécuter ces contrôles dans un environnement avec toolchain MSVC.
- **Budget indicatif :** grand.

### T19 — Documentation et clôture
- **Objectif :** documenter l’usage et l’état final du flux de traduction.
- **Périmètre :** README pertinent et `.agent-notes/`.
- **Hors périmètre :** changements fonctionnels non nécessaires.
- **Dépend de :** T18.
- **Critères d’acceptation :** commandes d’extraction/vérification/injection documentées ; bilan final des lots et résultats ; arbre Git contrôlé sans incorporer par erreur les changements préexistants.
- **Vérification :** relecture des docs, contrôles i18n et `git status --short`.
- **Budget indicatif :** petit.

## Baseline T1 — 2026-11-12

- Branche : `feat/i18n-fr` (non protégée). Changements préexistants repérés dans `README.md`, `common/src/lib.rs`, `plugins/rust-search/src/bin/rs-launcher.rs`, `src/cli.rs`, `src/main.rs`, `src/ui.rs`, `scripts/i18n_catalog.py`, `src/installer_fr.rs`, `tests/` et `translations/` ; préservés.
- `python3 -B scripts/i18n_catalog.py --list` : 27 catalogues, 1 391 occurrences, 1 290 textes anglais distincts.
- `python3 -B scripts/i18n_catalog.py --check` : réussi, catalogues à jour.
- `python3 -B -m unittest discover -s tests -v` : 10 tests réussis.
- Inventaire des JSON : 127 occurrences déjà traduites, 1 264 sans français non vide. Le chiffre de 116 dans `.agent-notes/handoff.md` ne correspond pas à cet inventaire ; revalider le périmètre des métriques lors de T16.
- `cargo` / `rustc` 1.100.1 sont disponibles dans le toolchain stable (`~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin`). Liens d’accès créés dans `~/.cargo/bin` pour `cargo`, `rustc`, `rustdoc`, `rust-gdb` et `rust-lldb`; `~/.cargo/bin` ajouté au `PATH` de `~/.bashrc` et `~/.profile`. Aucun installateur rustup ajouté.
- `cargo check --target x86_64-pc-windows-msvc` : réussi dans `nix shell nixpkgs#gcc nixpkgs#llvm`, avec `cc` (gcc-wrapper-15.3.0) et `llvm-rc` (LLVM 21.1.8). Sortie complète conservée dans `/tmp/winrust-cargo-check-msvc.log`. Deux avertissements du build script `plugin-launcher` signalent « GNU compiler is not supported for this target » ; le check s’est néanmoins terminé avec `Finished dev profile`.
- `python3 -B scripts/i18n_catalog.py --check` : réussi (`All translation catalogs are up to date`). `python3 -B -m unittest discover -s tests -v` : 10 tests réussis.
- Aucun fichier source ni catalogue modifié pendant T1 ; seule la note de plan a été actualisée pour corriger l’état Cargo et documenter les préconditions d’environnement.

## Bilan final

- 27 catalogues, 1 391 entrées et 1 290 textes anglais distincts ; aucune traduction française vide.
- Injection de 1 391 traductions dans 58 sources Rust ; 177 clés uniques pour l’installeur.
- 31 tests Python réussis ; validation catalogue, typographie, placeholders et dry-run idempotent réussis.
- `cargo check --target x86_64-pc-windows-msvc` réussi ; les deux avertissements indiquant que GNU n’est pas supporté pour MSVC sont connus et n’empêchent pas la compilation.
- T1–T19 terminées ; `cargo test` local reste hors périmètre conformément à la décision T1.


- 2026-11-12 — T18 terminée : `cargo check --target x86_64-pc-windows-msvc` réussi (code 0) dans un shell Nix `gcc` + `llvm` ; deux avertissements habituels du build script signalent que GNU n’est pas supporté pour cette cible. `i18n_catalog.py --check`, `i18n_typography.py --check`, 31 tests Python, dry-run d’injection (0 fichier à changer, 0 conflit) et `git diff --check` réussis.
- 2026-11-12 — T19 terminée : README complété avec les étapes d’extraction, traduction, validation des placeholders/typographie, injection idempotente et contrôle MSVC ; Layout et carte du dépôt actualisés. Plan clos, bilan transmis dans la passation.

## Journal

- 2026-11-12 — Plan T1–T19 créé ; baseline initiale effectuée sans toucher aux sources. T1 complétée après configuration du PATH Rust utilisateur et lancement réussi du check Windows/MSVC dans un shell Nix éphémère (`gcc` + `llvm`).
- 2026-11-12 — Glossaire français rédigé dans `.agent-notes/i18n-fr-glossary.md`, soumis à l’utilisateur et approuvé ; T2 terminée. Prochaine action : T3, validateur de placeholders.
- 2026-11-12 — T3 terminée : ajout de `scripts/i18n_placeholders.py` et intégration des invariants au `--check` catalogue. Placeholders implicites, nommés et positionnels validés, réordonnancement accepté, accolades Rust échappées ignorées; erreurs de perte/altération/syntaxe couvertes par tests.
- 2026-11-12 — T4 terminée : ajout de `scripts/i18n_inject.py` (`--dry-run`, `--update`, `--force`), bras `fr:` manquants dans `t!`/`tf!` et injection dans `src/installer_fr.rs`. Conflits conservés et rapportés sans `--force`; injection idempotente. 18 tests Python, check catalogue, dry-run vide, `git diff --check`, `cargo check --tests --target x86_64-pc-windows-msvc --package winrust-common` et check complet Windows/MSVC réussis (avertissements GNU habituels du build plugin-launcher).

- 2026-11-12 — T5/T6 terminées : complétion des 3 entrées UI, 49 entrées installation et 8 entrées CLI de l’installeur. Placeholders, espace initial et retours à la ligne `\\n\\n` conservés. `i18n_catalog.py --check` réussi ; 18 tests Python réussis ; aucun champ français vide dans les trois catalogues ; `git diff --check` réussi. Le `i18n_inject.py --dry-run` ne signale aucun conflit, mais propose 12 fichiers Rust à mettre à jour ; aucune source Rust n’a été modifiée, conformément au périmètre de cette tâche.
- 2026-11-12 — T7 terminée : traduction française des 239 entrées des catalogues topbar `fly`, `settings`, `main` et `divers`. Dans `plugins/topbar/src/fly.rs`, la chaîne d’état réseau `Open` a été précisée en `Open network` pour la distinguer de l’action `Open` (« Ouvrir ») ; `topbar/fly` a été régénéré sans perte d’entrée (99). Placeholders, retours `\\n`, raccourcis et cohérence des libellés répétés préservés. Vérifications réussies : `i18n_catalog.py --check`, 18 tests Python, aucun champ français vide sur les 239 entrées, `git diff --check`. Le dry-run d’injection ne signale aucun conflit, mais propose 19 fichiers Rust ; aucune injection n’a été faite (hors périmètre T7).


- 2026-11-12 — T8 terminée : traduction de `rtaskmgr-win32/app` (82 entrées) et `draw` (102 entrées). Choix « Speed » → « Vitesse » appliqué ; « Enabled/Disabled » harmonisés avec les autres catalogues sur « Activé/Désactivé ». Vérifications : `i18n_catalog.py --check`, 18 tests Python, aucun champ français vide, dry-run d’injection sans conflit (22 fichiers candidats à ce stade), `git diff --check`. Aucun Rust injecté. Commit `041c5e2` (`feat(i18n): translate rtaskmgr app and drawing catalogs`).
- 2026-11-12 — T9 terminée : traduction de `rtaskmgr-win32/model` (64 entrées, « État » conservé), `boost` (63) et `divers` (35). Cohérence inter-catalogues rétablie pour « Enabled », « Disabled » et « Normal ». Vérifications : `i18n_catalog.py --check`, 18 tests Python, aucun champ français vide dans les cinq catalogues rtaskmgr, dry-run d’injection sans conflit (30 fichiers candidats), `git diff --check`. Aucun Rust injecté. Commit `e5e8466` (`feat(i18n): translate rtaskmgr model and boost catalogs`).
- 2026-11-12 — T10 terminée : traduction des 160 entrées jusque-là sans français de `rust-settings/main` et des 33 entrées de `network` ; les 4 traductions déjà présentes dans `main` ont été préservées. Choix harmonisés : « écran », « Éclairage nocturne », « Point d’accès mobile », « Réseau ouvert », « Connecté/Déconnecté » ; débits exprimés en Mbit/s et Gbit/s. Vérifications : `i18n_catalog.py --check`, 18 tests Python, 0 entrée française vide et 0 erreur de placeholders dans les deux catalogues, dry-run sans conflit (35 fichiers Rust candidats), `git diff --check`. Aucun Rust injecté. Commit `e4e85b9` (`feat(i18n): translate rust-settings main and network catalogs`).
- 2026-11-12 — T11 terminée : traduction des 24 entrées de `rust-settings/system`, avec les unités et placeholders inchangés et la terminologie harmonisée avec T10. Vérifications : `i18n_catalog.py --check`, 18 tests Python, 0 entrée française vide et 0 erreur de placeholders, dry-run sans conflit (40 fichiers Rust candidats), `git diff --check`. Aucun Rust injecté. Commit `fc45f2f` (`feat(i18n): translate rust-settings system catalog`). Après les deux lots : `main` 164/164, `network` 33/33 et `system` 24/24 entrées traduites ; contrôle catalogue global réussi.
- 2026-11-12 — T12/T13 terminées : traduction des 116 entrées rust-search (`launcher`, `script`, `store`) et 115 entrées rust-explorer (`main`, `divers`, `ui`), soit 231 entrées sans français vide. « Copy » est harmonisé sur « Copie » entre catalogues. Le premier `--check` a révélé que le validateur traitait `{ ... }` dans l’exemple de syntaxe `every 5.min { ... }` comme un placeholder ; test ajouté en rouge puis correctif ciblé dans `scripts/i18n_placeholders.py`. Vérifications finales : `i18n_catalog.py --check` réussi, 19 tests Python réussis, 231 entrées et leurs placeholders vérifiés, `git diff --check` réussi. Aucun code Rust injecté.
- 2026-11-12 — T14/T15 terminées : traduction de 97 entrées `debloat/apps`, 48 `rs-du/clean`, 5 `rs-du/divers`, 21 `purge/apps`, 3 `photoview/viewer` et 3 `wiztree/tree` (177 au total). Terminologie et avertissements d’opérations irréversibles conformes au glossaire ; commandes, placeholders et sauts de ligne préservés. Vérifications : `i18n_catalog.py --check` réussi, 19 tests Python réussis, aucun champ français vide dans ces six catalogues, `git diff --check` réussi. Le dry-run d’injection signale 56 fichiers Rust candidats et aucun conflit ; aucune source Rust injectée, conformément au périmètre.
- 2026-11-12 — T16 terminée : revue globale des 27 catalogues (1 391 entrées, 1 290 textes anglais distincts), aucun champ français vide. Ajout de la normalisation canonique U+00A0 avant `: ; ! ? » › %` et après `« ‹`, hors `%VAR%`, spécificateurs Rust et heures ; validation intégrée à `--check`, commande `scripts/i18n_typography.py` et tests. 332 valeurs françaises harmonisées (incluant les 15 littéraux préexistants relevés) ; corrections de deux `\\n` erronés dans `topbar/divers` et « Microphone coupé ». Check catalogues/typographie et 28 tests réussis. Commit T16 `chore(i18n): normalize French catalog typography`.
- 2026-11-12 — T17 terminée : injection de 1 391 traductions dans 58 sources Rust, sans conflit ; `--dry-run` final = 0 fichier. Normalisation synchronisée dans les 15 littéraux préexistants et `src/installer_fr.rs` ; 177 bras d’installeur uniques. Tests Python (31), checks catalogues/typographie, `git diff --check` et `cargo check --target x86_64-pc-windows-msvc` réussis. Seuls les deux avertissements usuels indiquent que le compilateur GNU n’est pas supporté pour la cible MSVC. Commit `feat(i18n): inject French translations into Rust sources`.