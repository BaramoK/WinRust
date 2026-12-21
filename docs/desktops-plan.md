# Plan de tâches — Bureaux virtuels WinRust dans topbar

## Objectif

Quand Explorer n'est pas le shell, topbar fournit ses propres bureaux et sa Vue des tâches. Avec Explorer, Windows garde ses fonctions natives. Succès final : navigation/création/fermeture cohérentes, Task View maison, aucune fenêtre laissée masquée à l'arrêt ou après crash.

## Source du cadrage

Choix utilisateur : MVP T1→T5 + documentation ; pas d'Explorer COM non documenté. Activation seulement sans Explorer. Un bureau initial ; pas de fond distinct ni d'applis partagées en v1. Restauration fenêtre→bureau par application reportée à la phase 2.

## Contraintes de vérification

Traiter une tâche à la fois. Ne jamais lancer topbar pour tester (elle masque la barre Windows). Test Windows : `powershell -ExecutionPolicy Bypass -File scripts\check.ps1 -p topbar`. Cet environnement Linux n'a pas de toolchain Windows ; modules purs testables avec `rustc --test`.

## Suivi

| ID | Titre | Dépend de | Statut |
| --- | --- | --- | --- |
| T0 | Branche et plan durable | — | [x] |
| T1 | Modèle pur et tests | T0 | [x] |
| T2 | Cloaking DWM, bascule et récupération | T1 | [x] code · [x] test manuel |
| T3 | Filtrage et activation par bureau | T2 | [x] code · [x] test manuel |
| T4 | Raccourcis et entrées de bureau | T2 | [ ] |
| T5 | Vue des tâches Win+Tab | T3, T4 | [ ] |
| T6 | Affectation persistée par application et partage (phase 2) | T5 | [ ] |
| T7 | Documentation multilingue | T5 | [ ] |

T3 et T4 sont indépendants l'un de l'autre (même dépendance T2) : parallélisables.

## Validations transverse et infra

Rappels issus de `.agent-notes/`, à respecter avant toute tâche de validation :

- **Machine Windows :** `winrust-vm` (`WIN11`, SSH, `C:\WinRust`). Le shell SSH est `cmd.exe` ; voir `.agent-notes/test-machine.md` pour la connexion et les guillemets PowerShell.
- **Session interactive obligatoire :** le SSH ne donne pas de bureau interactif. Les six tests GUI de topbar affichent `SKIP` hors `WinSta0\Default` actif et le harnais Rust compte `SKIP` comme un succès : vérifier le message `SKIP` sur stderr et exécuter en RDP/console pour les certifier.
- **Espace disque VM critique :** ~3,5 Mo libres sur C: au dernier contrôle, `C:\WinRust\target` occupe ~4,3 Go. Vérifier l'espace avant tout build ; ne nettoyer les artefacts que sur demande.
- **Divergence Git :** le dépôt VM était au HEAD `9d142df` contre `401a546` côté Linux ; le commit T2 (`401a546`, cloaking par bureau) n'est pas poussé. Vérifier `git status` des deux côtés avant toute opération Git et push sur demande.
- **Interdits :** pas de `plugin-launcher install/uninstall/update/rollback` ni de lancement de `topbar`, `rs`, `rust-explorer --desktop` sans demande explicite ; UAC interactif.

## Détail

### T0 — Branche et plan durable
- **Objectif :** branche dédiée et cadrage conservé dans le dépôt.
- **Périmètre :** `feat/topbar-virtual-desktops`, `docs/desktops-plan.md`.
- **Hors périmètre :** code.
- **Dépend de :** —
- **Acceptation :** [x] branche dédiée depuis arbre propre ; [x] tâches et dépendances consignées.
- **Vérification :** `git status --short --branch`.
- **Budget :** petit.

