"""Draws the guides of the README as BPMN diagrams: what to do the first time,
every day, on a new computer, and with an AI agent. The numbers match the
steps of the README. Saves docs/<lang>/guide-*.png for every language.
Usage: python tools/diagram.py [lang ...]"""
import functools, html, http.server, pathlib, sys, threading
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
BG, PANEL, BAND, LINE, INK, MUTED, FLOW, RED = "#0b0b0c", "#101011", "#17171a", "#2d2d32", "#f3f3f4", "#a4a4ad", "#7c7c86", "#ff1e1e"
W, TW, TH = 1120, 286, 92
C1, C2, C3 = 150, 468, 786          # the three task columns

# The app's interface exists in English and Portuguese. In the other
# languages the button names stay in English, as they are on the screen.
TEXT = {
    "en": dict(
        first="First time", daily="Every day", move="New computer",
        f=[("Download foxlocker.exe and open it", "Windows asks once: More info → Run anyway"),
           ("Click “Create a vault”", "The vault is the locked file that holds your passwords"),
           ("Choose where to save it and a passphrase", "“Suggest” picks six random words for you"),
           ("Write the 24 words on paper", "They are shown only once"),
           ("Click “New” and save your first password", "Title, username, password → Save")],
        f_end="Vault ready",
        d=[("Open FoxLocker and type your passphrase", "The vault opens in about a second"),
           ("Find the entry", "Type part of its name in “Search”"),
           ("Click the copy icon next to the password", "The eye icon shows it for 30 seconds"),
           ("Paste it where you need it", "Ctrl+V on the website or program")],
        d_end="Done",
        d_note=["FoxLocker clears the copied password", "after 30 seconds and locks itself", "after 5 minutes without use."],
        m1=("Download FoxLocker and open it", "On the new computer"),
        m_ask=["Where is your", "vault file?"], m_a="On GitHub", m_b="In a folder or pendrive",
        m2a=("Click “Use a GitHub repository”", "Type owner/name and connect"),
        m2b=("Click “Open an existing vault”", "Pick the file vault.fox.env"),
        m3=("Type the 24 words from your paper", "FoxLocker shows “New computer”"),
        m4=("Choose a passphrase for this computer", "Then click “Set up this computer”"),
        m_end="Everything is back",
        agent="With an AI agent", lanes=("AI agent", "FoxLocker", "You"),
        g=[("Needs a secret to run a command", "It asks with: fox run --only API_KEY -- …"),
           ("Shows the request on your screen", "The command and the entries it asks for"),
           ("Click “Allow once”", "Or “Always allow this command”, or “Deny”"),
           ("Gives the value to that command only", "If it is printed, it shows as [API_KEY]"),
           ("Gets the result, never the secret", "")],
        g_end="Done",
    ),
    "pt": dict(
        first="Primeira vez", daily="No dia a dia", move="Computador novo",
        f=[("Baixe o foxlocker.exe e abra", "O Windows pergunta uma vez: Mais informações → Executar assim mesmo"),
           ("Clique em “Criar cofre”", "O cofre é o arquivo trancado que guarda as suas senhas"),
           ("Escolha onde salvar e a frase-mestra", "“Sugerir” sorteia seis palavras para você"),
           ("Anote as 24 palavras no papel", "Elas aparecem uma única vez"),
           ("Clique em “Novo” e guarde a primeira senha", "Título, usuário, senha → Salvar")],
        f_end="Cofre pronto",
        d=[("Abra o FoxLocker e digite a frase-mestra", "O cofre abre em cerca de um segundo"),
           ("Ache o item", "Digite parte do nome em “Buscar”"),
           ("Clique em copiar, ao lado da senha", "O olho mostra a senha por 30 segundos"),
           ("Cole onde precisar", "Ctrl+V no site ou no programa")],
        d_end="Pronto",
        d_note=["O FoxLocker apaga a senha copiada", "depois de 30 segundos e se tranca sozinho", "depois de 5 minutos sem uso."],
        m1=("Baixe o FoxLocker e abra", "No computador novo"),
        m_ask=["Onde está o arquivo", "do cofre?"], m_a="No GitHub", m_b="Numa pasta ou pendrive",
        m2a=("Clique em “Usar um repositório do GitHub”", "Digite usuario/repositorio e conecte"),
        m2b=("Clique em “Abrir cofre existente”", "Escolha o arquivo vault.fox.env"),
        m3=("Digite as 24 palavras do papel", "O FoxLocker mostra “Computador novo”"),
        m4=("Escolha a frase-mestra deste computador", "Depois clique em “Configurar este computador”"),
        m_end="Tudo de volta",
        agent="Com um agente de IA", lanes=("Agente de IA", "FoxLocker", "Você"),
        g=[("Precisa de um segredo para rodar um comando", "Ele pede com: fox run --only API_KEY -- …"),
           ("Mostra o pedido na sua tela", "O comando e os itens que ele pede"),
           ("Clique em “Permitir uma vez”", "Ou “Sempre permitir este comando”, ou “Negar”"),
           ("Entrega o valor só àquele comando", "Se for impresso, aparece como [API_KEY]"),
           ("Recebe o resultado, nunca o segredo", "")],
        g_end="Pronto",
    ),
    "es": dict(
        first="Primera vez", daily="Cada día", move="Equipo nuevo",
        f=[("Descarga foxlocker.exe y ábrelo", "Windows pregunta una vez: Más información → Ejecutar de todas formas"),
           ("Haz clic en “Create a vault”", "La bóveda es el archivo cerrado que guarda tus contraseñas"),
           ("Elige dónde guardarla y una frase maestra", "“Suggest” elige seis palabras al azar"),
           ("Escribe las 24 palabras en papel", "Solo se muestran una vez"),
           ("Haz clic en “New” y guarda tu primera contraseña", "Title, Username, Password → Save")],
        f_end="Bóveda lista",
        d=[("Abre FoxLocker y escribe tu frase maestra", "La bóveda se abre en un segundo"),
           ("Busca la entrada", "Escribe parte del nombre en “Search”"),
           ("Haz clic en el icono de copiar, junto a la contraseña", "El icono del ojo la muestra 30 segundos"),
           ("Pégala donde la necesites", "Ctrl+V en el sitio web o el programa")],
        d_end="Listo",
        d_note=["FoxLocker borra la contraseña copiada", "a los 30 segundos y se bloquea solo", "tras 5 minutos sin uso."],
        m1=("Descarga FoxLocker y ábrelo", "En el equipo nuevo"),
        m_ask=["¿Dónde está el archivo", "de tu bóveda?"], m_a="En GitHub", m_b="En carpeta o USB",
        m2a=("Haz clic en “Use a GitHub repository”", "Escribe usuario/repositorio y conecta"),
        m2b=("Haz clic en “Open an existing vault”", "Elige el archivo vault.fox.env"),
        m3=("Escribe las 24 palabras de tu papel", "FoxLocker muestra “New computer”"),
        m4=("Elige una frase maestra para este equipo", "Luego haz clic en “Set up this computer”"),
        m_end="Todo de vuelta",
        agent="Con un agente de IA", lanes=("Agente de IA", "FoxLocker", "Tú"),
        g=[("Necesita un secreto para ejecutar un comando", "Lo pide con: fox run --only API_KEY -- …"),
           ("Muestra la solicitud en tu pantalla", "El comando y las entradas que pide"),
           ("Haz clic en “Allow once”", "O “Always allow this command”, o “Deny”"),
           ("Entrega el valor solo a ese comando", "Si se imprime, aparece como [API_KEY]"),
           ("Recibe el resultado, nunca el secreto", "")],
        g_end="Listo",
    ),
    "fr": dict(
        first="Première fois", daily="Au quotidien", move="Nouvel ordinateur",
        f=[("Téléchargez foxlocker.exe et ouvrez-le", "Windows demande une fois : Informations complémentaires → Exécuter quand même"),
           ("Cliquez sur « Create a vault »", "Le coffre est le fichier verrouillé qui garde vos mots de passe"),
           ("Choisissez l’emplacement et une phrase secrète", "« Suggest » tire six mots au hasard"),
           ("Notez les 24 mots sur papier", "Ils ne s’affichent qu’une fois"),
           ("Cliquez sur « New » et enregistrez un premier mot de passe", "Title, Username, Password → Save")],
        f_end="Coffre prêt",
        d=[("Ouvrez FoxLocker et saisissez votre phrase secrète", "Le coffre s’ouvre en une seconde"),
           ("Trouvez l’entrée", "Tapez une partie du nom dans « Search »"),
           ("Cliquez sur l’icône de copie, à côté du mot de passe", "L’icône de l’œil l’affiche 30 secondes"),
           ("Collez-le là où il faut", "Ctrl+V sur le site ou dans le programme")],
        d_end="Terminé",
        d_note=["FoxLocker efface le mot de passe copié", "après 30 secondes et se verrouille", "après 5 minutes sans utilisation."],
        m1=("Téléchargez FoxLocker et ouvrez-le", "Sur le nouvel ordinateur"),
        m_ask=["Où se trouve le fichier", "de votre coffre ?"], m_a="Sur GitHub", m_b="Dossier ou clé USB",
        m2a=("Cliquez sur « Use a GitHub repository »", "Saisissez utilisateur/dépôt et connectez"),
        m2b=("Cliquez sur « Open an existing vault »", "Choisissez le fichier vault.fox.env"),
        m3=("Saisissez les 24 mots de votre papier", "FoxLocker affiche « New computer »"),
        m4=("Choisissez une phrase secrète pour cet ordinateur", "Puis cliquez sur « Set up this computer »"),
        m_end="Tout est revenu",
        agent="Avec un agent IA", lanes=("Agent IA", "FoxLocker", "Vous"),
        g=[("A besoin d’un secret pour lancer une commande", "Il demande avec : fox run --only API_KEY -- …"),
           ("Affiche la demande sur votre écran", "La commande et les entrées demandées"),
           ("Cliquez sur « Allow once »", "Ou « Always allow this command », ou « Deny »"),
           ("Donne la valeur à cette commande seulement", "Si elle est affichée, on lit [API_KEY]"),
           ("Reçoit le résultat, jamais le secret", "")],
        g_end="Terminé",
    ),
    "de": dict(
        first="Das erste Mal", daily="Jeden Tag", move="Neuer Computer",
        f=[("foxlocker.exe herunterladen und öffnen", "Windows fragt einmal: Weitere Informationen → Trotzdem ausführen"),
           ("Auf „Create a vault“ klicken", "Der Tresor ist die verschlossene Datei mit Ihren Passwörtern"),
           ("Speicherort und Passphrase wählen", "„Suggest“ wählt sechs zufällige Wörter"),
           ("Die 24 Wörter auf Papier schreiben", "Sie werden nur einmal angezeigt"),
           ("Auf „New“ klicken und das erste Passwort speichern", "Title, Username, Password → Save")],
        f_end="Tresor bereit",
        d=[("FoxLocker öffnen und die Passphrase eingeben", "Der Tresor öffnet sich in etwa einer Sekunde"),
           ("Den Eintrag finden", "Einen Teil des Namens in „Search“ eingeben"),
           ("Auf das Kopier-Symbol neben dem Passwort klicken", "Das Augen-Symbol zeigt es 30 Sekunden lang"),
           ("Dort einfügen, wo es gebraucht wird", "Strg+V auf der Website oder im Programm")],
        d_end="Fertig",
        d_note=["FoxLocker löscht das kopierte Passwort", "nach 30 Sekunden und sperrt sich", "nach 5 Minuten ohne Nutzung selbst."],
        m1=("FoxLocker herunterladen und öffnen", "Auf dem neuen Computer"),
        m_ask=["Wo liegt Ihre", "Tresor-Datei?"], m_a="Auf GitHub", m_b="Ordner oder USB-Stick",
        m2a=("Auf „Use a GitHub repository“ klicken", "Benutzer/Repository eingeben und verbinden"),
        m2b=("Auf „Open an existing vault“ klicken", "Die Datei vault.fox.env auswählen"),
        m3=("Die 24 Wörter vom Papier eingeben", "FoxLocker zeigt „New computer“"),
        m4=("Eine Passphrase für diesen Computer wählen", "Dann auf „Set up this computer“ klicken"),
        m_end="Alles wieder da",
        agent="Mit einem KI-Agenten", lanes=("KI-Agent", "FoxLocker", "Sie"),
        g=[("Braucht ein Geheimnis für einen Befehl", "Er fragt mit: fox run --only API_KEY -- …"),
           ("Zeigt die Anfrage auf Ihrem Bildschirm", "Der Befehl und die gewünschten Einträge"),
           ("Auf „Allow once“ klicken", "Oder „Always allow this command“ oder „Deny“"),
           ("Gibt den Wert nur an diesen Befehl", "Wird er ausgegeben, steht dort [API_KEY]"),
           ("Erhält das Ergebnis, nie das Geheimnis", "")],
        g_end="Fertig",
    ),
    "ru": dict(
        first="Первый раз", daily="Каждый день", move="Новый компьютер",
        f=[("Скачайте foxlocker.exe и откройте", "Windows спросит один раз: Подробнее → Выполнить в любом случае"),
           ("Нажмите «Create a vault»", "Хранилище — это запертый файл с вашими паролями"),
           ("Выберите место и парольную фразу", "«Suggest» подберёт шесть случайных слов"),
           ("Запишите 24 слова на бумаге", "Они показываются только один раз"),
           ("Нажмите «New» и сохраните первый пароль", "Title, Username, Password → Save")],
        f_end="Хранилище готово",
        d=[("Откройте FoxLocker и введите парольную фразу", "Хранилище открывается за секунду"),
           ("Найдите запись", "Введите часть названия в «Search»"),
           ("Нажмите значок копирования рядом с паролем", "Значок глаза показывает пароль 30 секунд"),
           ("Вставьте, где нужно", "Ctrl+V на сайте или в программе")],
        d_end="Готово",
        d_note=["FoxLocker стирает скопированный пароль", "через 30 секунд и сам блокируется", "через 5 минут без действий."],
        m1=("Скачайте FoxLocker и откройте", "На новом компьютере"),
        m_ask=["Где лежит файл", "хранилища?"], m_a="На GitHub", m_b="В папке или на флешке",
        m2a=("Нажмите «Use a GitHub repository»", "Введите владелец/репозиторий и подключитесь"),
        m2b=("Нажмите «Open an existing vault»", "Выберите файл vault.fox.env"),
        m3=("Введите 24 слова с бумаги", "FoxLocker покажет «New computer»"),
        m4=("Выберите парольную фразу для этого компьютера", "Затем нажмите «Set up this computer»"),
        m_end="Всё на месте",
        agent="С ИИ-агентом", lanes=("ИИ-агент", "FoxLocker", "Вы"),
        g=[("Нужен секрет, чтобы выполнить команду", "Он просит так: fox run --only API_KEY -- …"),
           ("Показывает запрос на вашем экране", "Команда и записи, которые она просит"),
           ("Нажмите «Allow once»", "Или «Always allow this command», или «Deny»"),
           ("Передаёт значение только этой команде", "При выводе вместо него будет [API_KEY]"),
           ("Получает результат, но не секрет", "")],
        g_end="Готово",
    ),
    "zh-CN": dict(
        first="第一次使用", daily="日常使用", move="新电脑",
        f=[("下载 foxlocker.exe 并打开", "Windows 会询问一次：更多信息 → 仍要运行"),
           ("点击“Create a vault”", "保险库是保存你所有密码的加锁文件"),
           ("选择保存位置并设置主密码", "“Suggest”会随机挑选六个单词"),
           ("把 24 个单词抄在纸上", "它们只显示一次"),
           ("点击“New”，保存第一个密码", "Title、Username、Password → Save")],
        f_end="保险库已就绪",
        d=[("打开 FoxLocker，输入主密码", "保险库大约一秒打开"),
           ("找到条目", "在“Search”里输入名称的一部分"),
           ("点击密码旁边的复制图标", "眼睛图标会显示密码 30 秒"),
           ("粘贴到需要的地方", "在网站或程序里按 Ctrl+V")],
        d_end="完成",
        d_note=["FoxLocker 会在 30 秒后清除已复制的密码，", "并在 5 分钟不使用后自动锁定。"],
        m1=("下载 FoxLocker 并打开", "在新电脑上"),
        m_ask=["你的保险库文件", "在哪里？"], m_a="在 GitHub 上", m_b="在文件夹或 U 盘里",
        m2a=("点击“Use a GitHub repository”", "输入 用户名/仓库名 并连接"),
        m2b=("点击“Open an existing vault”", "选择 vault.fox.env 文件"),
        m3=("输入纸上的 24 个单词", "FoxLocker 会显示“New computer”"),
        m4=("为这台电脑设置主密码", "然后点击“Set up this computer”"),
        m_end="全部恢复",
        agent="配合 AI 智能体使用", lanes=("AI 智能体", "FoxLocker", "你"),
        g=[("运行命令需要一个机密值", "它这样请求：fox run --only API_KEY -- …"),
           ("在你的屏幕上显示这个请求", "要运行的命令和它想要的条目"),
           ("点击“Allow once”", "或“Always allow this command”，或“Deny”"),
           ("只把值交给这条命令", "如果被打印出来，会显示为 [API_KEY]"),
           ("得到结果，但看不到机密值", "")],
        g_end="完成",
    ),
    "ja": dict(
        first="はじめて使うとき", daily="毎日の使い方", move="新しいパソコン",
        f=[("foxlocker.exe をダウンロードして開く", "Windows が一度だけ確認します：詳細情報 → 実行"),
           ("「Create a vault」をクリック", "保管庫は、パスワードをしまう鍵付きのファイルです"),
           ("保存場所とパスフレーズを決める", "「Suggest」でランダムな 6 単語を提案"),
           ("24 個の単語を紙に書き写す", "表示されるのは一度だけです"),
           ("「New」をクリックして最初のパスワードを保存", "Title、Username、Password → Save")],
        f_end="保管庫の準備完了",
        d=[("FoxLocker を開いてパスフレーズを入力", "保管庫は約 1 秒で開きます"),
           ("項目を探す", "「Search」に名前の一部を入力"),
           ("パスワードの横のコピーアイコンをクリック", "目のアイコンで 30 秒間表示"),
           ("必要な場所に貼り付ける", "サイトやアプリで Ctrl+V")],
        d_end="完了",
        d_note=["FoxLocker はコピーしたパスワードを 30 秒後に", "消去し、5 分間操作がないと自動でロックします。"],
        m1=("FoxLocker をダウンロードして開く", "新しいパソコンで"),
        m_ask=["保管庫のファイルは", "どこにありますか？"], m_a="GitHub", m_b="フォルダーや USB メモリ",
        m2a=("「Use a GitHub repository」をクリック", "ユーザー名/リポジトリ名を入力して接続"),
        m2b=("「Open an existing vault」をクリック", "vault.fox.env ファイルを選ぶ"),
        m3=("紙に書いた 24 個の単語を入力", "「New computer」画面が表示されます"),
        m4=("このパソコン用のパスフレーズを決める", "続けて「Set up this computer」をクリック"),
        m_end="すべて元どおり",
        agent="AI エージェントと使う", lanes=("AI エージェント", "FoxLocker", "あなた"),
        g=[("コマンドの実行に秘密の値が必要", "こう依頼します：fox run --only API_KEY -- …"),
           ("依頼を画面に表示", "実行するコマンドと、求めている項目"),
           ("「Allow once」をクリック", "または「Always allow this command」「Deny」"),
           ("そのコマンドにだけ値を渡す", "出力されると [API_KEY] と表示されます"),
           ("結果だけを受け取り、値は見えない", "")],
        g_end="完了",
    ),
    "ko": dict(
        first="처음 사용할 때", daily="매일 사용할 때", move="새 컴퓨터",
        f=[("foxlocker.exe를 다운로드해 실행", "Windows가 한 번 묻습니다: 추가 정보 → 실행"),
           ("“Create a vault” 클릭", "보관함은 비밀번호를 담는 잠긴 파일입니다"),
           ("저장 위치와 암호 문구 정하기", "“Suggest”가 무작위 단어 6개를 골라 줍니다"),
           ("24개 단어를 종이에 적기", "한 번만 표시됩니다"),
           ("“New”를 클릭하고 첫 비밀번호 저장", "Title, Username, Password → Save")],
        f_end="보관함 준비 완료",
        d=[("FoxLocker를 열고 암호 문구 입력", "보관함은 약 1초 만에 열립니다"),
           ("항목 찾기", "“Search”에 이름 일부를 입력"),
           ("비밀번호 옆의 복사 아이콘 클릭", "눈 아이콘은 30초 동안 보여 줍니다"),
           ("필요한 곳에 붙여넣기", "웹사이트나 프로그램에서 Ctrl+V")],
        d_end="완료",
        d_note=["FoxLocker는 복사한 비밀번호를 30초 뒤에", "지우고, 5분 동안 쓰지 않으면 스스로 잠깁니다."],
        m1=("FoxLocker를 다운로드해 실행", "새 컴퓨터에서"),
        m_ask=["보관함 파일은", "어디에 있나요?"], m_a="GitHub", m_b="폴더 또는 USB",
        m2a=("“Use a GitHub repository” 클릭", "사용자/저장소를 입력하고 연결"),
        m2b=("“Open an existing vault” 클릭", "vault.fox.env 파일 선택"),
        m3=("종이에 적어 둔 24개 단어 입력", "“New computer” 화면이 나옵니다"),
        m4=("이 컴퓨터에서 쓸 암호 문구 정하기", "이어서 “Set up this computer” 클릭"),
        m_end="모두 복구됨",
        agent="AI 에이전트와 함께 쓰기", lanes=("AI 에이전트", "FoxLocker", "사용자"),
        g=[("명령 실행에 비밀 값이 필요함", "이렇게 요청합니다: fox run --only API_KEY -- …"),
           ("요청을 화면에 표시", "실행할 명령과 요청한 항목"),
           ("“Allow once” 클릭", "또는 “Always allow this command”, “Deny”"),
           ("그 명령에만 값을 전달", "출력되면 [API_KEY]로 표시됩니다"),
           ("결과만 받고 비밀 값은 보지 못함", "")],
        g_end="완료",
    ),
}


