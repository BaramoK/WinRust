# Carte du dépôt — WinRust

> Générée par le skill `repo-cartography`. À lire en premier sur une nouvelle
> tâche, à mettre à jour (pas à reconstruire) quand le dépôt change.
> Dernière mise à jour : 2026-11-12

## Objectif

Remplacer des composants Windows (barre des tâches, Explorateur, recherche, gestionnaire des tâches) par de petits programmes Win32 natifs en Rust. Un installeur unique (`plugin-launcher.exe`, distribué comme `WinRust.exe`) embarque les composants sélectionnés.

## Arborescence

- `src/` — installeur : interface et CLI, installation/rollback et mises à jour.
- `common/` — crate partagée `winrust-common` : i18n, réglages, MFT, registre, recherche et style.
- `plugins/` — composants WinRust : topbar, rust-explorer, rust-search, Task Manager, settings, etc.
- `ReShell/` — exe `reshell` : raccourcis et intégration du shell.
- `tools/winrust-sign/` — signature des manifestes de mise à jour.
- `scripts/` — scripts PowerShell de build, mise à jour locale et release ; outils Python `i18n_catalog.py`, `i18n_placeholders.py`, `i18n_typography.py` et `i18n_inject.py` pour le flux de traduction française.
- `translations/catalog/` — 27 catalogues JSON français par composant/domaine, validés puis injectés dans les sources Rust.
- `mods/` — index et métadonnées du magasin de mods ; octets servis/signés sans conversion de fins de ligne.
- `assets/`, `docs/` — ressources et captures du README.
- `.github/workflows/` — CI Windows (build et tests).

## Points d'entrée

- Construire plugins, payload et installeur : `powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1` (Windows x64/MSVC).
- Construire les plugins seuls : `powershell -ExecutionPolicy Bypass -File scripts\build-plugins.ps1`.
- Tester : `cargo test --workspace`, puis `cargo test` depuis `plugins\rust-search`.
- Exécutable produit : `target\release\plugin-launcher.exe` ; le build intègre les fichiers listés dans `payload.txt`.
- CI de référence : `.github/workflows/build.yml` ; elle utilise `windows-latest`.

## Conventions

- Rust stable 1.85+, édition 2024, Windows x64/MSVC ; `.cargo/config` active le runtime C statique.
- Workspace Cargo à la racine ; `plugins/rust-search` et `plugins/chrome-rs` sont exclus (ils ont besoin de `panic = "unwind"`).
- Release : optimisation taille/LTO, un codegen unit, `panic = "abort"` et symboles supprimés ; exception d'optimisation vitesse pour `rs-du`.
- Formatage : format Rust par défaut (`cargo fmt`) ; pas de fichier de configuration rustfmt/clippy repéré.
- Nommage : crates/dossiers en `kebab-case`, fichiers/modules Rust en `snake_case` ; le binaire de recherche est nommé `rs`.
- i18n : `t!`/`tf!` et enum `Lang` dans `common/src/lib.rs`. La langue est lue dans `%ProgramData%\WinRust\lang.txt` et les programmes suivent les changements à chaud ; ajouter une langue à `Lang` et aux traductions pertinentes. Valider les catalogues avec `python3 -B scripts/i18n_catalog.py --check`, les tests avec `python3 -B -m unittest discover -s tests -v`, puis prévisualiser l’injection avec `python3 -B scripts/i18n_inject.py --dry-run`.
- Commits : `<type>(<scope>): <description>` ; PR ciblées, une feature ou correction par PR, squashées dans `main` ; tester avec `cargo test --workspace`.

## Dépendances clés

- `windows-sys` — appels natifs Win32 (UI, GDI, registre, services, fenêtres, etc.).
- `winrust-common` (chemin `common/`) — primitives partagées et macros de traduction.
- `ed25519-dalek` et `sha2` — vérification/signature des manifestes de mise à jour.
- `embed-resource` — ressources Windows ; `build.rs` intègre également les binaires déclarés dans `payload.txt`.

## Zones à éviter

- `target/` et `payload/*.exe` — sorties générées par les scripts de build, ignorées par Git.
- `mods/` — ne pas reformater les fichiers : les signatures dépendent des octets exacts (`.gitattributes`).
- `src/install/` — changements système (registre, services, fichiers) et rollback ; préserver la restauration des valeurs d'origine.
- `src/update/` et `tools/winrust-sign/` — chaîne de confiance des mises à jour signées ; toute modification requiert une revue attentive.
- `plugins/rust-search/` et `plugins/chrome-rs/` — projets Cargo séparés, avec leur propre configuration de panic et leur propre cycle de build.
