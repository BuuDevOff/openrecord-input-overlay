# Guide

[In English](guide.en.md)

## L'ajouter à une scène

1. Installez OR Input Overlay depuis le Marketplace, activez-le, et autorisez ce
   qu'il demande : dessiner une source, connaître vos appuis, proposer des
   raccourcis.
2. Dans Production, choisissez **Ajouter une source > Plugin**, puis
   **OR Input Overlay**.
3. Choisissez une disposition dans les réglages de la source.

Ajoutez la source plusieurs fois pour placer un clavier et une manette à part :
chacune a ses propres réglages.

## Réglages

| Réglage | Ce qu'il fait |
|---|---|
| Disposition | touches de jeu, touches de jeu et souris, clavier complet, 60 %, souris, manette A ou B, ou votre fichier |
| Fichier de disposition | votre disposition, avec **Ma disposition** seulement |
| Clavier | ce qui est écrit : QWERTY, AZERTY France ou AZERTY Belgique. Les deux AZERTY ont aussi la touche Entrée et la touche en plus des claviers européens |
| Manette | laquelle, quand plusieurs sont branchées |
| Apparence | Nuit, Touches en relief, Papier, Contour, ou vos couleurs |
| Couleur à l'appui | pour les touches, boutons, sticks et gâchettes |
| Couleur des touches, des textes | avec **Mes couleurs** seulement |
| Plaque derrière les touches | le fond arrondi |
| Taille | de 50 à 200 %. Préférez-la à l'étirement de la source : l'image reste nette |
| Direction de la souris : sensibilité | plus haute, l'aiguille va plus loin pour le même mouvement |
| Sticks : zone morte | la partie de la course qui compte comme repos |
| Historique des appuis | éteint au départ, voir plus bas |

Le réglage du clavier change ce qui est écrit, pas la touche qui s'allume. La touche
à gauche du S est `A` en QWERTY et `Q` en AZERTY : pour le plugin, c'est la même.

## L'historique

Il donne les derniers appuis, le plus récent en premier, à côté de la disposition.
Les touches tenues ensemble partagent une ligne, et une répétition est comptée. Vous
choisissez le nombre de lignes, de 1 à 8, et leur durée, de 1 à 10 secondes.

Les lettres, les chiffres et les signes n'y sont **pas** : Ctrl + C montre seulement
Ctrl. Pour les ajouter, activez **Lettres dans l'historique**. Vos spectateurs
pourraient alors lire un mot de passe que vous tapez.

## Le masquer tout de suite

Trois actions peuvent avoir un raccourci de votre choix :

| Action | Ce qu'elle fait |
|---|---|
| Masquer tout de suite | n'affiche plus rien, et plus rien n'est lu |
| Afficher de nouveau | |
| Masquer ou afficher | un raccourci pour les deux |

**Masquer tout de suite** n'affiche jamais : appuyez deux fois sans crainte.

Un petit signe avec deux barres veut dire qu'OpenRecord ne transmet pas les touches
pour l'instant.

## Vos touches restent les vôtres

- Le plugin garde en mémoire ce qui est tenu en ce moment et, si vous l'activez, les
  quelques lignes de l'historique. Il n'écrit aucun fichier, n'envoie rien, et ne
  reconstitue jamais un texte.
- Une touche absente de la disposition est oubliée dès son arrivée.
- Il ne demande que les appareils affichés, et aucun quand il est masqué ou hors de
  l'écran.
- Un clavier complet montre vos touches en direct : qui regarde peut lire ce que
  vous tapez, même sans historique. Préférez les touches de jeu, et donnez un
  raccourci à **Masquer tout de suite**.

## Votre propre disposition

Une disposition est un fichier JSON : [le format, en anglais](layout-format.md).
Prenez l'une des [nôtres](../layouts), changez-la, et choisissez **Ma disposition**.
Quand le fichier a une erreur, la source dit laquelle et où.
