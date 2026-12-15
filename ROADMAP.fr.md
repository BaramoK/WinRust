# WinRust : feuille de route

(English version: [ROADMAP.md](ROADMAP.md)) · (Русская версия: [ROADMAP.ru.md](ROADMAP.ru.md))

Niveau de validation : **tests** (tests unitaires), **built** (compilé, jamais exécuté), **ran** (essayé manuellement sur un système réel), **e2e** (installation/désinstallation complète sur un système réel).

## Terminé

### À venir
- **topbar** (*compilé ; pas exécuté sur un système réel*) : taille des icônes d’applications configurable (Auto, 16 / 20 / 24 / 28 / 32 px). Une **Dynamic Island** facultative en haut de l’écran afficherait l’heure, les informations du morceau en lecture et la batterie ; interaction au clic et au survol, masquage en plein écran, angles lissés et rafraîchissement réduit au repos. Le masquage automatique pourrait ne s’activer que lorsqu’une fenêtre recouvre la barre ; l’opacité réduite ne toucherait que l’arrière-plan (#465).

### v0.8.2
- **Correctifs et contributions** (*compilé, tests ; pas essayé sur un système réel*) : clics sur les pastilles de Paramètres de la barre (#420), confirmation de remplacement au collage (#433), conservation de WizTree personnel lors de l’installation (#410), démarrage sans wlanapi.dll (#390), volume lié au périphérique par défaut (#360), raccourcis Win+E / Win+L et changement de langue (#452, #450, #400), Paramètres depuis le menu du bureau (#412), Explorer prioritaire à la connexion lorsqu’il reste le shell, noms des langues de clavier (#460), option « ne jamais regrouper » (#427), déplacement des icônes de notification sans bouton central (#402), masquage de « Terminer le processus » (#475), Ctrl+W partout dans rust-explorer, lecteur réseau (#23) et mode bureau natif pour les moteurs de fond d’écran (#416).

### v0.8.1
- **Correctifs** (*compilé, tests ; pas essayé sur système réel*) : menu contextuel du bureau, nouvelle tâche sans Explorer, options Centre de mobilité et Veille prolongée dans Win+X, restauration de la barre après désinstallation, Wi-Fi, volume muet à zéro, transfert Bluetooth, paramètres de langue sans Explorer, fenêtres du Gestionnaire des tâches au premier plan, rangée d’applications centrée, options Alt+Tab et bannière Démarrer, aperçus de plusieurs fenêtres, taille/date des applications installées, fenêtres par écran, texte complet des notifications, couleur personnalisée dans rust-explorer, bouton VPN, masquage automatique, lettres de Win+X, gestion d’erreurs de renommage, statistiques réseau, capture de région et angles lisses du dock. (#321–#385)
- **Demandes issues des tickets** (*compilé, tests ; pas essayé sur système réel*) : dossiers d’applications dans Démarrer, saisie dans le champ de recherche, widgets CPU/mémoire, notifications sur chaque écran, déplacement de fenêtres entre écrans, page de menu contextuel dans rust-settings, rust-explorer seul (`rust-explorer-app`), tchèque, commandes dans les menus du bureau et fenêtre dédiée aux paramètres de barre. (#196, #205, #228, #259, #273, #300, #305, #314, #333)

### v0.8.0
- Barre : notifications sans Explorer, capture sans clignotement, éclairage nocturne, recherche élargie, taille du texte, Wi-Fi, menu tactile, grandes cartes Alt+Tab, retrait sécurisé, redémarrage avancé, masquage de boutons et auto-masquage. Correctifs de clavier, menus, fenêtres maximisées, notifications et connexions réseau. (*compilé, tests ; pas essayé sur système réel*)
- rust-explorer : téléphones, Corbeille, WSL et OneDrive dans le volet gauche, ouvrir dans Terminal / VS Code, fenêtre unique et défilement. Recherche et installateur : résultats hors du fil UI, mise au premier plan, version visible et diagnostics améliorés.

### v0.7.2 et v0.7.1
- Correctifs de recherche et de désinstallation, fenêtres maximisées, Corbeille sur le bureau, actualisation des icônes, renommage, sélection et défilement des fichiers, carte de recherche (Ctrl+A/C/X/V), démarrage et restauration de la barre, WinRust Disk et menus rust-explorer.
- Paramètres de barre simplifiés, gestion des éléments masqués, applets du Panneau de configuration dans Recherche/Exécuter et benchmark du README. *Compilé, tests ; essais réels limités.*

### v0.7.0
- **Langage de mods 2 :** syntaxe par blocs, permissions explicites, contrôle des fenêtres, données système, requêtes HTTPS déclarées, paramètres, journal, widgets et expansions de texte ; boutique et vérification de signatures. Bac à sable Rhai, contrôles CI. *Compilé et testé ; pas essayé sur système réel.*
- Changement de langue à chaud, carte de recherche transformée en barre de commandes, calculatrice et actions Windows instantanées, boutique de mods et essai de 15 minutes sans installation.
- rust-explorer : Corbeille sur le bureau, restauration, suppression permanente, recherche et tri ; diverses améliorations de raccourcis, fenêtres et Wi-Fi.

### v0.6.0–v0.5.7
- Contributions : barre en haut et sur plusieurs écrans, icônes et échelle réglables, boutons réordonnables, appareils portables, raccourcis et corrections du shell. Notifications Windows et compatibilité avec les dialogues sans Explorer.
- Réduction du travail en arrière-plan : topbar suit les événements de fenêtres, rs-launcher réduit les actualisations et rs-shell évite les processus auxiliaires. Assistant d’installation Express / Personnalisée, pages Paramètres sans Explorer, Win+R/Win+X et recherche Démarrer améliorés.

### Installateur
- Exécutable unique intégrant les modules ; installation dans l’ordre requis, désinstallation inversée et restauration des valeurs Windows sauvegardées. Point de restauration, choix de composants, journal et gestion de l’utilisateur connecté sous UAC.
- Modes de mise à jour, essai temporaire, ligne de commande, choix de langue et CI Cargo.

### Modules
- **rust-search** : index NTFS, Alt+Espace, recherche et commandes rapides ; Windows Search est désactivé et restauré à la désinstallation. *Tests, essayé.*
- **rtaskmgr-win32** : remplacement réversible du Gestionnaire des tâches ; outil rs-du. *Tests, essayé.*
- **topbar / reshell** : barre Windows 11, styles, raccourcis et filet de sécurité pour rétablir la barre Windows. *Essayé.*
- **rust-explorer** : gestionnaire de fichiers, bureau et shell facultatifs ; copie, onglets, menus et Corbeille. *Tests, essayé.*
- **wiztree, photoview, wintools, rust-settings** : carte de disque, photos, outils système et paramètres WinRust. *Niveaux de validation variables, voir README.*
- **debloat** : réglages de télémétrie et politiques réversibles. Simulation exécutée ; application non testée.
- **purge** : suppression d’applications fournies avec Windows. **Irréversible** ; simulation uniquement, `--apply` non exécuté.

## À venir (par ordre)
0. **Personnalisation scriptée du shell** (#39) : étendre l’API des mods à topbar, Démarrer et rust-explorer, après stabilisation du bac à sable.
0. **Téléphones dans rust-explorer** (#2) : tester suppression et glisser-déposer ; ajouter un indicateur de retrait sécurisé. Copie et navigation sont déjà intégrées.
0. **Désépingler par glisser-déposer** (#6) : réordonnancement disponible, glissement hors barre manquant.
0. **Thèmes Windows 98 / 7** (#101) : ajouter les biseaux 3D et séparateurs gravés.
0. **Win+.** (#65) : panneau emoji propriétaire sans Explorer.
0. **topbar** : conserver les arguments des épingles (#79) et compléter Snap Assist (#78).
0. **rust-explorer : réseau et barre de défilement** (#75).
1. Essai complet sur une machine virtuelle Windows 11 vierge : installation, désinstallation, annulation et redémarrage de chaque module.
2. Journal d’annulation commun à tous les modules, avec migration des installations existantes.
3. Remplacer les derniers appels `reg.exe` / `sc.exe` de l’installateur par les API Win32.
4. Publications : SHA-256, version dans l’interface et vérification des mises à jour.
5. Signature du code pour réduire les avertissements SmartScreen et faux positifs antivirus.
6. Installation facultative de rg/fd/bat/eza/zoxide via winget.
7. Installer chrome-rs lorsque le navigateur sera prêt (`plugins/chrome-rs/ROADMAP.md`).
9. Prise en charge des lecteurs non NTFS dans rust-search.

## Limites connues
- Les composants Windows sont désactivés ou contournés de façon réversible, pas supprimés.
- Les droits administrateur sont requis.
- Sans topbar, Win+S et Démarrer ouvrent Windows Search.
- Certaines applications Store hébergées par Explorer nécessitent Explorer comme shell ; voir les tickets #98 et #109.