def task(x, y, number, text, w=TW, h=TH):
    """a numbered task, centred on y: what to do, and a hint under it"""
    title, hint = text
    hint = f"<span>{html.escape(hint)}</span>" if hint else ""
    return (f'<rect x="{x}" y="{y - h / 2}" width="{w}" height="{h}" rx="12" fill="{BAND}" stroke="{LINE}" stroke-width="1.5"/>'
            f'<foreignObject x="{x + 14}" y="{y - h / 2}" width="{w - 28}" height="{h}"><div class="t"><b>{html.escape(title)}</b>{hint}</div></foreignObject>'
            f'<circle cx="{x + 2}" cy="{y - h / 2 + 2}" r="15" fill="{RED}"/><text x="{x + 2}" y="{y - h / 2 + 7.5}" text-anchor="middle" class="b">{number}</text>')


def event(cx, cy, end=False):
    return f'<circle cx="{cx}" cy="{cy}" r="{19 if end else 20}" fill="{BG}" stroke="{RED}" stroke-width="{6 if end else 2}"/>'


def gateway(cx, cy, s=32):
    k = 10
    return (f'<polygon points="{cx},{cy - s} {cx + s},{cy} {cx},{cy + s} {cx - s},{cy}" fill="{BG}" stroke="{RED}" stroke-width="2"/>'
            f'<path d="M{cx - k},{cy - k} L{cx + k},{cy + k} M{cx + k},{cy - k} L{cx - k},{cy + k}" stroke="{RED}" stroke-width="2.5" stroke-linecap="round"/>')