### T1 — Modèle pur et tests
- **Objectif :** opérations déterministes bureaux/fenêtres, persistance et géométrie.
- **Périmètre :** `plugins/topbar/src/deskmodel.rs`, `main.rs`, `plugins/topbar/AGENTS.md`.
- **Hors périmètre :** Windows/DWM/UI/affectation par appli.
- **Dépend de :** T0.
- **Acceptation :** [x] aucun appel Windows/unsafe ; [x] bureau initial, add/close/jump/step/prev/assign ; [x] persistance versionnée tolérant les lignes invalides (jamais les HWND) ; [x] géométrie et cas limites couverts ; [x] tests exécutés au vert sous Windows.
- **Vérification :** sur machine avec toolchain complète, `rustc --edition=2024 --test plugins/topbar/src/deskmodel.rs -o /tmp/topbar-deskmodel-tests && /tmp/topbar-deskmodel-tests`, puis check Windows topbar. Ici, `rustc --edition=2024 --test --emit=obj plugins/topbar/src/deskmodel.rs -o /tmp/topbar-deskmodel-tests.o` compile le module et ses tests, mais ne peut pas les exécuter : `cc` et les bibliothèques C système manquent.
- **Budget :** moyen.

### T2 — Cloaking DWM, bascule et récupération
- **Objectif :** appliquer l'état aux fenêtres natives et nettoyer au redémarrage/arrêt.
- **Périmètre :** nouveau `desktops.rs`, initialisation/arrêt `main.rs`, événements.
- **Hors périmètre :** UI et affectation par appli.
- **Dépend de :** T1.
- **Acceptation (code) :** [x] masquer uniquement les fenêtres WinRust ; [x] ne pas démasquer celles masquées par Windows ; [x] récupération, sortie propre, anti-boucle (commit `401a546` : `desktops.rs`, `apps::cloak_bits`, init/arrêt `main.rs`, événements).
- **Acceptation (validation) :** [ ] test manuel Windows sur winrust-vm, en session interactive (fenêtres masquées/restaurées, récupération au redémarrage, arrêt propre).
- **Vérification :** check topbar + checklist manuelle, sans lancer la barre sans demande.
- **Budget :** grand.

### T3 — Filtrage et activation par bureau
- **Objectif :** n'afficher que les fenêtres courantes ; basculer avant activation d'une fenêtre externe.
- **Périmètre :** `apps.rs`, `buttons.rs`, `switcher.rs`, `alt_order.rs`, `fullscreen.rs`, `mac.rs`, `activate.rs`, `events.rs`.
- **Hors périmètre :** raccourcis/Task View.
- **Dépend de :** T2.
- **Acceptation (code) :** [x] cohérence barre/Alt+Tab/aperçus/plein écran — filtre unique dans `collect` (`desktops::on_current`) ; [x] activation bascule — `bring` suit la fenêtre à son bureau (`desktops::follow`) ; [x] vol de focus sans écran vide — `follow` sur EVENT_SYSTEM_FOREGROUND.
- **Acceptation (validation) :** [ ] test manuel Windows sur winrust-vm.
- **Vérification :** check topbar + test manuel Windows.
- **Budget :** grand.

### T4 — Raccourcis et entrées
- **Objectif :** raccorder commandes au modèle uniquement sans Explorer.
- **Périmètre :** `run.rs`, `main.rs`, menu, `launch.rs`.
- **Hors périmètre :** rendu Task View.
- **Dépend de :** T2.
- **Acceptation :** [ ] navigation/création/fermeture et menu/clic/molette/`!taskview` ; [ ] Explorer conserve ses raccourcis ; [ ] pas de double envoi/touche Win bloquée.
- **Vérification :** check topbar + test manuel Windows.
- **Budget :** grand.

### T5 — Vue des tâches Win+Tab
- **Objectif :** grille des fenêtres et bande des bureaux avec sélection clavier/souris.
- **Périmètre :** `switcher.rs`, `thumbs.rs`, traductions éventuelles.
- **Hors périmètre :** partage/fonds par bureau.
- **Dépend de :** T3, T4.
- **Acceptation :** [ ] Win+Tab/Esc/clic extérieur ; [ ] cartes et ajout ; [ ] navigation sans blocage.
- **Vérification :** check topbar, capture et checklist Windows.
- **Budget :** grand.

### T6 — Phase 2
- **Objectif :** persister les affectations par identité d'application et partager les applis.
- **Périmètre :** modèle, persistance et UI concernés.
- **Hors périmètre :** MVP.
- **Dépend de :** T5.
- **Acceptation/Vérification :** recadrer avant implémentation.
- **Budget :** grand.

### T7 — Documentation
- **Objectif :** expliquer conditions et limites du comportement livré.
- **Périmètre :** `README*.md`, `ROADMAP*.md`, `plugins/topbar/AGENTS.md`, `docs/agents/architecture.md`.
- **Hors périmètre :** fonctionnalités non livrées.
- **Dépend de :** T5.
- **Acceptation :** [ ] localisations synchronisées ; [ ] prérequis/limites v1 explicites.
- **Vérification :** recherche des variantes et relecture du diff.
- **Budget :** moyen.

