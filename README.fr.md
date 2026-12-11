# FoxLocker

<p>
<a href="README.md"><img src="docs/flags/us.svg" width="18" alt=""> English</a> ·
<a href="README.pt-BR.md"><img src="docs/flags/br.svg" width="18" alt=""> Português</a> ·
<a href="README.es.md"><img src="docs/flags/es.svg" width="18" alt=""> Español</a> ·
<img src="docs/flags/fr.svg" width="18" alt=""> <b>Français</b> ·
<a href="README.de.md"><img src="docs/flags/de.svg" width="18" alt=""> Deutsch</a> ·
<a href="README.ru.md"><img src="docs/flags/ru.svg" width="18" alt=""> Русский</a> ·
<a href="README.zh-CN.md"><img src="docs/flags/cn.svg" width="18" alt=""> 简体中文</a> ·
<a href="README.ja.md"><img src="docs/flags/jp.svg" width="18" alt=""> 日本語</a> ·
<a href="README.ko.md"><img src="docs/flags/kr.svg" width="18" alt=""> 한국어</a>
</p>

Un gestionnaire de mots de passe qui vit sur votre propre ordinateur. Sans compte, sans abonnement, sans rien envoyer à personne.

![FoxLocker](docs/en/main.png)

> Les écrans de l’application sont en anglais et en portugais. Les noms des boutons sont écrits ici tels qu’ils apparaissent à l’écran.

## Ce que vous obtenez

- **Une phrase ouvre tout.** Vous retenez une phrase. FoxLocker garde tous les autres mots de passe.
- **Vos mots de passe restent chez vous.** Ils sont enregistrés dans un fichier verrouillé, sur votre ordinateur. Il n’y a pas de serveur FoxLocker ni de compte à créer.
- **Une copie sur papier.** FoxLocker vous donne 24 mots à noter sur papier. Ils permettent de tout retrouver si l’ordinateur tombe en panne ou si vous oubliez la phrase.
- **Gratuit.** Sans formule payante, sans publicité. Le code est public.

## Télécharger

### Windows

1. Cliquez sur **[Télécharger FoxLocker pour Windows](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)**.
2. Ouvrez le fichier téléchargé. Il n’y a rien à installer.
3. La première fois, Windows affiche un avertissement bleu, parce que l’application est nouvelle et n’est pas enregistrée auprès de Microsoft. Cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**.

Fonctionne sous Windows 10 et 11.

### Linux

