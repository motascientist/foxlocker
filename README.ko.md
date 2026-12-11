# FoxLocker

<p>
<a href="README.md"><img src="docs/flags/us.svg" width="18" alt=""> English</a> ·
<a href="README.pt-BR.md"><img src="docs/flags/br.svg" width="18" alt=""> Português</a> ·
<a href="README.es.md"><img src="docs/flags/es.svg" width="18" alt=""> Español</a> ·
<a href="README.fr.md"><img src="docs/flags/fr.svg" width="18" alt=""> Français</a> ·
<a href="README.de.md"><img src="docs/flags/de.svg" width="18" alt=""> Deutsch</a> ·
<a href="README.ru.md"><img src="docs/flags/ru.svg" width="18" alt=""> Русский</a> ·
<a href="README.zh-CN.md"><img src="docs/flags/cn.svg" width="18" alt=""> 简体中文</a> ·
<a href="README.ja.md"><img src="docs/flags/jp.svg" width="18" alt=""> 日本語</a> ·
<img src="docs/flags/kr.svg" width="18" alt=""> <b>한국어</b>
</p>

내 컴퓨터 안에서만 동작하는 비밀번호 관리자입니다. 계정도 구독도 없고, 어디로도 아무것도 보내지 않습니다.

![FoxLocker](docs/en/main.png)

> 앱 화면은 영어와 포르투갈어로만 제공됩니다. 아래의 버튼 이름은 화면에 보이는 그대로 영어로 적었습니다.

## 무엇을 얻나요

- **암호 문구 하나로 모두 엽니다.** 문장 하나만 기억하면 됩니다. 나머지 비밀번호는 FoxLocker가 보관합니다.
- **비밀번호는 내 손에 남습니다.** 내 컴퓨터의 잠긴 파일에 저장됩니다. FoxLocker 서버는 없고, 만들어야 할 계정도 없습니다.
- **종이 백업.** FoxLocker가 보여 주는 24개 단어를 종이에 적어 둡니다. 컴퓨터가 고장 나거나 암호 문구를 잊어도 이 단어로 전부 되찾을 수 있습니다.
- **무료.** 요금제도 광고도 없습니다. 코드는 공개되어 있습니다.

## 다운로드

### Windows

1. **[Windows용 FoxLocker 다운로드](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)** 링크를 클릭합니다.
2. 다운로드한 파일을 엽니다. 설치할 것은 없습니다.
3. 처음 열 때 Windows가 파란 경고를 보여 줍니다. 새 앱이라 Microsoft에 등록되어 있지 않기 때문입니다. **추가 정보**를 클릭한 다음 **실행**을 클릭합니다.

Windows 10과 11에서 동작합니다.

### Linux

