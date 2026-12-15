<p align="center"><img src="assets/logo.svg" alt="WinRust" width="140"></p>

<h1 align="center">WinRust</h1>

<p align="center"><b>Windows, sans le superflu.</b><br>La barre des tâches, l’Explorateur de fichiers, la recherche et le Gestionnaire des tâches réécrits en Rust : natifs, légers et rapides.</p>

<p align="center">
  <a href="https://github.com/Lemxy/WinRust/releases/latest"><img src="https://img.shields.io/github/v/release/Lemxy/WinRust?style=for-the-badge&logo=github&label=version&color=B7410E" alt="Dernière version"></a>
  <a href="https://github.com/Lemxy/WinRust/releases"><img src="https://img.shields.io/github/downloads/Lemxy/WinRust/total?style=for-the-badge&label=téléchargements&color=0078D4" alt="Téléchargements"></a>
  <a href="https://github.com/Lemxy/WinRust/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/Lemxy/WinRust/build.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=compilation" alt="Compilation"></a>
  <a href="https://discord.gg/5H4r7kBsxP"><img src="https://img.shields.io/badge/Discord-rejoindre-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>
<p align="center">Windows 10/11 x64 · Fait avec Rust · Sans .NET ni Electron · Licences MIT / Apache-2.0</p>
<p align="center"><a href="README.md">English</a> | <a href="README.ru.md">Русский</a> | <a href="README.ja.md">日本語</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.zh.md">简体中文</a> | <a href="README.ko.md">한국어</a> | <b>Français</b></p>

![Barre WinRust et menu des paramètres, thème Rubis](docs/screenshots/taskbar.webp)