- **Ubuntu, Debian, Linux Mint et dérivées :** téléchargez **[foxlocker_amd64.deb](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker_amd64.deb)** et ouvrez-le, ou lancez `sudo apt install ./foxlocker_amd64.deb` dans le dossier où il a été enregistré. Il installe l’application et la commande `fox`.
- **Toute autre distribution :** téléchargez **[FoxLocker-x86_64.AppImage](https://github.com/motascientist/foxlocker/releases/latest/download/FoxLocker-x86_64.AppImage)**, rendez-le exécutable (`chmod +x FoxLocker-x86_64.AppImage`) et ouvrez-le.

Fonctionne sur les systèmes Intel/AMD 64 bits, à partir d’Ubuntu 22.04 ou de Debian 12. La copie sur GitHub nécessite que Git soit installé.

## Première fois : environ 5 minutes

![Première fois : environ 5 minutes](docs/fr/guide-first-time.png)

### 1. Ouvrez FoxLocker

Téléchargez-le et ouvrez-le, comme indiqué ci-dessus.

### 2. Cliquez sur **Create a vault** (créer un coffre)

Le coffre est le fichier verrouillé qui gardera vos mots de passe.

![Cliquez sur **Create a vault** (créer un coffre)](docs/en/welcome.png)

### 3. Choisissez l’emplacement et une phrase secrète

1. Cliquez sur **Choose where to save** et choisissez un dossier. Le dossier Documents convient.
2. Saisissez une phrase secrète (*Passphrase*) : quelques mots dont vous vous souviendrez. **Suggest** tire six mots au hasard.
3. Saisissez-la une seconde fois et cliquez sur **Create vault**.

La phrase secrète est la seule chose que vous taperez chaque jour. Personne ne peut la réinitialiser pour vous : choisissez quelque chose que vous n’oublierez pas.

![Choisissez l’emplacement et une phrase secrète](docs/en/create.png)

### 4. Notez les 24 mots sur papier

FoxLocker affiche 24 mots, une seule fois. Notez-les sur papier, dans l’ordre, et rangez le papier en lieu sûr, loin de l’ordinateur. Cochez ensuite **I wrote the words down and stored them**.

Vous en aurez besoin dans deux cas : sur un nouvel ordinateur, et si vous oubliez la phrase secrète.

![Notez les 24 mots sur papier](docs/en/recovery-words.png)

### 5. Enregistrez votre premier mot de passe

1. Cliquez sur **New**.
2. Remplissez **Title** (par exemple « E-mail »), **Username** (identifiant) et **Password** (mot de passe). **Generate** crée un mot de passe solide.
3. Cliquez sur **Save**.

Le même formulaire enregistre deux autres choses, à choisir en haut : un **API token** et une **Secure note**, c’est-à-dire n’importe quel texte privé.

![Enregistrez votre premier mot de passe](docs/en/new.png)

## Au quotidien

![Au quotidien](docs/fr/guide-every-day.png)

1. **Ouvrez FoxLocker et saisissez votre phrase secrète.** Les chaînes tournent environ une seconde et le coffre s’ouvre.
2. **Trouvez l’entrée.** Tapez une partie de son nom dans **Search** et cliquez dessus.
3. **Cliquez sur l’icône de copie, à côté du mot de passe.** L’icône de l’œil affiche le mot de passe à l’écran pendant 30 secondes.
4. **Collez-le là où il faut**, avec Ctrl+V.

FoxLocker efface le mot de passe copié après 30 secondes et se verrouille tout seul après 5 minutes sans utilisation. Les deux durées se règlent dans **Settings**.

| L’écran de déverrouillage | Une entrée, mot de passe affiché |
|---|---|
| ![L’écran de déverrouillage](docs/en/lock.png) | ![Une entrée, mot de passe affiché](docs/en/revealed.png) |

Pour ranger, cliquez sur **New folder** dans la colonne de gauche. Pour déplacer une entrée, cliquez sur **Edit** et choisissez un autre dossier.

## Récupérez vos mots de passe depuis Chrome ou Bitwarden

Inutile de retaper ce qu’une autre application conserve déjà. FoxLocker lit le fichier que cette application exporte.

1. **Exportez depuis l’autre application.** Chrome, Edge, Brave ou Firefox : dans les paramètres des mots de passe du navigateur, choisissez **Exporter les mots de passe**. Bitwarden : **Outils → Exporter le coffre**, format `.json`, sans mot de passe sur le fichier.
2. **Dans FoxLocker, ouvrez Settings → Import passwords** et cliquez sur **Choose the exported file**.
3. **Lisez la liste.** Les lignes du même site et du même identifiant deviennent une seule entrée. Si le même compte arrive avec des mots de passe différents, FoxLocker garde le plus récent lorsque le fichier indique les dates, et vous demande de choisir lorsqu’il ne les indique pas. Ce que le coffre contient déjà reste tel quel.
4. **Cliquez sur Import.** Les mots de passe non retenus ne sont pas perdus : ils restent dans la note de l’entrée.

![Récupérez vos mots de passe depuis Chrome ou Bitwarden](docs/en/import.png)

**1Password** ne demande aucun fichier. Avec son outil en ligne de commande (`op`) installé, cliquez sur **Fetch from 1Password** au même endroit : 1Password vous demande l’autorisation, puis la même liste s’ouvre.

Le fichier exporté contient vos mots de passe en clair. FoxLocker le supprime à la fin, sauf si vous décochez la case. Vous avez changé d’avis ? **Settings → Undo the last import** annule tout, tant que rien d’autre n’a été modifié.

Avec un agent IA, l’agent lance `fox import <fichier> --from chrome` (ou `bitwarden`). La même liste s’ouvre dans FoxLocker pour que vous la confirmiez, et l’agent n’apprend que les noms de ce qui est entré.

## Repérez les identifiants qui ne fonctionnent plus

Un coffre rempli au fil des années accumule des mots de passe qui ont été changés ailleurs. Chaque identifiant indique s’il a été vérifié : **Works**, **Does not work** ou **Never checked**.

- **Ouvrez l’identifiant et cliquez sur Test on the site.** FoxLocker indique à quel site il va se connecter, tente une seule connexion et inscrit le résultat dans l’entrée.
- **Cela fonctionne pour les sites dont FoxLocker connaît la connexion** (aujourd’hui : n8n et les sites protégés par l’authentification HTTP Basic). Pour tout autre site, il n’envoie rien et vous pose la question : connectez-vous vous-même et répondez **Yes** ou **No**.
- **Utilisez le filtre au-dessus de la liste** pour ne voir que les identifiants jamais vérifiés, ceux qui ne fonctionnent pas ou les **doublons** : deux entrées pour le même site et le même identifiant, dont l’une est en général périmée.

![Repérez les identifiants qui ne fonctionnent plus](docs/en/checked.png)

Changer le mot de passe ou l’identifiant d’une entrée efface sa marque. Avec un agent IA : `fox verify NOM` vous pose la question dans la fenêtre et ne donne à l’agent que le résultat.

## Gardez une copie en lieu sûr

Votre coffre est un fichier. Si l’ordinateur tombe en panne et qu’il n’existe aucune copie de ce fichier, les mots de passe sont perdus. Choisissez l’une de ces solutions :

| Où | Comment |
|---|---|
| **Un dossier dans le cloud** (le plus simple) | Au moment de créer le coffre, enregistrez-le dans votre dossier Google Drive, OneDrive ou Dropbox. Le fichier est verrouillé : le service de cloud ne peut pas lire vos mots de passe. |
| **Une clé USB** | Copiez-y le fichier du coffre de temps en temps. |
| **GitHub** (automatique, pour ceux qui l’utilisent déjà) | Créez un dépôt **privé** et vide. Dans FoxLocker, ouvrez **Settings → GitHub sync**, saisissez `utilisateur/dépôt` et cliquez sur **Connect**. Chaque modification y est ensuite enregistrée toute seule. Git doit être installé ; les détails sont dans les [notes techniques](docs/technical.md#github-sync) (en anglais). |

Vous avez déjà créé le coffre ailleurs ? Fermez FoxLocker, déplacez le fichier dans le dossier du cloud et rouvrez FoxLocker. Il indique **Vault not found** : cliquez sur **Open another vault** et choisissez le fichier.

## Un nouvel ordinateur

![Un nouvel ordinateur](docs/fr/guide-new-computer.png)

1. **Téléchargez FoxLocker sur le nouvel ordinateur et ouvrez-le.**
2. **Indiquez où se trouve votre coffre.**
   - Sur GitHub : cliquez sur **Use a GitHub repository**, saisissez `utilisateur/dépôt` et connectez.
   - Dans un dossier du cloud ou sur une clé USB : cliquez sur **Open an existing vault** et choisissez le fichier.
3. **Saisissez les 24 mots de votre papier.** FoxLocker affiche un écran appelé **New computer**.
4. **Choisissez une phrase secrète pour cet ordinateur** et cliquez sur **Set up this computer**.

La phrase secrète de l’ancien ordinateur ne fonctionne pas sur le nouveau, et c’est voulu : une copie de votre fichier ne sert à rien à qui n’a pas le papier.

![Un nouvel ordinateur](docs/en/new-computer.png)

## Avec un agent IA

FoxLocker permet à un agent IA, comme Claude Code, d’utiliser un mot de passe ou un jeton sans jamais le voir. L’agent demande, **vous cliquez sur un bouton pour autoriser**, et la valeur va directement au programme qui en a besoin.

![Avec un agent IA](docs/fr/guide-agent.png)

1. **Téléchargez [`fox.exe`](https://github.com/motascientist/foxlocker/releases/latest/download/fox.exe)** et enregistrez-le dans un dossier accessible au terminal de l’agent, par exemple à côté de votre projet. C’est la petite commande que l’agent utilise pour demander.
2. **Activez Agent access**, l’interrupteur en bas de la colonne de gauche de FoxLocker. Il est éteint au départ.
3. **Expliquez à l’agent comment demander.** Collez le texte de [AGENTS.md](AGENTS.md) (en anglais) dans les instructions de l’agent.
4. **Quand l’agent a besoin d’un secret, FoxLocker affiche une fenêtre** avec la commande qu’il veut lancer et les entrées demandées. Cliquez sur **Allow once** (autoriser une fois). **Always allow this command** ne redemande plus pour cette même commande, et **Deny** ne donne rien.
5. **FoxLocker exécute la commande avec la valeur.** La valeur n’atteint jamais l’agent ni son terminal : si le programme l’affiche, on lit `[NAME]`.

Pourquoi ce bouton existe : rien ne sort du coffre sans qu’une personne, devant l’écran, dise oui. L’agent voit le nom de vos entrées, jamais leur valeur. Si personne ne répond dans les deux minutes, la demande est refusée, et toutes les demandes sont listées dans **Activity**.

L’agent peut aussi demander à créer, remplacer ou supprimer une entrée. FoxLocker vous pose la question à chaque fois, et rien ne change sans votre accord.

![Avec un agent IA](docs/en/approve.png)

FoxLocker doit être ouvert et déverrouillé. Les commandes que l’agent peut utiliser sont dans les [notes techniques](docs/technical.md#scripts-and-ai-agents) (en anglais).

Sous Linux, la commande `fox` est fournie avec le `.deb`. Avec l’AppImage, téléchargez [`fox`](https://github.com/motascientist/foxlocker/releases/latest/download/fox-linux-x86_64), rendez-le exécutable (`chmod +x`) et placez-le dans un dossier de votre `PATH`.

## En cas de problème

| Ce qui s’est passé | Que faire |
|---|---|
| J’ai oublié la phrase secrète | Sur l’écran de déverrouillage, cliquez sur **Use the recovery words**, saisissez les 24 mots et choisissez une nouvelle phrase. |
| Mon ordinateur est en panne ou a été volé | Suivez **Un nouvel ordinateur**, avec votre copie du fichier du coffre. Celui qui détient l’ancien ordinateur a toujours besoin de votre phrase secrète pour ouvrir quoi que ce soit. |
| J’ai perdu le papier avec les 24 mots | Tant que vous pouvez encore ouvrir le coffre, allez dans **Settings → Show the recovery words** et notez-les de nouveau. |
| J’ai perdu la phrase secrète **et** les 24 mots | Le coffre ne peut plus être ouvert, ni par vous ni par personne. Il n’y a pas de porte dérobée ni de service à appeler. |
| Windows dit que le fichier peut être dangereux | Il le dit de toute application nouvelle dont l’auteur n’a pas acheté de certificat. Cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**. |
| Je ne veux ni les chaînes ni le son | **Settings → When the vault opens** : choisissez **Chains, no sound** ou **Nothing**. |
| FoxLocker indique que le coffre a changé en dehors de l’application | Quelque chose a été ajouté, modifié ou supprimé sans l’application : un autre ordinateur, la commande `fox` alors que l’application était fermée, une modification à la main ou quelqu’un qui a accès au fichier. Si c’était vous, cliquez sur **Confirm**. Cochez **Undo** pour tout ce que vous ne reconnaissez pas : l’entrée revient à l’état où cet ordinateur l’a vue la dernière fois. |
| FoxLocker indique que ce n’est pas le coffre que cet ordinateur connaît | La clé contenue dans le fichier a été remplacée : ce n’est plus votre coffre. Cliquez sur **Put back the copy this computer trusted**. Cet écran ne demande jamais votre phrase secrète ni vos 24 mots ; ne les saisissez nulle part à cause de lui. |

## Questions fréquentes

**Est-ce sûr ?**
Chaque mot de passe est chiffré sur votre ordinateur avant d’être enregistré, et la clé qui ouvre le fichier n’est jamais stockée dans le fichier. Le code est public : chacun peut le vérifier. Il n’a pas encore été examiné par une société de sécurité indépendante. Les détails sont dans [SECURITY.md](SECURITY.md) (en anglais).

**Faut-il une connexion internet ?**
Non. FoxLocker ne se connecte que lorsque vous le demandez : pour la copie GitHub, et lorsque vous cliquez sur **Test on the site**, qui ne s’adresse qu’à ce site.

**Remplit-il les mots de passe dans le navigateur à ma place ?**
Non. Vous copiez le mot de passe dans FoxLocker et vous le collez sur le site.

**Fonctionne-t-il sur téléphone ou sur Mac ?**
Pas encore. Windows et Linux uniquement.

**Combien ça coûte ?**
Rien.

## Pour les développeurs

La partie technique est dans [docs/technical.md](docs/technical.md) (en anglais) : le format du fichier, le chiffrement, toutes les commandes `fox` et la compilation de l’application. Le modèle de sécurité est dans [SECURITY.md](SECURITY.md).

## Licence

MIT. Polices : Instrument Sans et JetBrains Mono (SIL OFL). Icônes : Lucide (ISC). Drapeaux : flag-icons (MIT). Logos : Simple Icons (CC0) ; ce sont des marques de leurs propriétaires, affichées uniquement pour identifier les entrées.
