# FoxLocker

<p>
<a href="README.md"><img src="docs/flags/us.svg" width="18" alt=""> English</a> ·
<a href="README.pt-BR.md"><img src="docs/flags/br.svg" width="18" alt=""> Português</a> ·
<a href="README.es.md"><img src="docs/flags/es.svg" width="18" alt=""> Español</a> ·
<a href="README.fr.md"><img src="docs/flags/fr.svg" width="18" alt=""> Français</a> ·
<img src="docs/flags/de.svg" width="18" alt=""> <b>Deutsch</b> ·
<a href="README.ru.md"><img src="docs/flags/ru.svg" width="18" alt=""> Русский</a> ·
<a href="README.zh-CN.md"><img src="docs/flags/cn.svg" width="18" alt=""> 简体中文</a> ·
<a href="README.ja.md"><img src="docs/flags/jp.svg" width="18" alt=""> 日本語</a> ·
<a href="README.ko.md"><img src="docs/flags/kr.svg" width="18" alt=""> 한국어</a>
</p>

Ein Passwort-Manager, der ganz auf Ihrem eigenen Computer läuft. Ohne Konto, ohne Abo, ohne dass etwas an irgendwen gesendet wird.

![FoxLocker](docs/en/main.png)

> Die Oberfläche der App gibt es auf Englisch und Portugiesisch. Die Namen der Schaltflächen stehen hier so, wie sie auf dem Bildschirm erscheinen.

## Was Sie bekommen

- **Eine Passphrase öffnet alles.** Sie merken sich einen Satz. FoxLocker bewahrt alle anderen Passwörter auf.
- **Ihre Passwörter bleiben bei Ihnen.** Sie liegen in einer verschlossenen Datei auf Ihrem Computer. Es gibt keinen FoxLocker-Server und kein Konto, das angelegt werden muss.
- **Eine Sicherung auf Papier.** FoxLocker gibt Ihnen 24 Wörter zum Aufschreiben. Mit ihnen bekommen Sie alles zurück, wenn der Computer kaputtgeht oder Sie die Passphrase vergessen.
- **Kostenlos.** Keine Bezahlversion, keine Werbung. Der Code ist öffentlich.

## Herunterladen

### Windows

1. Klicken Sie auf **[FoxLocker für Windows herunterladen](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)**.
2. Öffnen Sie die heruntergeladene Datei. Es muss nichts installiert werden.
3. Beim ersten Mal zeigt Windows eine blaue Warnung, weil die App neu und bei Microsoft nicht registriert ist. Klicken Sie auf **Weitere Informationen** und dann auf **Trotzdem ausführen**.

Läuft unter Windows 10 und 11.

### Linux