> [!WARNING]
> WinRust désactive Windows Search, masque la barre des tâches et peut remplacer l’Explorateur comme shell. L’exécutable n’est pas signé : SmartScreen affichera un avertissement. Un point de restauration est créé avant l’installation ; essayez d’abord le programme sur une machine de test ou virtuelle.
>
> Téléchargez WinRust uniquement depuis [GitHub Releases](https://github.com/Lemxy/WinRust/releases). WinRust n’a pas de site Web : `winrust.com` ne nous appartient pas.

## Pourquoi WinRust

- **Rapide :** ouverture d’un dossier en 60 ms contre 420 ms ; recherche sur C: en 45 ms.
- **Léger :** shell complet à 46 Mo contre 366 Mo pour explorer.exe.
- **Natif :** petits programmes Win32, sans .NET ni Electron.
- **Réversible :** les valeurs Windows sont sauvegardées et restaurées à la désinstallation.
- **Personnalisable :** huit styles, couleurs, position de la barre et plusieurs langues.
- **Communautaire :** conseils, idées et configurations sur [Discord](https://discord.gg/5H4r7kBsxP).

## Aperçu

| Exécuter (Win+R) | Gestionnaire de fichiers |
|---|---|
| ![Fenêtre Exécuter](docs/screenshots/run.webp) | ![rust-explorer, thème Rubis](docs/screenshots/explorer.webp) |

![Gestionnaire des tâches](docs/screenshots/task-manager.webp)

## Installation

1. Téléchargez `WinRust.exe` depuis la [dernière version](https://github.com/Lemxy/WinRust/releases/latest) (Windows 10/11, x64).
2. Exécutez-le en tant qu’administrateur.
3. Choisissez **Express (recommandé)** pour installer les composants courants sans supprimer quoi que ce soit, ou **Personnalisée** pour sélectionner les composants, dont `rust-explorer` et les extras. La dernière page présente le résultat de chaque composant.

**Essai sans installation :** l’option **Essayer pendant 15 minutes sans installer** lance temporairement la barre, Démarrer et les paramètres rapides. À la fin, tout se ferme et la barre Windows revient.

**Mode sans risque :** installe WinRust Settings, WinRust Disk et Photo Viewer sans modifier Windows Search, le Gestionnaire des tâches ni l’Explorateur.

Windows Search est facultatif : sur une édition allégée (par exemple LTSC sans le service), l’étape est ignorée avec un avertissement. Si l’UAC demande les identifiants d’un autre administrateur, les paramètres propres à l’utilisateur restent associés à la session connectée ; si elle ne peut être identifiée, l’installateur s’arrête avant toute modification.

**Mises à jour automatiques :** la tâche `WinRust-update` vérifie les versions au démarrage et une fois par jour, puis vérifie les fichiers téléchargés avec le manifeste signé du projet. Seuls les programmes déjà installés sont remplacés. Journal : `%ProgramData%\plugin-launcher\install.log`. Désactivez la tâche dans le Planificateur pour arrêter les mises à jour automatiques.

**Mise à jour manuelle :** lancez le nouvel `WinRust.exe` en tant qu’administrateur et choisissez **Mettre à jour**. Paramètres et valeurs Windows sauvegardés sont conservés.

L’installateur est en anglais. Les langues disponibles incluent English, Русский, 日本語, Português (Brasil), 简体中文, Čeština, Español, Deutsch, Français, Türkçe, 繁體中文 et 한국어. La langue est enregistrée dans `%ProgramData%\WinRust\lang.txt` ; les programmes actifs la prennent en compte sans redémarrage.

## Désinstallation

- Cliquez sur **Supprimer WinRust** dans l’installateur pour restaurer Windows.
- Sans l’installateur : **Paramètres → Applications → Applications installées → WinRust → Désinstaller**.
- Pour retirer un module : `plugin-launcher uninstall <plugin>`.
- Si la barre ou le bureau a disparu : Ctrl+Alt+Suppr → Gestionnaire des tâches → Exécuter une nouvelle tâche → `explorer.exe`, puis lancez l’installateur et supprimez WinRust.

`rust-explorer` restaure les paramètres de services et de regroupement svchost sauvegardés avant son installation. Les anciennes installations ne peuvent restaurer que les valeurs qu’elles avaient sauvegardées.

## Composants installés

| Module | Fonctionnalités | Modifications de Windows |
|---|---|---|
| **rust-search** | Recherche sur les disques NTFS, Alt+Espace ; mode Exécuter (Win+R), calculatrice, commandes et boutique de mods. | Désactive Windows Search, bloque SearchHost.exe et masque le champ de recherche. |
| **rtaskmgr-win32** | Gestionnaire des tâches et outil de nettoyage rs-du ; page Vitesse et gestion du démarrage. | Redirige `taskmgr.exe` sans toucher au fichier système. |
| **topbar** | Barre façon Windows 11, fenêtres, horloge, volume, notifications, widgets, thèmes et paramètres. | Masque la barre Windows ; installe reshell, filet de sécurité qui la restaure si topbar s’arrête. |
| **rust-explorer** | Gestionnaire de fichiers à onglets et bureau, Corbeille, WSL, OneDrive, copie, ZIP et 7z. | Ouvre dossiers et lecteurs dans rust-explorer ; peut remplacer Explorer comme shell. Requiert topbar. |
| **rust-explorer-app** | Gestionnaire de fichiers seul, à côté de la barre Windows. | Ajoute programme et raccourci. |
| **wiztree** | Carte d’occupation du disque WinRust Disk. | Ajoute programme et raccourci. |
| **photoview** | Visionneuse de photos rapide. | Ajoute l’option « Ouvrir avec », sans changer l’application par défaut. |
| **wintools** | Bloc-notes, calculatrice, outils système, lecteur multimédia et notifications. | Suit le thème WinRust ; certaines applications sont remplacées via IFEO et restaurées à la désinstallation. |
| **rust-settings** | Paramètres d’affichage, son, alimentation, réseau, Wi-Fi, VPN, Bluetooth, applications, mises à jour et thème. | Ajoute programme et raccourci ; Win+I ouvre WinRust Settings. |
| **debloat** | Désactive télémétrie, diagnostics, Copilot, Recall, publicités de Démarrer et arrière-plan Edge. | Modifie services et stratégies ; sauvegarde les valeurs pour les restaurer. Ligne de commande : `install debloat --yes`. |
| **purge** | Supprime des applications fournies avec Windows et des tâches de télémétrie. | **IRRÉVERSIBLE.** Les composants essentiels restent. Examinez d’abord avec `purge.exe`. Ligne de commande : `install purge --yes`. |

Toutes les modifications sont réversibles sauf **purge**. Sur le bureau WinRust, le clic droit permet d’appliquer le thème WinRust au premier niveau des menus contextuels d’icônes.

## Styles

Le menu **Paramètres de la barre → Thème et couleurs** applique le style à topbar, rust-explorer et à la recherche.

| Style | Apparence |
|---|---|
| **Normal** | Bleu Windows 11, barre en bas. |
| **Terminal** | Vert sur noir, Consolas, angles droits. |
| **Dock flottant** | Pilule centrée qui s’escamote devant les fenêtres maximisées. |
| **Mosaïque** | Barre fine en haut ; organise les fenêtres côte à côte. |
| **Route blanche** | Ivoire et or, triangles low-poly discrets. |
| **Rubis** | Grenat profond, accent rubis et dégradé satiné. |
| **Windows 98 (bêta)** | Gris classique, bleu marine, Tahoma ; pas encore de biseau 3D. |
| **Windows 7 (bêta)** | Verre bleu façon Aero et texte blanc. |

La position (bas, haut, gauche, droite), la taille des icônes et le masquage automatique sont configurables. Ctrl+Alt+T mosaïque les fenêtres. Les apparences enregistrées peuvent suivre les modes clair et sombre de Windows. Paramètres : `%ProgramData%\WinRust\style.txt` et, pour les apparences, `%ProgramData%\WinRust\windows-looks.txt`. Le thème turquoise facultatif est documenté dans [Mist Teal](assets/themes/mist-teal.txt).

## Banc d’essai

Mesures ponctuelles sur Windows 11 IoT Enterprise 10.0.26300, RTX 4060 Laptop, NTFS ; elles donnent des ordres de grandeur, pas des résultats de laboratoire.

| Mesure | Windows | WinRust | Écart |
|---|---:|---:|---|
| Recherche de fichiers | 8 340 ms | 45 ms | 185× plus rapide |
| Ouverture d’un dossier (médiane de 5 essais) | 420 ms | 60 ms | 7× plus rapide |
| Mémoire du shell | 366 Mo | 46 Mo | 8× moins |
| Mémoire avec index de recherche | 366 Mo | 99 Mo | 3,7× moins |
| Taille du gestionnaire de fichiers | 3 280 Ko | 1 179 Ko | 2,8× plus petit |
| Copie de 5 000 petits fichiers (~160 Mo) | 16,3 s | 2,3 s | 7× plus rapide |
| Compression ZIP des mêmes fichiers | 48,4 s | 0,75 s | 64× plus rapide |

Ces résultats sont indicatifs : rust-search s’appuie sur un index MFT (53 Mo de mémoire), tandis que `dir` et PowerShell parcourent le disque ; Explorer restait actif pendant la mesure mémoire. Windows Search et le Gestionnaire des tâches standard n’ont pas été comparés. Les essais de copie et de ZIP ont été effectués une seule fois sur des données fraîchement écrites, donc depuis le cache mémoire ; notre ZIP était un peu plus volumineux (0,9 Mo contre 0,7 Mo).

CPU au repos (% d’un cœur) : Explorer 0,00–0,10 %, topbar 0,05–0,10 % (équivalent). Gestionnaire des tâches : 5 791 Ko contre 954 Ko (6× plus petit). Même recherche avec `Get-ChildItem -Recurse` : 16 200–28 600 ms contre 45 ms (360–636× plus rapide). Copie d’un fichier de 1 Go : 0,58 s contre 0,60 s (équivalent).

## Communauté

- [Discord](https://discord.gg/5H4r7kBsxP) : questions, entraide et configurations.
- [Ouvrir une issue](https://github.com/Lemxy/WinRust/issues/new) : indiquez votre version de Windows et les modules installés ; vous pouvez écrire en français.
- Les demandes de contribution sont les bienvenues. Une correction ou fonctionnalité par demande ; testez avec `cargo test --workspace`.

---

## Pour les développeurs

### Organisation du dépôt
```
src/            installateur plugin-launcher.exe
  install/        modifications et annulation des modules
  cli.rs, ui.rs   interface en ligne de commande et interface graphique
common/         crate partagé winrust-common
plugins/        sources de chaque module
ReShell/        raccourcis et filet de sécurité de topbar
payload.txt     exécutables intégrés à l’installateur
scripts/        compilation, mise à jour, publication
```
Le projet est un espace de travail Cargo. `plugins/rust-search` et `plugins/chrome-rs` sont compilés séparément en raison de `panic = "unwind"`.

### Ajouter une langue
Les macros `t!(...)` et `tf!(...)` sélectionnent le texte selon la langue active ; une traduction absente utilise l’anglais. Les langues sont définies par `Lang` dans `common/src/lib.rs`.

### Compilation
Windows x64, Rust stable 1.85+ et outils MSVC requis.
```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
```
Résultat : `target\release\plugin-launcher.exe`. Tests : `cargo test --workspace` et `cargo test` dans `plugins\rust-search`.

| Script | Fonction |
|---|---|
| `build-all.ps1` | compilation complète : modules → `payload\` → installateur |
| `build-plugins.ps1` | compilation des modules vers `payload\` uniquement |
| `update-plugin.ps1 <plugin>` | recompile et réinstalle un module sans reconstruire l’installateur (UAC requis) |
| `user-mode.ps1`, `dev-update.ps1` | mode développeur sans droits administrateur, depuis `%LOCALAPPDATA%` au-dessus d’Explorer |
| `bench.ps1` | mesures de recherche et du Gestionnaire des tâches |
| `publish.ps1`, `release.ps1` | publication GitHub avec `WinRust.exe` |

### Ligne de commande
Depuis un terminal administrateur :
```
plugin-launcher list
plugin-launcher install <plugin>... --yes
plugin-launcher install <plugin>...|all --dry-run --json
plugin-launcher update <plugin>|all
plugin-launcher uninstall <plugin>
plugin-launcher rollback --yes
plugin-launcher try [minutes]
plugin-launcher autoupdate
```
L’aperçu `--dry-run --json` décrit l’ordre et les avertissements sans modifier les paramètres. Les installations groupées respectent l’ordre des dépendances ; un échec de module n’empêche pas les autres. Journal : `%ProgramData%\plugin-launcher\install.log`.

### Compatibilité avec les bureaux natifs
Les moteurs de fond d’écran et organiseurs nécessitant le bureau Explorer peuvent utiliser le [mode bureau natif facultatif](docs/native-desktop.md).

### Ajouter un module
1. Créez un crate dans `plugins/<name>` et ajoutez-le aux membres du `Cargo.toml` racine.
2. Ajoutez une ligne dans `payload.txt`.
3. Créez `src/install/<name>.rs` avec installation et désinstallation, puis déclarez le module dans `src/install/mod.rs`.
4. Ajoutez une entrée à `PLUGINS` dans `src/main.rs`.

## Licence

Au choix, sous licence [MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE).

<p align="center"><sub>Créé avec Rust · <a href="https://discord.gg/5H4r7kBsxP">Discord</a> · <a href="https://github.com/Lemxy/WinRust/issues/new">Signaler un bogue</a></sub></p>