def flow(*points):
    d = "M" + " L".join(f"{x},{y}" for x, y in points)
    return f'<path d="{d}" fill="none" stroke="{FLOW}" stroke-width="1.8" stroke-linejoin="round" marker-end="url(#arrow)"/>'


def label(x, y, text, anchor="middle", cls="l"):
    return f'<text x="{x}" y="{y}" text-anchor="{anchor}" class="{cls}">{html.escape(text)}</text>'


def note(x, y, lines):
    """a BPMN text annotation: an open bracket and its text"""
    h = len(lines) * 21 + 14
    s = [f'<path d="M{x + 12},{y - h / 2} H{x} V{y + h / 2} H{x + 12}" fill="none" stroke="{FLOW}" stroke-width="1.6"/>']
    for i, line in enumerate(lines):
        s.append(label(x + 16, y - h / 2 + 25 + i * 21, line, "start", "a"))
    return "".join(s)


def pool(h, title, lanes=()):
    y = 20
    s = [f'<rect x="0.75" y="{y}" width="{W - 1.5}" height="{h}" rx="12" fill="{PANEL}" stroke="{LINE}" stroke-width="1.5"/>',
         f'<path d="M12.75,{y} H44 V{y + h} H12.75 A12,12 0 0 1 0.75,{y + h - 12} V{y + 12} A12,12 0 0 1 12.75,{y} Z" fill="{BAND}" stroke="{LINE}" stroke-width="1.5"/>',
         f'<text transform="translate(28 {y + h / 2}) rotate(-90)" text-anchor="middle" class="p">{html.escape(title)}</text>']
    top = y
    for name, height in lanes:
        if top != y:
            s.append(f'<line x1="44" y1="{top}" x2="{W - 0.75}" y2="{top}" stroke="{LINE}" stroke-width="1.5"/>')
        s.append(f'<line x1="80" y1="{top}" x2="80" y2="{top + height}" stroke="{LINE}" stroke-width="1.5"/>')
        s.append(f'<text transform="translate(66 {top + height / 2}) rotate(-90)" text-anchor="middle" class="n">{html.escape(name)}</text>')
        top += height
    return "".join(s)


