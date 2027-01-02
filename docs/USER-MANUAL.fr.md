<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Horloge : guide

Horloge a quatre pages : Monde, Alarmes, Chronomètre et Minuteurs. Tout reste sur votre ordinateur.

## Monde

Saisissez le nom d’une ville et appuyez sur Entrée, ou choisissez l’une de celles qui sont proposées. Pour chaque ville, vous voyez l’heure et son avance ou son retard sur la vôtre. Vous voyez aussi quand le soleil se lève et se couche. Appuyez sur une ville pour trouver Supprimer.

Seules les villes qui ont leur propre fuseau horaire sont connues. Pour une autre, prenez une grande ville proche.

## Alarmes

Appuyez sur le plus. Deux roues montrent l’heure et les minutes. Tournez-les avec un doigt, la molette de la souris ou les flèches du clavier. Vous pouvez aussi appuyer sur un nombre visible.

Au-dessous, vous pouvez donner un nom, un son et les jours où l’alarme se répète. Sans jour choisi, elle sonne une seule fois. La coche règle l’alarme, et la croix laisse tout comme avant.

Le clavier va plus vite : tapez `730` et appuyez sur Entrée. Quand une roue a tous ses chiffres, la suivante prend le relais.

La prochaine alarme indique le temps qui reste. Appuyez sur une alarme pour la modifier ou la supprimer. Son interrupteur la désactive sans la supprimer. « Annuler » rétablit ce que vous venez de supprimer.

Quand elle sonne, Échap l’arrête. Presque toutes les autres touches donnent 9 minutes de plus. Une main endormie ne peut donc pas l’arrêter par erreur.

- **La fenêtre peut être fermée.** L’alarme sonne quand même, tant que votre session est ouverte.
- **Après un redémarrage,** les alarmes sonnent dès que vous avez ouvert votre session.
- **L’ordinateur reste actif.** Sur Beonux, il ne se met pas en veille de lui-même avant une alarme ou un minuteur. L’écran s’éteint quand même. Sur batterie, la consommation augmente.
- **Un ordinateur en veille n’est pas réveillé.** Fermer l’ordinateur, choisir Veille ou l’éteindre empêche une alarme de sonner. Une alarme en retard de plus de 15 minutes ne sonne pas. Horloge signale qu’elle a été manquée.
- **Au changement d’heure,** une alarme placée dans l’heure qui revient deux fois sonne la première fois. Si son heure est sautée, elle sonne plus tard, du même décalage que l’horloge.

## Minuteurs

Réglez les roues sur les heures, les minutes et les secondes, puis appuyez sur le bouton rond. Quand un minuteur tourne, le plus ouvre les roues pour un autre. Le nom et le son sont facultatifs. Les chiffres que vous tapez vont d’abord aux minutes, puis aux secondes. La croix remet les roues sur cinq minutes.

Plusieurs minuteurs peuvent tourner en même temps, chacun jusqu’à 24 heures. Ils sont en haut, avec un anneau qui montre le temps restant. Le bouton dans l’anneau met un minuteur en pause, puis le relance. Appuyez sur sa ligne pour ajouter une minute ou pour le terminer.

Un minuteur ne réveille pas non plus un ordinateur en veille. Il sonne dès que l’ordinateur se réveille, quel que soit le retard.

Sous les roues se trouvent vos huit derniers minuteurs. Leur bouton rond en relance un, avec le même nom et le même son. Appuyez sur une ligne pour trouver Supprimer.

## Chronomètre

Démarrez-le, prenez un tour, arrêtez-le, puis réinitialisez-le. Il continue quand la fenêtre est fermée. À partir de deux tours, vous voyez le plus rapide et le plus lent. Il y a de la place pour 999 tours.

## Touches

| Touche | Ce qu’elle fait |
| :--- | :--- |
| Ctrl+1 à Ctrl+4 | Aller à une page |
| Ctrl+N | Les roues pour une nouvelle alarme |
| Ctrl+T | Les roues pour un nouveau minuteur |
| Une lettre | Commence à chercher une ville, dans Monde |
| Un chiffre | Tourne les roues, dans Alarmes et Minuteurs |
| Haut, Bas | Tourner une roue d’un cran |
| Entrée | Règle l’alarme ou démarre le minuteur, sur une roue ou dans le nom |
| Échap | Quitte les roues, dans Alarmes et Minuteurs |
| Ctrl+Z | Rétablit ce qui a été supprimé en dernier |
| Espace, L | Démarrer ou arrêter, et prendre un tour, dans Chronomètre |
| F1 | Ce guide |
| Ctrl+W, Ctrl+Q | Fermer la fenêtre |