- **Ubuntu, Debian, Linux Mint und Verwandte:** Laden Sie **[foxlocker_amd64.deb](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker_amd64.deb)** herunter und öffnen Sie die Datei, oder führen Sie `sudo apt install ./foxlocker_amd64.deb` in dem Ordner aus, in dem sie gespeichert wurde. Installiert werden die App und der Befehl `fox`.
- **Jede andere Distribution:** Laden Sie **[FoxLocker-x86_64.AppImage](https://github.com/motascientist/foxlocker/releases/latest/download/FoxLocker-x86_64.AppImage)** herunter, machen Sie die Datei ausführbar (`chmod +x FoxLocker-x86_64.AppImage`) und öffnen Sie sie.

Läuft auf 64-Bit-Systemen mit Intel- oder AMD-Prozessor ab Ubuntu 22.04 oder Debian 12. Für die Kopie auf GitHub muss Git installiert sein.

## Das erste Mal: etwa 5 Minuten

![Das erste Mal: etwa 5 Minuten](docs/de/guide-first-time.png)

### 1. FoxLocker öffnen

Laden Sie die App herunter und öffnen Sie sie, wie oben beschrieben.

### 2. Auf **Create a vault** klicken (Tresor anlegen)

Der Tresor ist die verschlossene Datei, in der Ihre Passwörter liegen werden.

![Auf **Create a vault** klicken (Tresor anlegen)](docs/en/welcome.png)

### 3. Speicherort und Passphrase wählen

1. Klicken Sie auf **Choose where to save** und wählen Sie einen Ordner. Der Ordner „Dokumente“ genügt.
2. Geben Sie eine Passphrase ein: ein paar Wörter, die Sie sich merken können. **Suggest** wählt sechs zufällige Wörter für Sie.
3. Geben Sie sie noch einmal ein und klicken Sie auf **Create vault**.

Die Passphrase ist das Einzige, was Sie jeden Tag eintippen. Niemand kann sie für Sie zurücksetzen. Wählen Sie also etwas, das Sie nicht vergessen.

![Speicherort und Passphrase wählen](docs/en/create.png)

### 4. Die 24 Wörter auf Papier schreiben

FoxLocker zeigt 24 Wörter, nur ein einziges Mal. Schreiben Sie sie in der richtigen Reihenfolge auf Papier und bewahren Sie das Papier an einem sicheren Ort auf, nicht beim Computer. Setzen Sie danach den Haken bei **I wrote the words down and stored them**.

Sie brauchen sie in zwei Fällen: auf einem neuen Computer und wenn Sie die Passphrase vergessen.

![Die 24 Wörter auf Papier schreiben](docs/en/recovery-words.png)

### 5. Das erste Passwort speichern

1. Klicken Sie auf **New**.
2. Füllen Sie **Title** (zum Beispiel „E-Mail“), **Username** (Benutzername) und **Password** (Passwort) aus. **Generate** erzeugt ein starkes Passwort.
3. Klicken Sie auf **Save**.

Dasselbe Formular speichert zwei weitere Dinge, die oben ausgewählt werden: ein **API token** und eine **Secure note**, also einen beliebigen privaten Text.

![Das erste Passwort speichern](docs/en/new.png)

## Jeden Tag

![Jeden Tag](docs/de/guide-every-day.png)

1. **FoxLocker öffnen und die Passphrase eingeben.** Die Ketten drehen sich etwa eine Sekunde, dann öffnet sich der Tresor.
2. **Den Eintrag finden.** Geben Sie einen Teil des Namens in **Search** ein und klicken Sie den Eintrag an.
3. **Auf das Kopier-Symbol neben dem Passwort klicken.** Das Augen-Symbol zeigt das Passwort 30 Sekunden lang auf dem Bildschirm.
4. **Dort einfügen, wo es gebraucht wird**, mit Strg+V.

FoxLocker löscht das kopierte Passwort nach 30 Sekunden und sperrt sich nach 5 Minuten ohne Nutzung selbst. Beide Zeiten lassen sich unter **Settings** ändern.

| Der Sperrbildschirm | Ein Eintrag mit sichtbarem Passwort |
|---|---|
| ![Der Sperrbildschirm](docs/en/lock.png) | ![Ein Eintrag mit sichtbarem Passwort](docs/en/revealed.png) |

Zum Ordnen klicken Sie in der linken Spalte auf **New folder**. Um einen Eintrag zu verschieben, klicken Sie auf **Edit** und wählen einen anderen Ordner.

## Passwörter aus Chrome oder Bitwarden übernehmen

Was eine andere App schon aufbewahrt, müssen Sie nicht noch einmal eintippen. FoxLocker liest die Datei, die diese App exportiert.

1. **Exportieren Sie aus der anderen App.** Chrome, Edge, Brave oder Firefox: in den Passwort-Einstellungen des Browsers **Passwörter exportieren** wählen. Bitwarden: **Werkzeuge → Tresor exportieren**, Format `.json`, ohne Passwort für die Datei.
2. **Öffnen Sie in FoxLocker Settings → Import passwords** und klicken Sie auf **Choose the exported file**.
3. **Lesen Sie die Liste.** Zeilen für dieselbe Website und denselben Benutzernamen werden zu einem Eintrag. Kam dasselbe Konto mit verschiedenen Passwörtern, behält FoxLocker das neueste, wenn die Datei die Daten nennt, und bittet Sie um die Wahl, wenn nicht. Was der Tresor schon enthält, bleibt unverändert.
4. **Klicken Sie auf Import.** Die nicht gewählten Passwörter gehen nicht verloren: Sie stehen in der Notiz des Eintrags.

![Passwörter aus Chrome oder Bitwarden übernehmen](docs/en/import.png)

**1Password** braucht keine Datei. Ist das zugehörige Kommandozeilenprogramm (`op`) installiert, klicken Sie an derselben Stelle auf **Fetch from 1Password**: 1Password bittet Sie um Erlaubnis, dann öffnet sich dieselbe Liste.

Die exportierte Datei enthält Ihre Passwörter im Klartext. FoxLocker löscht sie am Ende, sofern Sie das Häkchen nicht entfernen. Anders überlegt? **Settings → Undo the last import** nimmt alles zurück, solange seitdem nichts anderes geändert wurde.

Mit einem KI-Agenten führt der Agent `fox import <Datei> --from chrome` (oder `bitwarden`) aus. Dieselbe Liste öffnet sich in FoxLocker zur Bestätigung durch Sie, und der Agent erfährt nur die Namen dessen, was aufgenommen wurde.

## Finden Sie die Logins, die nicht mehr funktionieren

Ein Tresor, der sich über Jahre füllt, sammelt Passwörter, die anderswo geändert wurden. Jeder Login zeigt, ob er geprüft wurde: **Works**, **Does not work** oder **Never checked**.

- **Öffnen Sie den Login und klicken Sie auf Test on the site.** FoxLocker nennt die Website, mit der es sich verbindet, versucht genau eine Anmeldung und trägt das Ergebnis im Eintrag ein.
- **Das funktioniert bei Websites, deren Anmeldung FoxLocker kennt** (heute: n8n und Websites mit HTTP-Basic-Authentifizierung). Bei jeder anderen Website sendet es nichts und fragt stattdessen Sie: Melden Sie sich selbst an und antworten Sie mit **Yes** oder **No**.
- **Nutzen Sie den Filter über der Liste**, um nur die nie geprüften Logins zu sehen, die nicht funktionierenden oder die **doppelten**: zwei Einträge für dieselbe Website und denselben Benutzernamen, von denen einer meist veraltet ist.

![Finden Sie die Logins, die nicht mehr funktionieren](docs/en/checked.png)

Wird das Passwort oder der Benutzername eines Eintrags geändert, verschwindet seine Markierung. Mit einem KI-Agenten: `fox verify NAME` fragt Sie im Fenster und nennt dem Agenten nur das Ergebnis.

## Eine Kopie an einem sicheren Ort aufbewahren

Ihr Tresor ist eine einzige Datei. Geht der Computer kaputt und es gibt keine Kopie dieser Datei, sind die Passwörter verloren. Wählen Sie einen dieser Wege:

| Wo | Wie |
|---|---|
| **Ein Cloud-Ordner** (am einfachsten) | Speichern Sie den Tresor beim Anlegen in Ihrem Ordner von Google Drive, OneDrive oder Dropbox. Die Datei ist verschlossen, der Cloud-Dienst kann Ihre Passwörter also nicht lesen. |
| **Ein USB-Stick** | Kopieren Sie die Tresor-Datei von Zeit zu Zeit darauf. |
| **GitHub** (automatisch, für alle, die es schon nutzen) | Legen Sie ein leeres **privates** Repository an. Öffnen Sie in FoxLocker **Settings → GitHub sync**, geben Sie `benutzer/repository` ein und klicken Sie auf **Connect**. Von da an wird jede Änderung dort von selbst gespeichert. Git muss installiert sein; die Einzelheiten stehen in den [technischen Hinweisen](docs/technical.md#github-sync) (auf Englisch). |

Haben Sie den Tresor schon woanders angelegt? Schließen Sie FoxLocker, verschieben Sie die Datei in den Cloud-Ordner und öffnen Sie FoxLocker wieder. Es meldet **Vault not found**: Klicken Sie auf **Open another vault** und wählen Sie die Datei.

## Ein neuer Computer

![Ein neuer Computer](docs/de/guide-new-computer.png)

1. **FoxLocker auf dem neuen Computer herunterladen und öffnen.**
2. **Angeben, wo Ihr Tresor liegt.**
   - Auf GitHub: Klicken Sie auf **Use a GitHub repository**, geben Sie `benutzer/repository` ein und verbinden Sie.
   - In einem Cloud-Ordner oder auf einem USB-Stick: Klicken Sie auf **Open an existing vault** und wählen Sie die Datei.
3. **Die 24 Wörter vom Papier eingeben.** FoxLocker zeigt einen Bildschirm namens **New computer**.
4. **Eine Passphrase für diesen Computer wählen** und auf **Set up this computer** klicken.

Die Passphrase des alten Computers funktioniert auf dem neuen nicht, und das ist Absicht: Eine Kopie Ihrer Datei nützt niemandem, der das Papier nicht hat.

![Ein neuer Computer](docs/en/new-computer.png)

## Mit einem KI-Agenten

FoxLocker kann einen KI-Agenten wie Claude Code ein Passwort oder ein Token benutzen lassen, ohne dass er es je sieht. Der Agent fragt, **Sie erlauben es mit einem Klick**, und der Wert geht direkt an das Programm, das ihn braucht.

![Mit einem KI-Agenten](docs/de/guide-agent.png)

1. **Laden Sie [`fox.exe`](https://github.com/motascientist/foxlocker/releases/latest/download/fox.exe) herunter** und speichern Sie die Datei in einem Ordner, den das Terminal des Agenten erreicht, zum Beispiel neben Ihrem Projekt. Das ist der kleine Befehl, mit dem der Agent fragt.
2. **Schalten Sie Agent access ein**, den Schalter unten in der linken Spalte von FoxLocker. Er ist anfangs aus.
3. **Zeigen Sie dem Agenten, wie er fragt.** Fügen Sie den Text aus [AGENTS.md](AGENTS.md) (auf Englisch) in die Anweisungen des Agenten ein.
4. **Braucht der Agent ein Geheimnis, zeigt FoxLocker ein Fenster** mit dem Befehl, den er ausführen will, und den gewünschten Einträgen. Klicken Sie auf **Allow once** (einmal erlauben). **Always allow this command** fragt bei genau diesem Befehl nicht mehr nach, und **Deny** gibt nichts heraus.
5. **FoxLocker führt den Befehl mit dem Wert aus.** Der Wert erreicht weder den Agenten noch dessen Terminal: Gibt das Programm ihn aus, steht dort `[NAME]`.

Warum es die Schaltfläche gibt: Nichts verlässt den Tresor, ohne dass ein Mensch am Bildschirm zustimmt. Der Agent sieht die Namen Ihrer Einträge, nie die Werte. Antwortet zwei Minuten lang niemand, wird die Anfrage abgelehnt, und jede Anfrage steht unter **Activity**.

Der Agent kann auch darum bitten, einen Eintrag anzulegen, zu ersetzen oder zu löschen. FoxLocker fragt Sie jedes Mal, und ohne Ihre Zustimmung ändert sich nichts.

![Mit einem KI-Agenten](docs/en/approve.png)

FoxLocker muss geöffnet und entsperrt sein. Die Befehle, die der Agent benutzen kann, stehen in den [technischen Hinweisen](docs/technical.md#scripts-and-ai-agents) (auf Englisch).

Unter Linux ist der Befehl `fox` im `.deb` enthalten. Beim AppImage laden Sie [`fox`](https://github.com/motascientist/foxlocker/releases/latest/download/fox-linux-x86_64) herunter, machen die Datei ausführbar (`chmod +x`) und legen sie in einen Ordner Ihres `PATH`.

## Wenn etwas schiefgeht

| Was passiert ist | Was zu tun ist |
|---|---|
| Ich habe die Passphrase vergessen | Klicken Sie auf dem Sperrbildschirm auf **Use the recovery words**, geben Sie die 24 Wörter ein und wählen Sie eine neue Passphrase. |
| Mein Computer ist kaputt oder wurde gestohlen | Folgen Sie **Ein neuer Computer**, mit Ihrer Kopie der Tresor-Datei. Wer den alten Computer hat, braucht weiterhin Ihre Passphrase, um irgendetwas zu öffnen. |
| Ich habe das Papier mit den 24 Wörtern verloren | Solange Sie den Tresor noch öffnen können, gehen Sie zu **Settings → Show the recovery words** und schreiben Sie die Wörter erneut auf. |
| Ich habe die Passphrase **und** die 24 Wörter verloren | Der Tresor lässt sich nicht mehr öffnen, weder von Ihnen noch von sonst jemandem. Es gibt keine Hintertür und niemanden, den man anrufen könnte. |
| Windows meldet, die Datei könne gefährlich sein | Das meldet es bei jeder neuen App, deren Autor kein Zertifikat gekauft hat. Klicken Sie auf **Weitere Informationen** und dann auf **Trotzdem ausführen**. |
| Ich möchte weder Ketten noch Ton | **Settings → When the vault opens**: Wählen Sie **Chains, no sound** oder **Nothing**. |
| FoxLocker meldet, der Tresor sei außerhalb der App geändert worden | Etwas wurde ohne die App hinzugefügt, geändert oder entfernt: ein anderer Computer, der Befehl `fox` bei geschlossener App, eine Änderung von Hand oder jemand mit Zugriff auf die Datei. Waren Sie es, klicken Sie auf **Confirm**. Setzen Sie bei allem, was Sie nicht erkennen, das Häkchen **Undo**; dieser Eintrag wird wieder so, wie dieser Computer ihn zuletzt gesehen hat. |
| FoxLocker meldet, dies sei nicht der Tresor, den dieser Computer kennt | Der Schlüssel in der Datei wurde ausgetauscht; es ist nicht mehr Ihr Tresor. Klicken Sie auf **Put back the copy this computer trusted**. Dieser Bildschirm fragt nie nach Ihrer Passphrase oder den 24 Wörtern; geben Sie sie deswegen nirgends ein. |

## Häufige Fragen

**Ist das sicher?**
Jedes Passwort wird auf Ihrem Computer verschlüsselt, bevor es gespeichert wird, und der Schlüssel, der die Datei öffnet, liegt nie in der Datei selbst. Der Code ist öffentlich, jeder kann ihn prüfen. Eine unabhängige Sicherheitsfirma hat ihn noch nicht geprüft. Die Einzelheiten stehen in [SECURITY.md](SECURITY.md) (auf Englisch).

**Braucht es Internet?**
Nein. FoxLocker verbindet sich nur, wenn Sie es verlangen: für die GitHub-Kopie und wenn Sie auf **Test on the site** klicken; dann spricht es nur mit dieser einen Website.

**Trägt es Passwörter für mich im Browser ein?**
Nein. Sie kopieren das Passwort in FoxLocker und fügen es auf der Website ein.

**Läuft es auf dem Handy oder auf dem Mac?**
Noch nicht. Nur Windows und Linux.

**Was kostet es?**
Nichts.

## Für Entwickler

Die technische Seite steht in [docs/technical.md](docs/technical.md) (auf Englisch): das Dateiformat, die Verschlüsselung, alle `fox`-Befehle und das Bauen der App. Das Sicherheitsmodell steht in [SECURITY.md](SECURITY.md).

## Lizenz

MIT. Schriften: Instrument Sans und JetBrains Mono (SIL OFL). Symbole: Lucide (ISC). Flaggen: flag-icons (MIT). Markenzeichen: Simple Icons (CC0); sie sind Marken ihrer Inhaber und dienen nur dazu, Einträge zu kennzeichnen.
