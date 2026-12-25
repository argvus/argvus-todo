---
title: ARGVUS TODO
description: Un gestionnaire de tâches local pour le bureau Linux, dans une fenêtre ou dans le terminal.
---

# ARGVUS TODO

ARGVUS TODO conserve vos projets, sections et tâches sur votre ordinateur. Il dispose d'une fenêtre (GTK 4) et d'une interface en terminal (Ratatui), et les deux affichent les mêmes données. Rien n'est envoyé à un serveur.

ARGVUS TODO est un projet indépendant. Il fonctionne sans le bureau ARGVUS. Lorsque le paquet `argvus` est installé, `argvus todo` le lance également.

```bash
argvus-todo                 # fenêtre, ou l'interface en terminal lorsqu'aucun écran n'est disponible
argvus-todo --gui           # fenêtre
argvus-todo --tui           # interface en terminal
argvus-todo quick-add       # petite superposition pour ajouter une tâche
```

## Organisation

Votre travail est organisé en trois niveaux :

- **Projet** : le groupe le plus large, par exemple « Maison » ou « Site web ».
- **Section** : une liste à l'intérieur d'un projet, par exemple « Prochainement » ou « En attente ».
- **Tâche** : un élément avec un titre (jusqu'à 500 caractères) et une description facultative (jusqu'à 10000 caractères, sauts de ligne autorisés).

Les noms de projets et de sections comptent jusqu'à 120 caractères. Les titres et les noms sont épurés des espaces superflus, ne peuvent pas être vides et ne peuvent pas contenir de caractères de contrôle. Les descriptions sont aussi épurées, et une description vide est supprimée.

## Terminer et supprimer

**Terminer** une tâche est réversible. Une tâche terminée passe dans la zone **Terminées (n)** à la fin de sa section. Elle garde sa position d'origine : la restaurer la remet donc à sa place. Appuyez sur **Espace** (ou utilisez le menu de la tâche) pour la terminer ou la restaurer. La zone des tâches terminées peut être dépliée ou repliée. Les réglages déterminent si elle s'affiche dépliée au départ.

**Supprimer** est définitif et distinct de terminer. ARGVUS TODO demande toujours confirmation et place le focus sur **Annuler**. Supprimer un projet supprime aussi ses sections et ses tâches. Supprimer une section supprime aussi ses tâches. La confirmation indique combien de sections et de tâches seront retirées.

## Recherche

Appuyez sur **/** dans la fenêtre ou dans l'interface en terminal pour aller à la barre de recherche au-dessus des sections. Elle filtre les sections et les tâches du projet ouvert pendant que vous tapez ; les autres projets ne sont pas recherchés.

- La casse et les accents ne comptent pas : `secao` trouve « Seção ». Une partie de mot suffit. Avec plusieurs mots, tous doivent être trouvés, dans n'importe quel ordre, chacun dans le nom de la section, le titre de la tâche ou la description de la tâche.
- Une section trouvée par son nom affiche toutes ses tâches. Sinon, seules les tâches correspondantes s'affichent sous leur section. Les tâches terminées et celles des sections réduites sont aussi trouvées ; l'état réduit enregistré ne change pas. Les compteurs et la progression affichent toujours les totaux du projet.
- **Entrée** ou **Bas** mène aux résultats, et **Échap** efface la recherche. Appuyer à nouveau sur **/** sélectionne le texte, pour que la saisie le remplace.
- Pendant une recherche, terminer, modifier et supprimer fonctionnent comme d'habitude ; réduire les sections et déplacer des éléments sont désactivés. Créer un projet, une section ou une tâche termine la recherche. Changer de projet garde le texte et cherche dans le nouveau projet.
- La barre de recherche n'est pas affichée si le projet n'a aucune section.

## Fenêtre

La fenêtre s'ouvre à `1380 × 840`, la taille du Centre de Contrôle d'ARGVUS ; dans ARGVUS, elle flotte, centrée à l'écran. La fenêtre comporte une barre latérale avec la liste **Projets**, qui indique le nombre de tâches en attente de chaque projet, et les entrées **Nouveau projet** (p), **Sauvegardes et export** (b) et **Réglages** (,). Le tableau à droite commence par le nom et le résumé (tâches en attente, terminées et total) du projet sélectionné. Chaque section affiche son nom avec ses nombres de tâches en attente et terminées. Le **+** de l'en-tête d'une section ajoute une tâche à cette section (**n** fait de même dans la section courante). Le crayon à côté du **+** renomme la section (comme **e** ou **F2**). Le tableau affiche aussi les zones des tâches terminées et **Ajouter une section**.

