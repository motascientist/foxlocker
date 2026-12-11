# FoxLocker

<p>
<a href="README.md"><img src="docs/flags/us.svg" width="18" alt=""> English</a> ·
<a href="README.pt-BR.md"><img src="docs/flags/br.svg" width="18" alt=""> Português</a> ·
<a href="README.es.md"><img src="docs/flags/es.svg" width="18" alt=""> Español</a> ·
<a href="README.fr.md"><img src="docs/flags/fr.svg" width="18" alt=""> Français</a> ·
<a href="README.de.md"><img src="docs/flags/de.svg" width="18" alt=""> Deutsch</a> ·
<a href="README.ru.md"><img src="docs/flags/ru.svg" width="18" alt=""> Русский</a> ·
<img src="docs/flags/cn.svg" width="18" alt=""> <b>简体中文</b> ·
<a href="README.ja.md"><img src="docs/flags/jp.svg" width="18" alt=""> 日本語</a> ·
<a href="README.ko.md"><img src="docs/flags/kr.svg" width="18" alt=""> 한국어</a>
</p>

一款只在你自己电脑上运行的密码管理器。无需注册账号，无需订阅，不向任何人发送任何数据。

![FoxLocker](docs/en/main.png)

> 应用界面目前只有英文和葡萄牙文。下文中的按钮名称按屏幕上显示的英文原样书写。

## 你能得到什么

- **一个主密码打开全部。** 你只需记住这一句话，其余的密码都交给 FoxLocker 保管。
- **密码始终在你手里。** 它们保存在你电脑上的一个加锁文件里。FoxLocker 没有服务器，也不需要注册账号。
- **一份纸质备份。** FoxLocker 会给你 24 个单词，请抄在纸上。电脑坏了或者忘记主密码时，靠它们就能全部找回。
- **免费。** 没有套餐，没有广告，代码公开。

## 下载

### Windows

1. 点击 **[下载 Windows 版 FoxLocker](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)**。
2. 打开下载好的文件。不需要安装。
3. 第一次打开时，Windows 会显示一个蓝色警告，因为这是个新应用，还没有在微软登记。点击 **更多信息**，再点击 **仍要运行**。

支持 Windows 10 和 11。

### Linux