def wrap(from_x, row1, row2):
    """from the bottom of the last task of a row to the first task of the next"""
    mid = (row1 + row2) / 2
    return flow((from_x, row1 + TH / 2), (from_x, mid), (104, mid), (104, row2), (C1 - 2, row2))


def first_time(t):
    r1, r2 = 96, 240
    s = [pool(304, t["first"]), event(96, r1), flow((116, r1), (C1 - 2, r1))]
    for x, n in ((C1, 0), (C2, 1), (C3, 2)):
        s.append(task(x, r1, n + 1, t["f"][n]))
    s += [flow((C1 + TW, r1), (C2 - 2, r1)), flow((C2 + TW, r1), (C3 - 2, r1)), wrap(C3 + TW / 2, r1, r2),
          task(C1, r2, 4, t["f"][3]), flow((C1 + TW, r2), (C2 - 2, r2)), task(C2, r2, 5, t["f"][4]),
          flow((C2 + TW, r2), (C3 + 60, r2)), event(C3 + 82, r2, end=True), label(C3 + 118, r2 + 6, t["f_end"], "start", "e")]
    return 344, s


def every_day(t):
    r1, r2 = 96, 240
    s = [pool(304, t["daily"]), event(96, r1), flow((116, r1), (C1 - 2, r1))]
    for x, n in ((C1, 0), (C2, 1), (C3, 2)):
        s.append(task(x, r1, n + 1, t["d"][n]))
    s += [flow((C1 + TW, r1), (C2 - 2, r1)), flow((C2 + TW, r1), (C3 - 2, r1)), wrap(C3 + TW / 2, r1, r2),
          task(C1, r2, 4, t["d"][3]), flow((C1 + TW, r2), (C2 + 20, r2)), event(C2 + 42, r2, end=True), label(C2 + 78, r2 + 6, t["d_end"], "start", "e"),
          note(C3 - 40, r2, t["d_note"])]
    return 344, s