Cliquez n'importe où sur un en-tête de section, ou appuyez sur Entrée sur l'en-tête sélectionné, pour réduire ou développer la section. La flèche au début ne fait qu'indiquer l'état : elle pointe vers le bas quand la section est développée et sur le côté quand elle est réduite, et elle tourne brièvement quand l'état change. Le menu d'actions de la section propose toujours **Réduire la section** ou **Développer la section**. Une section réduite n'affiche que son en-tête ; ses tâches, sa ligne **Ajouter une tâche** et sa zone des tâches terminées sont masquées. Le bouton **Tout réduire** ou **Tout développer** de l'en-tête du projet agit sur toutes les sections du projet (Maj+C) : si une section est développée, toutes se réduisent ; si toutes sont réduites, toutes se développent. L'état est enregistré dans la base de données, donc l'interface en terminal et la fenêtre affichent le même état.

Raccourcis clavier dans la fenêtre, lorsqu'aucun champ de texte n'a le focus :

| Touche | Action |
|---|---|
| Gauche / Droite | Passer de la barre latérale au tableau |
| Haut / Bas | Déplacer la sélection |
| / | Aller à la barre de recherche |
| Espace | Terminer ou restaurer la tâche sélectionnée |
| n | Nouvelle tâche (dans le tableau) ou nouveau projet (dans la barre latérale) |
| s | Nouvelle section |
| p | Nouveau projet |
| e, E ou F2 | Modifier l'élément sélectionné |
| d ou Suppr | Supprimer l'élément sélectionné (après confirmation) |
| Alt + Haut / Bas | Déplacer l'élément sélectionné vers le haut ou le bas |
| b | Sauvegardes et export |
| Virgule | Réglages |
| c | Réduire ou développer la section de la ligne sélectionnée |
| Maj + C | Réduire ou développer toutes les sections du projet (c'est la touche Maj qui décide, pas Verr. Maj) |
| Esc | Efface d'abord une recherche active ; sinon revenir en arrière, ou fermer la fenêtre depuis la barre latérale |

Dans l'éditeur, Tab passe au champ suivant, **Ctrl+S** ou **Ctrl+Entrée** enregistre, et Échap annule. **Ctrl+P** bascule entre les onglets **Écrire** et **Aperçu** de la description d'une tâche. Sur la page des sauvegardes, **c** crée une sauvegarde et **x** exporte en JSON.

ARGVUS TODO vérifie la base de données chaque seconde. Lorsqu'une tâche change dans l'interface en terminal ou en ligne de commande, la fenêtre se met à jour toute seule.

Sous le titre de chaque tâche, le tableau affiche la description mise en forme en Markdown, jusqu'à quatre lignes ; le texte complet figure dans l'info-bulle. La description comporte deux onglets, **Écrire** et **Aperçu**, placés à côté de l'intitulé Description ; ils s'affichent un à la fois, sur toute la largeur. L'éditeur s'ouvre sur **Écrire**, qui contient le champ de texte, suivi d'une ligne qui liste la syntaxe Markdown. **Aperçu** affiche le texte mis en forme. Sont pris en charge : titres, **gras**, *italique*, ~~barré~~, `code en ligne`, blocs de code, listes à puces, numérotées et imbriquées, listes de tâches `[x]`, citations, lignes horizontales et liens. Seuls les liens `http`, `https` et `mailto` sont cliquables ; le HTML brut s'affiche comme texte. La description est enregistrée telle que vous l'avez saisie.

Les touches mortes et la touche Compose créent des lettres accentuées dans les champs de texte de la fenêtre et dans la superposition d'ajout rapide (par exemple ´ suivi de a donne á), même sans méthode de saisie. L'interface terminal les accepte aussi, y compris lorsqu'elle est ouverte depuis le lanceur (nécessite le paquet `argvus` mis à jour).

## Ajout rapide

`argvus-todo quick-add` ouvre une petite superposition pour ajouter une tâche. Saisissez le titre, choisissez la section dans la liste filtrable (affichée « Projet › Section ») et appuyez sur Entrée. La superposition se ferme après l'ajout. Haut et Bas choisissent une section, Tab passe au champ suivant, et Échap ferme la superposition. L'entrée du bureau propose aussi l'action **Ajout rapide**. Sur un compositeur Wayland prenant en charge layer-shell, elle apparaît comme superposition ; sinon, c'est une petite fenêtre classique.

## Interface en terminal

Lancez-la avec `argvus-todo --tui`. La taille minimale est de 60 colonnes sur 18 lignes.

Les sections affichent ▾ lorsqu'elles sont développées et ▸ lorsqu'elles sont réduites. `c` réduit ou développe la section de la ligne sélectionnée, `Shift+C` agit sur toutes les sections du projet, et Entrée sur l'en-tête d'une section fait de même pour cette section ; une section réduite n'affiche que son en-tête. `e` ou F2 sur l'en-tête d'une section la renomme. Le tableau affiche, pour chaque section, le nombre de tâches en cours et terminées, et sous le titre de chaque tâche la première ligne de sa description, sans balises Markdown. Hors de l'éditeur de tâche, l'interface en terminal ne capture pas la souris : sur toutes les autres pages, le terminal garde son pointeur, sa sélection, sa copie et le collage au bouton droit, et l'interface n'a pas de commandes à la souris sur ces pages.

`v` sur une tâche affiche sa description mise en forme dans une fenêtre en lecture seule ; si la tâche n'a pas de description, le message « Cette tâche n’a pas de description. » apparaît. Dans la fenêtre, ↑↓ / j k, PgPréc / PgSuiv et Début / Fin défilent, Entrée ouvre l'éditeur de la tâche, et Échap, q ou v la ferme.

Entrée sur une tâche ouvre l'éditeur de tâche, une page avec le champ Titre et le champ Description. La description a deux onglets, **Écrire** (le texte) et **Aperçu** (le Markdown mis en forme), et la ligne de syntaxe Markdown s'affiche dessous. `n` dans le tableau et la ligne d'ajout ouvrent la même page, vide. Tab passe du titre à la description, Ctrl+P bascule entre Écrire et Aperçu, et dans l'aperçu ↑↓ / j k, PgPréc / PgSuiv et Début / Fin défilent. Ctrl+S enregistre, Entrée dans le titre enregistre aussi, et Échap annule. Le titre est obligatoire : l'enregistrer sans titre affiche une erreur et la page reste ouverte.

L'éditeur de tâche occupe toute la largeur, et ses champs n'ont pas de bordures latérales : une sélection ne copie donc que le texte, sans bordures, marges ni espaces en fin de ligne. Dans l'éditeur de tâche, un glissement avec le bouton gauche ne sélectionne que dans le titre ou dans la description (Écrire ou Aperçu), jamais le reste de la page, et les deux caractères des extrémités sont inclus. Relâcher le bouton copie la sélection une fois et affiche « Copié dans le presse-papiers » dans la ligne d'état ; un simple clic place le clavier et le curseur à cet endroit sans rien copier. Dans Écrire et dans le titre, la sélection à la souris est la même que Maj avec les flèches : la saisie la remplace, Retour arrière ou Suppr la supprime, et Ctrl+C la copie. Un long paragraphe coupé à l'écran est copié sans sauts de ligne supplémentaires. Dans l'Aperçu, la sélection est copiée telle qu'elle apparaît, une ligne par ligne de l'écran, sans balises Markdown. Maintenir le glissement sur la première ou la dernière ligne de la description, ou en dehors de la case, fait défiler le texte une ligne à la fois et étend la sélection, jusqu'au début ou à la fin du texte. La molette de la souris fait défiler la description de trois lignes à la fois et, pendant un glissement, étend aussi la sélection ; le curseur reste à sa place, et la touche suivante ramène l'affichage jusqu'à lui. Le bouton droit colle le presse-papiers dans le champ en cours, comme Ctrl+V. Maintenir Maj en utilisant la souris la rend au terminal : sa propre sélection prend des lignes entières de l'écran (un double clic sélectionne un mot, et le bouton du milieu fonctionne aussi), et le texte copié ainsi reçoit un saut de ligne à la fin de chaque ligne coupée ; pour une copie exacte, sélectionnez avec Maj et les flèches (ou Ctrl+A), puis appuyez sur Ctrl+C. Dans le champ Description (onglet **Écrire**), ↑ et ↓ passent d'une ligne à l'autre comme à l'écran, y compris les lignes d'un long paragraphe coupé à la largeur de la case, et gardent la colonne ; sur la première ligne, ↑ va au début du texte, et sur la dernière, ↓ va à la fin. Début et Fin vont au début et à la fin de la ligne, **Ctrl+Début** et **Ctrl+Fin** au début et à la fin du texte. Maj avec les flèches, Début ou Fin sélectionne du texte dans le titre et dans la description, et **Ctrl+A** sélectionne tout le champ. La saisie ou le collage remplace la sélection, et Retour arrière ou Suppr la supprime. **Ctrl+Z** annule la dernière modification du titre ou de la description, un mot ou une suite de suppressions à la fois (jusqu'à 100 étapes par champ), et **Ctrl+Y** la rétablit. **Ctrl+C** copie la sélection, ou tout le champ si rien n'est sélectionné (dans l'aperçu, la description telle qu'elle est écrite, avec son Markdown), et la ligne d'état affiche « Copié dans le presse-papiers ». **Ctrl+V** colle le presse-papiers dans le titre, la description et les fenêtres de renommage ; sous Wayland, il est lu avec `wl-paste` (paquet `wl-clipboard`) ; s'il ne peut pas être lu, la ligne d'état indique de coller avec **Ctrl+Maj+V**, le collage du terminal lui-même. Sous Wayland, la copie passe par `wl-copy` (même paquet) ; sinon, par la séquence d'échappement du presse-papiers du terminal (OSC 52). Dans le terminal ARGVUS (kitty), le texte que le terminal sélectionne à la souris est copié automatiquement, et **Ctrl+Maj+C** copie aussi.

| Touche | Action |
|---|---|
| Haut / Bas, j / k | Déplacer la sélection |
| / | Aller à la barre de recherche |
| Début / Fin | Aller à la première ou à la dernière ligne |
| Tab, Gauche / Droite | Passer de la liste des projets au tableau |
| Entrée | Ouvrir un projet ; sur l'en-tête d'une section, la réduire ou la développer ; sur une tâche, ouvrir l'éditeur de tâche |
| Espace | Terminer ou restaurer la tâche sélectionnée |
| n | Nouvelle tâche (dans le tableau) ou nouveau projet (dans la liste des projets) |
| s | Nouvelle section |
| p | Nouveau projet |
| e ou F2 | Renommer le projet ou la section |
| v | Afficher la description mise en forme (fenêtre : ↑↓ / j k défilent, PgPréc / PgSuiv, Début / Fin ; Entrée modifie, Échap, q ou v ferme) |
| c | Réduire ou développer la section de la ligne sélectionnée |
| Shift+C | Réduire ou développer toutes les sections du projet |
| d ou Suppr | Supprimer l'élément sélectionné (après confirmation) |
| K / J ou Alt + Haut / Bas | Déplacer l'élément sélectionné vers le haut ou le bas |
| b | Sauvegardes (c crée une sauvegarde, x exporte en JSON) |
| Virgule | Réglages |
| ? | Aide |
| Esc | Efface d'abord une recherche active ; sinon revenir en arrière, ou quitter depuis la liste des projets |
| q | Quitter (Ctrl+C quitte aussi) |

Caps Lock ne modifie pas ces touches dans les terminaux qui prennent en charge le protocole clavier de kitty (kitty le fait) ; l'interface l'active tant qu'aucun champ de texte n'a le clavier. Dans les autres terminaux, Verr Maj envoie des majuscules qui agissent comme Maj : avec Verr Maj activé, `c` agit comme `Shift+C`.

## Choisir l'interface

`argvus-todo` sans paramètre choisit l'interface dans cet ordre :

1. Le paramètre `--gui` ou `--tui`.
2. Avec ARGVUS installé, le choix fait dans le Centre de contrôle ARGVUS (voir ci-dessous).
3. Sans ARGVUS, le réglage `interface` dans `config.toml`.
4. La fenêtre, lorsqu'un écran est disponible (`WAYLAND_DISPLAY` ou `DISPLAY`) ; sinon l'interface en terminal.

Avec ARGVUS installé, le choix est celui du Centre de contrôle ARGVUS : Apparence → Style d'application → Interfaces des applications → ARGVUS TODO (ou `argvus control-center appearance todo`). Le réglage **Interface ouverte par défaut** modifie la même valeur et affiche « Partagé avec le Centre de contrôle ARGVUS ». Si ARGVUS refuse la valeur, l'application affiche une erreur et conserve le choix précédent.

Lorsque l'interface en terminal est lancée hors d'un terminal, par exemple depuis le menu des applications, ARGVUS TODO ouvre une fenêtre de terminal pour elle via `argvus tui-terminal`. Cela nécessite le paquet `argvus`.

## Une seule instance

Chaque fenêtre et chaque interface en terminal ne tourne qu'en une seule copie. La relancer met au premier plan celle qui est déjà ouverte au lieu d'en ouvrir une autre.

- `argvus-todo --gui` met au premier plan la fenêtre ouverte ; sous Hyprland, il passe aussi à l'espace de travail de cette fenêtre.
- `argvus-todo --tui` lancé dans un terminal s'exécute dans ce terminal et n'est pas vérifié. Lancé hors d'un terminal (par exemple depuis le menu des applications), il met au premier plan la fenêtre de terminal déjà ouverte, s'il en existe une ; cela ne fonctionne que sous Hyprland.
- Hors de Hyprland, le lancement de l'interface en terminal n'est pas comparé à une fenêtre ouverte. Le fichier de verrou `argvus-todo-tui.lock` dans `$XDG_RUNTIME_DIR` empêche seulement deux lancements au même moment.
- Sans option, lorsque la fenêtre est choisie, `argvus-todo` se comporte comme `--gui` : il met la fenêtre ouverte au premier plan et, sous Hyprland, bascule sur son espace de travail.
- L'ajout rapide (`argvus-todo quick-add`) est séparé et n'est pas concerné.

## Réglages

Ouvrez les réglages avec la virgule ou depuis la barre latérale. Les réglages ne sont enregistrés dans `config.toml` que lorsque vous les validez :

- **Interface** : `gui` ou `tui`, utilisée lorsqu'aucun paramètre n'est donné.
- **Afficher les terminées** : si les zones des tâches terminées s'affichent dépliées au départ.

La page des réglages affiche aussi le dossier des données, avec un bouton pour l'ouvrir.

## Où se trouvent vos données

Tout est conservé dans un seul dossier :

```text
~/.config/argvus/todo/        (ou $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               réglages, écrits seulement lorsque vous les enregistrez
├── data/argvus-todo.db       vos projets, sections et tâches
├── backups/sqlite/           sauvegardes SQLite
├── backups/json/             exports JSON créés par défaut
└── exports/                  dossier suggéré pour les exports
```

Les dossiers ne sont lisibles que par vous, et les fichiers sont privés à votre utilisateur. Les données ne contiennent aucun chemin de votre machine : le dossier peut donc être copié tel quel.

## Sauvegardes

Les sauvegardes se font dans la fenêtre (**Sauvegardes et export**, puis **Créer une sauvegarde**), dans l'interface en terminal (**b**, puis **c**), ou en ligne de commande :

```bash
argvus-todo backup                 # crée une sauvegarde maintenant
argvus-todo backups                # liste les sauvegardes, la plus récente en premier
argvus-todo backups --json         # la même liste en JSON
argvus-todo verify FILE            # vérifie une sauvegarde et compte son contenu
```

Une sauvegarde est un fichier SQLite complet, nommé par exemple `argvus-todo-2026-12-15_22-30-00.db`. Elle est cohérente même pendant l'utilisation de l'application. Les sauvegardes ne sont jamais supprimées automatiquement : supprimez vous-même les anciens fichiers lorsque vous n'en avez plus besoin.

### Restaurer

```bash
argvus-todo restore FILE
```

La restauration vérifie d'abord le fichier. Elle enregistre ensuite les données actuelles dans une sauvegarde de sécurité nommée `argvus-todo-before-restore-….db` dans `backups/sqlite/`, met à jour les anciennes sauvegardes au format actuel, puis remplace les données. Les fenêtres et les interfaces en terminal ouvertes affichent les données restaurées. Sans `--yes`, la commande demande confirmation dans un terminal et ne s'exécute pas sans terminal.

La même restauration est disponible dans les interfaces. Dans la fenêtre, ouvrez **Sauvegardes et export** (`b`) : la liste affiche chaque sauvegarde, et en choisir une demande une confirmation avant la restauration. **Restaurer depuis un fichier…** ouvre un sélecteur de fichiers. Dans l'interface en terminal, appuyez sur `b`, choisissez une sauvegarde avec Entrée, ou choisissez **Restaurer depuis un fichier…** pour saisir un chemin. La confirmation place d'abord le focus sur **Annuler**.

## Export et import JSON

L'export écrit tous les projets, sections et tâches, avec leur ordre, leur état de réalisation et leurs dates, dans un fichier JSON que vous pouvez lire sans ARGVUS TODO :

```bash
argvus-todo export-json                 # dans backups/json/
argvus-todo export-json ~/todo.json     # vers un chemin de votre choix
```

Vous pouvez aussi choisir **Exporter en JSON** sur la page des sauvegardes de la fenêtre (x dans l'interface en terminal).

```bash
argvus-todo import-json FILE            # demande confirmation
argvus-todo import-json FILE --yes      # importe sans demander
```

L'import **remplace toutes les données** par le contenu du fichier. Le fichier est entièrement vérifié au préalable ; s'il est invalide, rien ne change. Chaque section possède un champ `"collapsed"` (`true` ou `false`). La version du format reste 1 : un fichier sans ce champ s'importe avec toutes les sections développées, et les versions antérieures ignorent le champ. Lorsqu'il est valide, les données actuelles sont d'abord enregistrées dans une sauvegarde de sécurité nommée `argvus-todo-before-import-….db` dans `backups/sqlite/`.

La fenêtre et l'interface en terminal exportent et importent aussi. Sur la page **Sauvegardes et export**, **Exporter en JSON** enregistre le fichier dans le dossier par défaut, **Exporter en JSON vers…** demande une destination (un sélecteur de fichiers dans la fenêtre, un chemin dans l'interface en terminal), et **Importer un JSON…** remplace toutes les données par le fichier choisi après confirmation, avec **Annuler** en premier focus.

## Transférer vers un autre ordinateur

Copiez le dossier `~/.config/argvus/todo/` au même emplacement sur l'autre ordinateur, ou copiez seulement `backups/json/` ou un fichier d'export puis utilisez `import-json` là-bas. La copie fonctionne sur une autre installation Linux, et un dépôt de fichiers de configuration (dotfiles) peut l'emporter avec le reste de vos réglages.

## Base de données endommagée

Si `data/argvus-todo.db` est endommagée, ou n'est pas une base de données ARGVUS TODO, les interfaces affichent une indication. Pour récupérer, exécutez :

```bash
argvus-todo restore FILE
```

Le fichier endommagé n'est pas supprimé. Il est renommé `argvus-todo.db.damaged.<time>` à côté de la base, et la sauvegarde est restaurée dans une nouvelle base.

## Référence de la ligne de commande

| Commande | Rôle |
|---|---|
| `argvus-todo` | Ouvre l'interface choisie par paramètre ou réglages |
| `argvus-todo --gui`, `--tui` | Ouvre la fenêtre ou l'interface en terminal |
| `argvus-todo quick-add` | Ouvre la superposition d'ajout rapide |
| `argvus-todo backup` | Crée une sauvegarde SQLite |
| `argvus-todo backups [--json]` | Liste les sauvegardes |
| `argvus-todo verify FILE` | Vérifie une sauvegarde SQLite |
| `argvus-todo restore FILE [--yes]` | Remplace les données par une sauvegarde |
| `argvus-todo export-json [PATH]` | Exporte en JSON |
| `argvus-todo import-json FILE [--yes]` | Remplace les données par un export JSON |
| `argvus-todo --help`, `--version` | Aide et version |

`argvus todo` exécute les mêmes commandes lorsque le paquet `argvus` est installé.