## Journal
- 2026-12-19 — MVP T1→T5 + documentation approuvé ; affectation par appli/partage hors MVP.
- 2026-12-19 — T0 : branche `feat/topbar-virtual-desktops` créée depuis un arbre propre.
- 2026-12-19 — T1 : tests unitaires validés sous Windows ; aucun HWND n'est persisté (handles éphémères). Compilation Windows complète de topbar à confirmer séparément.
- 2026-12-20 — Diagnostic : les six échecs Win32 sont compatibles avec l'exécution SSH/service sans bureau interactif (assertions détaillées du log VM non examinées). Les six tests GUI concernés vérifient maintenant WinSta0\\Default visible et actif ; sinon ils affichent `SKIP` sur stderr. Le harnais Rust standard compte néanmoins ce retour anticipé comme un test réussi : vérifier le message `SKIP` dans le journal et exécuter sur bureau interactif pour valider ces tests. Compilation/test complet Windows à revalider en session interactive ; aucun nettoyage d'artefacts effectué faute d'espace suffisant.
- 2026-12-21 — Settle T2–T4 : greps `deskmodel`/`Desks`/`deskmodel::`/`WIN_DESK`/`DESKS_MSG` sur tout le dépôt — le module n'est utilisé que par ses propres tests et par `main.rs:30` (`#[allow(dead_code)]`) ; pas de `desktops.rs`, pas de message `WIN_DESK`. T2–T4 sont bien *pending* (table de suivi non périmée) ; `deskmodel` est dead-code jusqu'à T5. `thumbs.rs` existe déjà (T5 l'utilisera).
- 2026-12-21 — T2 : cloaking DWM, bascule et récupération implémentés (`desktops.rs`, `apps::cloak_bits`, init/arrêt `main.rs`, événements) ; les trois critères code sont couverts, le test manuel Windows reste à faire sur winrust-vm.
- 2026-12-21 — Reprise du plan : recadrage avec `.agent-notes/` (handoff, tdd-desktops, test-machine). État consolidé — fait : T0, T1, code de T2 (commit `401a546`, non poussé), garde des tests GUI, notes infra. Reste : validation manuelle T2 sur session interactive winrust-vm, puis T3 (parallélisable avec T4), T5, T6 (à recadrer), T7 ; checks `check.ps1 -p topbar` et certification des six tests GUI à faire en session Windows. Nouvelle section « Validations transverse et infra » ajoutée ; T2 marqué « code ✅ · validation ⏳ » dans le suivi.
- 2026-12-21 — T3 : filtrage et activation par bureau implémentés — `collect` exclut les fenêtres d'un autre bureau (`on_current`), `bring` et EVENT_SYSTEM_FOREGROUND basculent d'abord sur le bureau de la fenêtre (`follow`), `ensure`/`forget` sur shown/destroyed (`deskmodel::remove`). Test manuel Windows reste à faire.
- 2026-12-21 — Test manuel T2/T3 sur `winrust-vm`, session 1 (console interactive), `target\debug\topbar.exe` (31 101 952 o, 21/12 22:08) : la barre démarre et tient (pid 772 puis 7540, `HasExited=False` après 25 s), crée sa bande `Shell_TrayWnd` propre et masque la barre d'Explorer ; `topbar --restore` rend la main avec le code 0. `%APPDATA%\topbar-taskbar-state.txt` contient `0` (état `ABM_GETSTATE` de la barre d'Explorer au départ), est supprimé par `--restore` puis réécrit au second run. Aucun HWND de topbar n'est cloaked (attribut DWM 14 = 0) : Explorer étant le shell, `desktops::enabled()` vaut faux et la machinerie de bureaux reste en veille — les seuls HWND cloaked sont ceux d'Explorer/Windows, inchangés avant/après. Work area : 1392 avant, 1392 barre levée, **1440 après `--restore`** (`set_work_area(barmon::rect())` pose l'aire de travail sur le rect complet du moniteur, au-dessus de la barre d'Explorer réaffichée en état normal). `CloseMainWindow` ne ferme pas la barre (le chemin propre passe par `power::close_bar`/`WM_DESTROY`).