- **Ubuntu、Debian、Linux Mint 及其衍生版：** 下载 **[foxlocker_amd64.deb](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker_amd64.deb)** 并打开，或者在保存它的文件夹里运行 `sudo apt install ./foxlocker_amd64.deb`。它会安装应用和 `fox` 命令。
- **其他发行版：** 下载 **[FoxLocker-x86_64.AppImage](https://github.com/motascientist/foxlocker/releases/latest/download/FoxLocker-x86_64.AppImage)**，给它执行权限（`chmod +x FoxLocker-x86_64.AppImage`），然后打开。

支持 64 位 Intel/AMD 系统，Ubuntu 22.04 或 Debian 12 及更新版本。同步到 GitHub 需要安装 Git。

## 第一次使用：大约 5 分钟

![第一次使用：大约 5 分钟](docs/zh-CN/guide-first-time.png)

### 1. 打开 FoxLocker

按上面的说明下载并打开。

### 2. 点击 **Create a vault**（创建保险库）

保险库就是用来保存你所有密码的加锁文件。

![点击 **Create a vault**（创建保险库）](docs/en/welcome.png)

### 3. 选择保存位置并设置主密码

1. 点击 **Choose where to save**，选一个文件夹。“文档”文件夹就可以。
2. 输入主密码（*Passphrase*）：几个你能记住的单词。**Suggest** 会替你随机挑选六个单词。
3. 再输入一次，然后点击 **Create vault**。

主密码是你每天唯一需要输入的东西。没有人能帮你重置它，所以请选一个不会忘记的。

![选择保存位置并设置主密码](docs/en/create.png)

### 4. 把 24 个单词抄在纸上

FoxLocker 会显示 24 个单词，只显示一次。请按顺序抄在纸上，把纸放在安全的地方，不要和电脑放在一起。然后勾选 **I wrote the words down and stored them**。

有两种情况会用到它们：换新电脑时，以及忘记主密码时。

![把 24 个单词抄在纸上](docs/en/recovery-words.png)

### 5. 保存第一个密码

1. 点击 **New**。
2. 填写 **Title**（标题，例如“邮箱”）、**Username**（用户名）和 **Password**（密码）。**Generate** 可以替你生成一个强密码。
3. 点击 **Save**。

同一个表单还能保存另外两种内容，在顶部选择：**API token**，以及 **Secure note**，也就是任何私密的文字。

![保存第一个密码](docs/en/new.png)

## 日常使用

![日常使用](docs/zh-CN/guide-every-day.png)

1. **打开 FoxLocker，输入主密码。** 锁链转动大约一秒，保险库就打开了。
2. **找到条目。** 在 **Search** 里输入名称的一部分，然后点击它。
3. **点击密码旁边的复制图标。** 眼睛图标可以让密码在屏幕上显示 30 秒。
4. **粘贴到需要的地方**，按 Ctrl+V。

FoxLocker 会在 30 秒后清除已复制的密码，并在 5 分钟不使用后自动锁定。这两个时间都可以在 **Settings** 里修改。

| 解锁界面 | 一个条目，密码已显示 |
|---|---|
| ![解锁界面](docs/en/lock.png) | ![一个条目，密码已显示](docs/en/revealed.png) |

想整理条目，可以点击左栏的 **New folder**。想移动条目，点击 **Edit**，再选择另一个文件夹。

## 从 Chrome 或 Bitwarden 导入密码

别的应用已经保存的密码，不必再输入一遍。FoxLocker 可以读取那个应用导出的文件。

1. **从另一个应用导出。** Chrome、Edge、Brave 或 Firefox：在浏览器的密码设置里选择 **导出密码**。Bitwarden：**工具 → 导出密码库**，格式选 `.json`，不要给文件设置密码。
2. **在 FoxLocker 里打开 Settings → Import passwords**，点击 **Choose the exported file**。
3. **查看列表。** 同一网站、同一用户名的多行会合并成一个条目。如果同一个账号带着不同的密码，文件里有日期时 FoxLocker 保留最新的那个，没有日期时请你选择。保险库里已有的条目保持不变。
4. **点击 Import。** 没有被选中的密码不会丢失：它们保存在该条目的备注里。

![从 Chrome 或 Bitwarden 导入密码](docs/en/import.png)

**1Password** 不需要导出文件。安装了它的命令行工具（`op`）之后，在同一处点击 **Fetch from 1Password**：1Password 会请你授权，随后打开同样的列表。

导出的文件以明文保存你的密码。FoxLocker 在导入结束后会删除它，除非你取消勾选。改变主意了？只要之后没有做过其他改动，**Settings → Undo the last import** 可以全部撤销。

配合 AI 智能体使用时，由智能体运行 `fox import <文件> --from chrome`（或 `bitwarden`）。同一个列表会在 FoxLocker 里打开，等你确认，智能体只知道导入了哪些条目的名称。

## 找出已经失效的登录

用了多年的保险库里，总会积下一些在别处已经改过的密码。每个登录条目都会显示是否核对过：**Works**、**Does not work** 或 **Never checked**。

- **打开登录条目，点击 Test on the site。** FoxLocker 会先说明要连接哪个网站，然后尝试登录一次，并把结果记在条目里。
- **这适用于 FoxLocker 了解其登录方式的网站**（目前是 n8n，以及使用 HTTP Basic 认证的网站）。对其他网站，它不发送任何数据，而是请你回答：自己登录一次，然后选 **Yes** 或 **No**。
- **使用列表上方的筛选器**，可以只看从未核对的登录、已失效的登录，或者**重复**的登录：同一网站、同一用户名有两个条目，其中一个通常已经过时。

![找出已经失效的登录](docs/en/checked.png)

修改条目的密码或用户名会清除它的标记。配合 AI 智能体使用时：`fox verify 名称` 会在窗口里询问你，只把结果告诉智能体。

## 把副本放在安全的地方

你的保险库只是一个文件。如果电脑坏了而这个文件没有副本，密码就找不回来了。请选择下面一种方式：

| 放在哪里 | 怎么做 |
|---|---|
| **云盘文件夹**（最简单） | 创建保险库时，把它保存在 Google Drive、OneDrive 或 Dropbox 的文件夹里。文件是加锁的，所以云服务读不到你的密码。 |
| **U 盘** | 每隔一段时间把保险库文件复制到 U 盘里。 |
| **GitHub**（自动同步，适合已经在用的人） | 新建一个空的**私有**仓库。在 FoxLocker 里打开 **Settings → GitHub sync**，输入 `用户名/仓库名`，点击 **Connect**。之后每次修改都会自动保存到那里。需要电脑上装有 Git；细节见[技术说明](docs/technical.md#github-sync)（英文）。 |

已经把保险库建在别处了？关闭 FoxLocker，把文件移到云盘文件夹，再重新打开 FoxLocker。它会提示 **Vault not found**：点击 **Open another vault**，选择那个文件。

## 换新电脑

![换新电脑](docs/zh-CN/guide-new-computer.png)

1. **在新电脑上下载 FoxLocker 并打开。**
2. **告诉它保险库在哪里。**
   - 在 GitHub 上：点击 **Use a GitHub repository**，输入 `用户名/仓库名` 并连接。
   - 在云盘文件夹或 U 盘里：点击 **Open an existing vault**，选择文件。
3. **输入纸上的 24 个单词。** FoxLocker 会显示名为 **New computer** 的界面。
4. **为这台电脑设置主密码**，然后点击 **Set up this computer**。

旧电脑的主密码在新电脑上不能用，这是有意设计的：没有那张纸，别人拿到你的文件副本也毫无用处。

![换新电脑](docs/en/new-computer.png)

## 配合 AI 智能体使用

FoxLocker 可以让 AI 智能体（agent，例如 Claude Code）使用某个密码或令牌，却始终看不到它。智能体提出请求，**由你点击按钮来允许**，值会直接交给需要它的程序。

![配合 AI 智能体使用](docs/zh-CN/guide-agent.png)

1. **下载 [`fox.exe`](https://github.com/motascientist/foxlocker/releases/latest/download/fox.exe)**，保存到智能体的终端能访问的文件夹里，例如你的项目旁边。智能体就是用这个小命令来提出请求的。
2. **打开 Agent access**，也就是 FoxLocker 左栏底部的开关。它默认是关闭的。
3. **告诉智能体怎样请求。** 把 [AGENTS.md](AGENTS.md)（英文）的内容粘贴到智能体的指令里。
4. **当智能体需要某个机密值时，FoxLocker 会弹出一个窗口**，显示它想运行的命令和它请求的条目。点击 **Allow once**（允许一次）。**Always allow this command** 表示以后同一条命令不再询问，**Deny** 表示什么都不给。
5. **FoxLocker 带着这个值运行命令。** 这个值不会到达智能体或它的终端：如果程序把它打印出来，显示的是 `[NAME]`。

为什么要有这个按钮：除非屏幕前的人点头，否则任何东西都不会离开保险库。智能体能看到条目的名称，但看不到它们的值。两分钟内无人回应，请求会被拒绝；所有请求都记录在 **Activity** 里。

智能体也可以请求新建、替换或删除条目。FoxLocker 每次都会询问你，未经你允许不会有任何改动。

![配合 AI 智能体使用](docs/en/approve.png)

FoxLocker 必须处于打开并已解锁的状态。智能体可以使用的命令见[技术说明](docs/technical.md#scripts-and-ai-agents)（英文）。

在 Linux 上，`fox` 命令随 `.deb` 一起安装。使用 AppImage 时，请下载 [`fox`](https://github.com/motascientist/foxlocker/releases/latest/download/fox-linux-x86_64)，给它执行权限（`chmod +x`），并放到 `PATH` 中的某个文件夹里。

## 遇到问题时

| 发生了什么 | 怎么办 |
|---|---|
| 我忘了主密码 | 在解锁界面点击 **Use the recovery words**，输入 24 个单词，然后设置新的主密码。 |
| 电脑坏了或被偷了 | 按照 **换新电脑** 的步骤，用你的保险库文件副本恢复。拿到旧电脑的人仍然需要你的主密码才能打开任何东西。 |
| 我弄丢了写着 24 个单词的纸 | 趁现在还能打开保险库，进入 **Settings → Show the recovery words**，重新抄一份。 |
| 主密码**和** 24 个单词都丢了 | 保险库无法打开，你不行，别人也不行。没有后门，也没有可以求助的人。 |
| Windows 提示文件可能有危险 | 凡是作者没有购买证书的新应用，它都会这样提示。点击 **更多信息**，再点击 **仍要运行**。 |
| 我不想要锁链动画和声音 | **Settings → When the vault opens**：选择 **Chains, no sound** 或 **Nothing**。 |
| FoxLocker 提示保险库在应用之外被改动了 | 有内容在应用之外被添加、修改或删除：可能是另一台电脑、应用关闭时运行的 `fox` 命令、手动编辑，或者能接触到该文件的其他人。如果是你自己做的，点击 **Confirm**。对不认识的改动勾选 **Undo**，该条目会恢复到这台电脑上次看到的样子。 |
| FoxLocker 提示这不是这台电脑认识的保险库 | 文件里的密钥被替换了，它已经不是你的保险库。点击 **Put back the copy this computer trusted**。这个界面绝不会要求输入主密码或 24 个单词；不要因为它而在任何地方输入它们。 |

## 常见问题

**它安全吗？**
每个密码在保存之前都会在你的电脑上加密，而打开文件的密钥从不存放在文件里面。代码是公开的，任何人都可以检查。它还没有经过独立安全公司的审计。详情见 [SECURITY.md](SECURITY.md)（英文）。

**需要联网吗？**
不需要。FoxLocker 只在你要求时才联网：同步 GitHub 副本时，以及你点击 **Test on the site** 时，而后者只与那一个网站通信。

**它会替我在浏览器里填写密码吗？**
不会。你在 FoxLocker 里复制密码，再粘贴到网站上。

**能在手机或 Mac 上用吗？**
暂时不能，目前只支持 Windows 和 Linux。

**要花多少钱？**
不用花钱。

## 开发者

技术内容在 [docs/technical.md](docs/technical.md)（英文）：文件格式、加密方式、全部 `fox` 命令，以及如何编译应用。安全模型见 [SECURITY.md](SECURITY.md)。

## 许可证

MIT。字体：Instrument Sans 和 JetBrains Mono（SIL OFL）。图标：Lucide（ISC）。旗帜：flag-icons（MIT）。品牌标志：Simple Icons（CC0）；它们是各自所有者的商标，仅用于标识条目。