def new_computer(t):
    ra, rb, mid, turn, r2 = 96, 216, 156, 292, 376
    gx, bx, mx = 470, 646, 1016
    s = [pool(444, t["move"]), event(96, mid), flow((116, mid), (C1 - 2, mid)), task(C1, mid, 1, t["m1"], w=236),
         flow((C1 + 236, mid), (gx - 34, mid)), gateway(gx, mid),
         label(gx - 14, mid + 64, t["m_ask"][0], "end"), label(gx - 14, mid + 83, t["m_ask"][1], "end"),
         flow((gx, mid - 32), (gx, ra), (bx - 2, ra)), label((gx + bx) / 2 + 4, ra - 10, t["m_a"]),
         flow((gx, mid + 32), (gx, rb), (bx - 2, rb)), label((gx + bx) / 2 + 4, rb - 10, t["m_b"]),
         task(bx, ra, 2, t["m2a"], w=300, h=84), task(bx, rb, 2, t["m2b"], w=300, h=84),
         flow((bx + 300, ra), (mx, ra), (mx, mid - 34)), flow((bx + 300, rb), (mx, rb), (mx, mid + 34)), gateway(mx, mid),
         flow((mx + 32, mid), (1082, mid), (1082, turn), (104, turn), (104, r2), (C1 - 2, r2)),
         task(C1, r2, 3, t["m3"]), flow((C1 + TW, r2), (C2 - 2, r2)), task(C2, r2, 4, t["m4"]),
         flow((C2 + TW, r2), (C3 + 60, r2)), event(C3 + 82, r2, end=True), label(C3 + 118, r2 + 6, t["m_end"], "start", "e")]
    return 484, s