`beonux-clock-window --page=alarms` ouvre la fenêtre à une page : `world`, `alarms`, `timers` ou `stopwatch`.

## La commande

`beonux-clock` dit ce que l’horloge sait, pour une barre ou un autre programme.

| Commande | Ce qu’elle fait |
| :--- | :--- |
| `beonux-clock status --json` | Écrit tout sur une ligne de JSON |
| `beonux-clock status --follow` | Écrit cette ligne, puis de nouveau après chaque changement, tant que quelqu’un la lit |
| `beonux-clock plan` | Demande à systemd de sonner à la prochaine alarme ou au prochain minuteur. La fenêtre le fait après chaque changement. Vous n’en avez besoin qu’après avoir modifié le fichier vous-même |
| `beonux-clock --version`, `-V` | Écrit la version |
| `beonux-clock --help`, `-h` | Écrit une aide courte |

Elle se termine par un nombre :

- 0 : tout va bien
- 1 : un fichier est illisible, ou systemd ne garde pas le plan
- 2 : la commande est mal écrite

## Le JSON

| Nom | Ce que c’est |
| :--- | :--- |
| `version` | 1. Ce nombre augmente quand un programme qui lit la ligne doit changer |
| `now` | L’instant présent, en secondes depuis 1970 |
| `next_alarm` | `null`, ou la prochaine alarme : son `id`, son nom `name`, l’instant `at` en secondes depuis 1970, et l’heure `time` |
| `timers` | Chaque minuteur : `id`, `name`, `state` (`runs`, `paused` ou `over`), `length_ms`, `end_ms` quand il tourne et `left_ms` quand il est en pause |
| `stopwatch` | `since_ms`, le moment du démarrage, ou `null` ; et `before_ms`, le temps déjà compté avant |
| `cities` | Chaque ville : `zone`, `city`, `country`, `offset` en secondes par rapport à UTC, `offset_until`, quand cela change, `time`, `day` (1 pour demain, -1 pour hier), `sunrise`, `sunset` et `is_day` |

Un programme peut faire lui-même le compte à rebours à partir de `end_ms`. `--follow` n’écrit donc rien quand seul le temps passe.

## Le fichier

`~/.local/state/beonux-clock/clock.txt` contient un élément par ligne. Vous pouvez le modifier avec un éditeur. Une ligne incomprise est ignorée.

```text
city Asia/Tokyo
alarm 1 450 31 on - bell Debout
timer 2 600000 paused 420000 chimes Thé
recent 600 chimes Thé
```

| Ligne | Ce qui suit |
| :--- | :--- |
| `city` | Le nom d’un fuseau horaire, comme dans `/usr/share/zoneinfo` |
| `alarm` | Numéro, minutes après minuit, jours, `on` ou `off`, quand elle sonne de nouveau ou `-`, son, nom. Les jours sont une somme : lundi 1, mardi 2, mercredi 4, jeudi 8, vendredi 16, samedi 32, dimanche 64. 0 sonne une seule fois |
| `timer` | Numéro, durée, `runs` avec sa fin ou `paused` avec ce qui reste, son, nom. Les durées sont en millisecondes |
| `recent` | Un minuteur déjà utilisé : sa durée en secondes, son, nom. Les 8 derniers sont gardés |
| `watch` | Ce que le chronomètre avait compté, et quand il a démarré. Chaque `round` qui suit est un tour |

Il y a de la place pour 99 alarmes, 99 minuteurs et 99 villes. Un nom a au plus 60 lettres. Les sons sont `bell`, `chimes`, `wood` et `pulse` ; tout autre nom donne la cloche.

## Réglages

`TZ=Asia/Tokyo` fait prendre au programme un autre fuseau que celui de l’ordinateur. `TZDIR` indique un autre dossier de fuseaux horaires, et `XDG_STATE_HOME` un autre endroit pour le fichier.