- **Ubuntu, Debian, Linux Mint 및 그 계열:** **[foxlocker_amd64.deb](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker_amd64.deb)** 파일을 내려받아 열거나, 저장한 폴더에서 `sudo apt install ./foxlocker_amd64.deb`를 실행합니다. 앱과 `fox` 명령이 설치됩니다.
- **그 밖의 배포판:** **[FoxLocker-x86_64.AppImage](https://github.com/motascientist/foxlocker/releases/latest/download/FoxLocker-x86_64.AppImage)** 파일을 내려받아 실행 권한을 주고(`chmod +x FoxLocker-x86_64.AppImage`) 엽니다.

64비트 Intel/AMD 시스템에서, Ubuntu 22.04 또는 Debian 12 이상에서 작동합니다. GitHub 사본을 쓰려면 Git이 설치되어 있어야 합니다.

## 처음 사용할 때: 약 5분

![처음 사용할 때: 약 5분](docs/ko/guide-first-time.png)

### 1. FoxLocker 열기

위에서 설명한 대로 다운로드해 엽니다.

### 2. **Create a vault**(보관함 만들기) 클릭

보관함은 비밀번호를 담아 둘 잠긴 파일입니다.

![**Create a vault**(보관함 만들기) 클릭](docs/en/welcome.png)

### 3. 저장 위치와 암호 문구 정하기

1. **Choose where to save**를 클릭하고 폴더를 고릅니다. 문서 폴더면 충분합니다.
2. 암호 문구(*Passphrase*)를 입력합니다. 기억할 수 있는 단어 몇 개면 됩니다. **Suggest**를 누르면 무작위 단어 6개를 골라 줍니다.
3. 한 번 더 입력하고 **Create vault**를 클릭합니다.

암호 문구는 매일 입력하는 유일한 것입니다. 누구도 대신 재설정해 줄 수 없으니, 잊지 않을 문구로 정하세요.

![저장 위치와 암호 문구 정하기](docs/en/create.png)

### 4. 24개 단어를 종이에 적기

FoxLocker가 24개 단어를 한 번만 보여 줍니다. 순서대로 종이에 적고, 그 종이를 컴퓨터와 떨어진 안전한 곳에 보관하세요. 그런 다음 **I wrote the words down and stored them**에 체크합니다.

이 단어는 두 가지 경우에 필요합니다. 새 컴퓨터에서 쓸 때와 암호 문구를 잊었을 때입니다.

![24개 단어를 종이에 적기](docs/en/recovery-words.png)

### 5. 첫 비밀번호 저장하기

1. **New**를 클릭합니다.
2. **Title**(제목, 예: "이메일"), **Username**(사용자 이름), **Password**(비밀번호)를 입력합니다. **Generate**를 누르면 강력한 비밀번호를 만들어 줍니다.
3. **Save**를 클릭합니다.

같은 양식으로 두 가지를 더 저장할 수 있으며, 종류는 위쪽에서 고릅니다. **API token**과, 어떤 내용이든 적을 수 있는 비공개 메모인 **Secure note**입니다.

![첫 비밀번호 저장하기](docs/en/new.png)

## 매일 사용할 때

![매일 사용할 때](docs/ko/guide-every-day.png)

1. **FoxLocker를 열고 암호 문구를 입력합니다.** 사슬이 1초쯤 돌고 보관함이 열립니다.
2. **항목을 찾습니다.** **Search**에 이름의 일부를 입력하고 항목을 클릭합니다.
3. **비밀번호 옆의 복사 아이콘을 클릭합니다.** 눈 아이콘을 누르면 비밀번호가 30초 동안 화면에 보입니다.
4. **필요한 곳에 붙여 넣습니다**(Ctrl+V).

FoxLocker는 복사한 비밀번호를 30초 뒤에 지우고, 5분 동안 사용하지 않으면 스스로 잠깁니다. 두 시간 모두 **Settings**에서 바꿀 수 있습니다.

| 잠금 화면 | 비밀번호를 표시한 항목 |
|---|---|
| ![잠금 화면](docs/en/lock.png) | ![비밀번호를 표시한 항목](docs/en/revealed.png) |

정리하려면 왼쪽 열의 **New folder**를 클릭합니다. 항목을 옮기려면 **Edit**를 클릭하고 다른 폴더를 고릅니다.

## Chrome이나 Bitwarden에서 비밀번호 가져오기

다른 앱이 이미 보관하고 있는 것을 다시 입력할 필요는 없습니다. FoxLocker는 그 앱이 내보낸 파일을 읽습니다.

1. **다른 앱에서 내보냅니다.** Chrome, Edge, Brave, Firefox: 브라우저의 비밀번호 설정에서 **비밀번호 내보내기**를 선택합니다. Bitwarden: **도구 → 보관함 내보내기**, 형식은 `.json`, 파일에 비밀번호는 걸지 않습니다.
2. **FoxLocker에서 Settings → Import passwords를 열고** **Choose the exported file**을 클릭합니다.
3. **목록을 확인합니다.** 같은 사이트, 같은 사용자 이름의 줄은 하나의 항목으로 합쳐집니다. 같은 계정에 서로 다른 비밀번호가 있으면, 파일에 날짜가 있을 때는 FoxLocker가 가장 최근 것을 남기고, 날짜가 없을 때는 사용자에게 선택을 요청합니다. 보관함에 이미 있는 항목은 그대로 둡니다.
4. **Import를 클릭합니다.** 선택되지 않은 비밀번호도 사라지지 않습니다. 항목의 메모에 남습니다.

![Chrome이나 Bitwarden에서 비밀번호 가져오기](docs/en/import.png)

**1Password**는 파일이 필요 없습니다. 명령줄 도구(`op`)가 설치되어 있으면 같은 곳에서 **Fetch from 1Password**를 클릭합니다. 1Password가 허용을 요청한 뒤 같은 목록이 열립니다.

내보낸 파일에는 비밀번호가 암호화되지 않은 채로 들어 있습니다. 체크를 해제하지 않는 한 FoxLocker는 작업이 끝나면 이 파일을 삭제합니다. 마음이 바뀌었다면, 그 뒤로 다른 변경이 없는 동안에는 **Settings → Undo the last import**로 모두 되돌릴 수 있습니다.

AI 에이전트를 쓰는 경우에는 에이전트가 `fox import <파일> --from chrome`(또는 `bitwarden`)을 실행합니다. 같은 목록이 FoxLocker에 열려 사용자의 확인을 기다리고, 에이전트는 추가된 항목의 이름만 알게 됩니다.

## 더 이상 작동하지 않는 로그인 찾기

여러 해 동안 채워진 보관함에는 다른 곳에서 바뀐 비밀번호가 쌓입니다. 각 로그인에는 확인 여부가 표시됩니다: **Works**, **Does not work**, **Never checked**.

- **로그인 항목을 열고 Test on the site를 클릭합니다.** FoxLocker는 어느 사이트에 연결할지 알려 준 다음 로그인을 한 번만 시도하고 결과를 항목에 기록합니다.
- **이 기능은 FoxLocker가 로그인 방식을 아는 사이트에서 작동합니다**(현재는 n8n과 HTTP Basic 인증을 쓰는 사이트). 그 밖의 사이트에서는 아무것도 보내지 않고 사용자에게 묻습니다. 직접 로그인해 본 뒤 **Yes** 또는 **No**로 답하면 됩니다.
- **목록 위의 필터**로 한 번도 확인하지 않은 로그인, 작동하지 않는 로그인, **중복된** 로그인(같은 사이트와 같은 사용자 이름의 항목이 둘이며 대개 하나는 오래된 것)만 볼 수 있습니다.

![더 이상 작동하지 않는 로그인 찾기](docs/en/checked.png)

항목의 비밀번호나 사용자 이름을 바꾸면 표시가 지워집니다. AI 에이전트를 쓰는 경우: `fox verify 이름`은 창에서 사용자에게 묻고, 에이전트에게는 결과만 알려 줍니다.

## 사본을 안전한 곳에 보관하기

보관함은 파일 하나입니다. 컴퓨터가 고장 났는데 그 파일의 사본이 없으면 비밀번호는 사라집니다. 다음 중 하나를 고르세요.

| 어디에 | 방법 |
|---|---|
| **클라우드 폴더**(가장 간단) | 보관함을 만들 때 Google Drive, OneDrive 또는 Dropbox 폴더 안에 저장합니다. 파일이 잠겨 있으므로 클라우드 서비스는 비밀번호를 읽을 수 없습니다. |
| **USB 메모리** | 가끔 보관함 파일을 복사해 둡니다. |
| **GitHub**(자동, 이미 사용 중인 분께) | 빈 **비공개** 저장소를 만듭니다. FoxLocker에서 **Settings → GitHub sync**를 열고 `사용자/저장소`를 입력한 뒤 **Connect**를 클릭합니다. 그 뒤로는 변경할 때마다 자동으로 저장됩니다. Git이 설치되어 있어야 하며, 자세한 내용은 [기술 문서](docs/technical.md#github-sync)(영어)에 있습니다. |

이미 다른 곳에 보관함을 만들었다면, FoxLocker를 닫고 파일을 클라우드 폴더로 옮긴 다음 FoxLocker를 다시 엽니다. **Vault not found**라고 나오면 **Open another vault**를 클릭하고 파일을 고릅니다.

## 새 컴퓨터

![새 컴퓨터](docs/ko/guide-new-computer.png)

1. **새 컴퓨터에 FoxLocker를 다운로드해 엽니다.**
2. **보관함이 어디 있는지 알려 줍니다.**
   - GitHub에 있을 때: **Use a GitHub repository**를 클릭하고 `사용자/저장소`를 입력해 연결합니다.
   - 클라우드 폴더나 USB 메모리에 있을 때: **Open an existing vault**를 클릭하고 파일을 고릅니다.
3. **종이에 적어 둔 24개 단어를 입력합니다.** FoxLocker에 **New computer**라는 화면이 나옵니다.
4. **이 컴퓨터에서 쓸 암호 문구를 정하고** **Set up this computer**를 클릭합니다.

이전 컴퓨터의 암호 문구는 새 컴퓨터에서 통하지 않으며, 이는 의도된 설계입니다. 종이가 없는 사람에게 파일 사본은 아무 쓸모가 없습니다.

![새 컴퓨터](docs/en/new-computer.png)

## AI 에이전트와 함께 쓰기

FoxLocker를 쓰면 Claude Code 같은 AI 에이전트가 비밀번호나 토큰을 한 번도 보지 않고 사용할 수 있습니다. 에이전트가 요청하고, **사용자가 버튼을 눌러 허용하면**, 값은 그것이 필요한 프로그램으로 바로 전달됩니다.

![AI 에이전트와 함께 쓰기](docs/ko/guide-agent.png)

1. **[`fox.exe`](https://github.com/motascientist/foxlocker/releases/latest/download/fox.exe)를 다운로드해** 에이전트의 터미널에서 접근할 수 있는 폴더, 예를 들어 프로젝트 옆에 저장합니다. 에이전트가 요청할 때 쓰는 작은 명령입니다.
2. **Agent access를 켭니다.** FoxLocker 왼쪽 열 맨 아래에 있는 스위치이며, 처음에는 꺼져 있습니다.
3. **요청하는 방법을 에이전트에게 알려 줍니다.** [AGENTS.md](AGENTS.md)(영어)의 내용을 에이전트 지침에 붙여 넣습니다.
4. **에이전트가 비밀 값을 필요로 하면 FoxLocker가 창을 띄웁니다.** 실행하려는 명령과 요청한 항목이 표시됩니다. **Allow once**(한 번 허용)를 클릭합니다. **Always allow this command**는 같은 명령에 대해 다시 묻지 않고, **Deny**는 아무것도 넘겨주지 않습니다.
5. **FoxLocker가 그 값으로 명령을 실행합니다.** 값은 에이전트나 그 터미널에 전달되지 않습니다. 프로그램이 출력하더라도 `[NAME]`으로 표시됩니다.

이 버튼이 있는 이유: 화면 앞의 사람이 허락하지 않으면 보관함에서 아무것도 나가지 않습니다. 에이전트는 항목의 이름만 볼 수 있고 값은 볼 수 없습니다. 2분 안에 아무도 응답하지 않으면 요청은 거부되며, 모든 요청은 **Activity**에 기록됩니다.

에이전트는 항목을 추가하거나 바꾸거나 삭제해 달라고 요청할 수도 있습니다. FoxLocker는 그때마다 사용자에게 묻고, 허용하지 않으면 아무것도 바뀌지 않습니다.

![AI 에이전트와 함께 쓰기](docs/en/approve.png)

FoxLocker가 열려 있고 잠금이 해제되어 있어야 합니다. 에이전트가 쓸 수 있는 명령은 [기술 문서](docs/technical.md#scripts-and-ai-agents)(영어)에 있습니다.

Linux에서는 `fox` 명령이 `.deb`에 함께 들어 있습니다. AppImage를 쓰는 경우에는 [`fox`](https://github.com/motascientist/foxlocker/releases/latest/download/fox-linux-x86_64) 파일을 내려받아 실행 권한을 주고(`chmod +x`) `PATH`에 있는 폴더에 넣으세요.

## 문제가 생겼을 때

| 상황 | 해결 방법 |
|---|---|
| 암호 문구를 잊었습니다 | 잠금 화면에서 **Use the recovery words**를 클릭하고, 24개 단어를 입력한 뒤 새 암호 문구를 정합니다. |
| 컴퓨터가 고장 났거나 도난당했습니다 | 보관함 파일의 사본으로 **새 컴퓨터**의 순서를 따릅니다. 이전 컴퓨터를 손에 넣은 사람도 무엇이든 열려면 여전히 내 암호 문구가 필요합니다. |
| 24개 단어를 적은 종이를 잃어버렸습니다 | 아직 보관함을 열 수 있을 때 **Settings → Show the recovery words**로 가서 다시 적어 둡니다. |
| 암호 문구**와** 24개 단어를 모두 잃어버렸습니다 | 보관함은 나도, 다른 누구도 열 수 없습니다. 뒷문도 없고 연락할 곳도 없습니다. |
| Windows가 파일이 위험할 수 있다고 합니다 | 제작자가 인증서를 구입하지 않은 새 앱에는 언제나 그렇게 표시됩니다. **추가 정보**를 클릭한 다음 **실행**을 클릭합니다. |
| 사슬 효과와 소리를 원하지 않습니다 | **Settings → When the vault opens**에서 **Chains, no sound** 또는 **Nothing**을 고릅니다. |
| 보관함이 앱 밖에서 변경되었다고 나옵니다 | 앱을 거치지 않고 무언가가 추가, 변경 또는 삭제되었습니다. 다른 컴퓨터, 앱이 닫힌 상태에서 실행한 `fox` 명령, 직접 편집, 또는 파일에 접근할 수 있는 누군가가 원인일 수 있습니다. 직접 한 일이라면 **Confirm**을 클릭합니다. 모르는 변경에는 **Undo**를 선택하면 해당 항목이 이 컴퓨터가 마지막으로 본 상태로 돌아갑니다. |
| 이 컴퓨터가 아는 보관함이 아니라고 나옵니다 | 파일 안의 키가 바뀌어 더 이상 사용자의 보관함이 아닙니다. **Put back the copy this computer trusted**를 클릭합니다. 이 화면은 암호 문구나 24개 단어를 절대 묻지 않습니다. 이 화면 때문에 어디에도 입력하지 마세요. |

## 자주 묻는 질문

**안전한가요?**
비밀번호는 저장되기 전에 내 컴퓨터에서 하나씩 암호화되며, 파일을 여는 키는 파일 안에 저장되지 않습니다. 코드가 공개되어 있어 누구나 확인할 수 있습니다. 아직 독립적인 보안 업체의 검토는 받지 않았습니다. 자세한 내용은 [SECURITY.md](SECURITY.md)(영어)에 있습니다.

**인터넷이 필요한가요?**
아니요. FoxLocker는 사용자가 요청할 때만 연결합니다. GitHub 사본을 동기화할 때와 **Test on the site**를 클릭할 때이며, 후자는 그 사이트하고만 통신합니다.

**브라우저에 비밀번호를 대신 입력해 주나요?**
아니요. FoxLocker에서 비밀번호를 복사해 웹사이트에 붙여 넣습니다.

**휴대폰이나 Mac에서 쓸 수 있나요?**
아직은 안 됩니다. 지금은 Windows와 Linux만 지원합니다.

**비용은 얼마인가요?**
무료입니다.

## 개발자용

기술적인 내용은 [docs/technical.md](docs/technical.md)(영어)에 있습니다. 파일 형식, 암호화, 모든 `fox` 명령, 앱을 빌드하는 방법을 다룹니다. 보안 모델은 [SECURITY.md](SECURITY.md)에 있습니다.

## 라이선스

MIT. 글꼴: Instrument Sans, JetBrains Mono(SIL OFL). 아이콘: Lucide(ISC). 국기: flag-icons(MIT). 브랜드 마크: Simple Icons(CC0). 각 소유자의 상표이며 항목을 구별하기 위해서만 표시합니다.