def with_agent(t):
    """three lanes: the agent asks, FoxLocker shows the request, the person allows it"""
    lane = 124
    a, f, u = 20 + lane / 2, 20 + lane * 1.5, 20 + lane * 2.5
    w, half = 262, TH / 2
    x1, x2, x3, x4 = 170, 322, 474, 792
    s = [pool(lane * 3, t["agent"], [(name, lane) for name in t["lanes"]]),
         event(124, a), flow((144, a), (x1 - 2, a)), task(x1, a, 1, t["g"][0], w=w),
         flow((x1 + 60, a + half), (x1 + 60, f), (x2 - 2, f)), task(x2, f, 2, t["g"][1], w=w),
         flow((x2 + 60, f + half), (x2 + 60, u), (x3 - 2, u)), task(x3, u, 3, t["g"][2], w=w),
         flow((x3 + w, u), (x4 + w / 2, u), (x4 + w / 2, f + half + 2)), task(x4, f, 4, t["g"][3], w=w),
         flow((x4 + w / 2, f - half), (x4 + w / 2, a + half + 2)), task(x4, a, 5, t["g"][4], w=w, h=72),
         flow((x4, a), (x4 - 62, a)), event(x4 - 82, a, end=True), label(x4 - 110, a + 6, t["g_end"], "end", "e")]
    return lane * 3 + 40, s


GUIDES = {"guide-first-time": first_time, "guide-every-day": every_day, "guide-new-computer": new_computer, "guide-agent": with_agent}

PAGE = '''<!doctype html><html lang="{lang}"><meta charset="utf-8"><link rel="stylesheet" href="/app/ui/style.css">
<style>
  :root {{ --type: 'Instrument Sans', 'Segoe UI', 'Microsoft YaHei UI', 'Yu Gothic UI', 'Malgun Gothic', sans-serif; }}
  html, body {{ margin: 0; background: {bg}; overflow: visible; height: auto; }}
  #d {{ display: inline-block; padding: 0 20px; background: {bg}; }}
  svg {{ display: block; font-family: var(--type); }}
  .t {{ height: 100%; display: flex; flex-direction: column; justify-content: center; gap: 5px; text-align: left; font-family: var(--type); }}
  .t b {{ color: {ink}; font-size: 16.5px; line-height: 1.22; font-weight: 650; letter-spacing: -0.005em; }}
  .t span {{ color: {muted}; font-size: 13px; line-height: 1.25; font-weight: 500; }}
  .b {{ fill: #ffffff; font-size: 15px; font-weight: 700; }}
  .l {{ fill: {muted}; font-size: 14px; font-weight: 600; }}
  .a {{ fill: {muted}; font-size: 14px; font-weight: 500; }}
  .e {{ fill: {ink}; font-size: 16px; font-weight: 650; }}
  .p {{ fill: {ink}; font-size: 14px; font-weight: 700; letter-spacing: 0.07em; text-transform: uppercase; dominant-baseline: middle; }}
  .n {{ fill: {muted}; font-size: 12.5px; font-weight: 650; letter-spacing: 0.05em; text-transform: uppercase; dominant-baseline: middle; }}
</style><div id="d">{svg}</div></html>'''


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


if __name__ == "__main__":
    out = ROOT / "_out" / "diagram"
    out.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(ROOT)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as p:
        browser = p.chromium.launch()
        for lang in (sys.argv[1:] or TEXT):
            t = TEXT[lang]
            (ROOT / "docs" / lang).mkdir(parents=True, exist_ok=True)
            for name, draw in GUIDES.items():
                height, parts = draw(t)
                svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{height}" viewBox="0 0 {W} {height}">'
                       f'<defs><marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">'
                       f'<path d="M0,1 L10,5 L0,9 Z" fill="{FLOW}"/></marker></defs>{"".join(parts)}</svg>')
                (out / f"{name}-{lang}.html").write_text(PAGE.format(lang=lang, bg=BG, ink=INK, muted=MUTED, svg=svg), encoding="utf-8")
                page = browser.new_page(viewport={"width": W + 40, "height": height}, device_scale_factor=2)
                page.goto(f"http://127.0.0.1:{server.server_port}/_out/diagram/{name}-{lang}.html")
                page.wait_for_timeout(400)
                page.locator("#d").screenshot(path=str(ROOT / "docs" / lang / f"{name}.png"))
                page.close()
        browser.close()
    print(ROOT / "docs")
