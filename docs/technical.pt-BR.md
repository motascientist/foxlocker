# FoxLocker: notas técnicas

[← Voltar ao guia](../README.pt-BR.md) · [English](technical.md)

Como o FoxLocker é feito, para quem quer conferir, automatizar ou compilar. Para usar o aplicativo, nada disto é necessário.

## Desenho

- **Um arquivo.** O `vault.fox.env` é um arquivo de texto no formato dotenv. Sem a chave, é texto cifrado.
- **Cifrado por valor.** Cada valor é cifrado com [age](https://age-encryption.org) para uma chave híbrida pós-quântica (ML-KEM-768 + X25519).
- **A chave não viaja.** O arquivo leva só a chave pública. Cada computador guarda a chave privada no próprio perfil, embrulhada pela frase-mestra daquele computador. Uma cópia do arquivo não dá a um invasor nada contra o que testar senhas.
- **24 palavras de recuperação.** A chave escrita como frase BIP-39. Pedidas uma vez em cada computador novo, e se a frase-mestra for esquecida.
- **Estrutura legível.** Nomes, títulos, usuários e pastas são texto puro. Uma pessoa ou um agente revisa um diff ou reorganiza o arquivo sem destrancar nada.
- **Usar sem ler.** `fox run --only NOME -- <comando>` entrega valores a um programa, depois que você permite na janela. O comando não tem como imprimir um segredo.
- **Sem servidor, sem conta.** O aplicativo só se conecta quando você pede: com a sincronização ligada, `git` para o seu próprio repositório; e quando você testa um login, uma tentativa de entrar no site daquele login.

## Sincronização com o GitHub

Precisa do [Git](https://git-scm.com) instalado no computador.

O cofre continua na pasta onde você o colocou: essa pasta passa a ser a cópia do repositório, e todos os arquivos de cofre que estiverem nela (`*.fox.env`) vão juntos. Começando pela primeira tela, ainda sem cofre, o repositório vai para `Documentos\<nome>`.

1. Crie um **repositório privado e vazio** no GitHub.
2. No aplicativo: **Ajustes → Sincronização com o GitHub** (ou **Usar um repositório do GitHub** na primeira tela).
3. Digite `usuario/repositorio`. Deixe o token vazio se o Git deste computador já acessa o GitHub; caso contrário, cole um token (clássico: escopo `repo`; fine-grained: *Contents, leitura e escrita*, só naquele repositório).

Daí em diante, cada alteração vira um commit, enviado em segundo plano. Repositório público é recusado. O token vai para o cofre de credenciais do sistema, não para um arquivo.

| Conectar | Ajustes |
|---|---|
| ![GitHub](pt/github.png) | ![Ajustes](pt/settings.png) |

## Scripts e agentes de IA

O `fox` (`fox.exe` no Windows) é um download separado, ao lado do aplicativo na [página da versão](https://github.com/motascientist/foxlocker/releases/latest). Ele conversa com o aplicativo aberto; os valores nunca chegam ao terminal.

```
fox ls                          nomes e descrições, nunca valores
fox run --only A,B -- python job.py   executa com os itens A e B no ambiente
fox set API_KEY --generate      cria um valor aleatório (funciona trancado); trocar um existente pede permissão no aplicativo
fox rm API_KEY                  apaga um item, depois que a pessoa permite no aplicativo
fox set API_KEY                 abre o aplicativo para uma pessoa digitar o valor
fox import .env --group API     cifra cada NOME=VALOR de um arquivo dotenv
fox import senhas.csv --from chrome   traz a exportação de um navegador ou do Bitwarden; o aplicativo lê e a pessoa confirma
fox verify EMAIL                tenta o login uma vez no site do item, depois que a pessoa permite; mostra o resultado
fox import --from 1password [--item NOME]   busca os logins no 1Password pelo programa op dele; sem arquivo
fox check API_KEY               preenchido? tamanho e data
fox status                      aplicativo aberto, destrancado, acesso do agente
```

O `run` funciona com o aplicativo destrancado e o **Acesso do agente** ligado. É o aplicativo que inicia o comando, na pasta e com o ambiente de quem chamou, e devolve a saída ao `fox`; os valores nunca passam pelo processo do terminal. Antes de um comando ser iniciado, a janela mostra a linha de comando, o arquivo do programa, a pasta e os itens pedidos: **Permitir uma vez**, **Sempre permitir este comando** ou **Negar**. Cada uso aparece em **Atividade**. Valores que surgirem na saída do programa são trocados por `[NOME]`.

| Confirmação | Atividade |
|---|---|
| ![Confirmação](pt/approve.png) | ![Atividade](pt/activity.png) |

O [AGENTS.md](../AGENTS.md) traz instruções (em inglês) para colar no contexto de um agente.

## O arquivo

```
#!foxlocker 1
#!recipient age1pq1…
#!folder Infraestrutura
#!seal 12 m7Yc…

## Infraestrutura

#: kind = token
#: title = API do provedor de DNS
#: expires = 2027-06-30
#: updated = 2026-12-07T18:02:11Z
#: seal = 4pQ0…
DNS_API_TOKEN=sealed:YWdlLWVuY3J5cHRpb24ub3JnL3YxCi0+IG1sa2VtNzY4eDI1NTE5…
```

Os valores são textos cifrados age padrão (base64, sem preenchimento) com `{"n": nome, "v": valor}`. As linhas `seal` são o selo: um HMAC-SHA-256 de cada item (nome, campos e valor) e, no cabeçalho, da lista de itens selados com um número de versão. A chave do selo é derivada da chave privada, então só o aplicativo destrancado consegue produzi-lo. O que foi alterado, removido ou adicionado por fora aparece para revisão ao destrancar. As 24 palavras são a forma BIP-39 da identidade age de 32 bytes. Abrir o cofre com a ferramenta `age` de referência, sem este aplicativo, decorre disso, mas ainda não foi verificado.

## Segurança

Windows e Linux são as plataformas testadas. No Windows os testes dirigem a janela inteira; no Linux cobrem a biblioteca, o comando contra o aplicativo em execução e um percurso pela janela numa tela virtual. **O código não passou por revisão de segurança independente.** Leia o [SECURITY.md](../SECURITY.md) (em inglês) para saber o que o desenho protege e o que não protege, antes de confiar a ele algo importante.

## Compilar

Requer Rust e Node.js. No Linux, também as bibliotecas da janela: `libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev build-essential pkg-config` (nomes do Debian e do Ubuntu).

```
npm install
npm run build                           # aplicativo -> target/release/foxlocker
cargo build --release -p foxlocker-cli  # comando    -> target/release/fox
```

Testes:

```
cargo test -p foxlocker-core -p foxlocker-cli
cargo build -p foxlocker -p foxlocker-cli && cargo build -p foxlocker-core --examples
python tests/e2e.py     # comando <-> aplicativo, janela oculta
python tests/gui.py     # a janela real pela porta de depuração do WebView2 (Windows)
```

No Linux o `tests/e2e.py` precisa de uma tela; uma virtual serve: `dbus-run-session -- xvfb-run -a python3 tests/e2e.py`.

A versão para Linux (`.deb`, AppImage e um arquivo com os dois programas) é compilada num contêiner baseado no Ubuntu 22.04, o sistema mais antigo em que ela promete rodar:

```
packaging/linux/build.sh    # precisa do Docker; deixa os arquivos em dist/linux/
```

Onde as coisas ficam: `%APPDATA%\foxlocker` no Windows, `~/.config/foxlocker` no Linux (`FOX_HOME` troca os dois).

Notas do Linux:

- O `.deb` instala o pacote `fox-locker`: `sudo apt remove fox-locker` tira. O cofre e a pasta `~/.config/foxlocker` ficam.
- Um AppImage precisa do FUSE para se montar. Onde não houver, rode com `--appimage-extract-and-run`.
- Se a janela ficar em branco numa máquina com placa NVIDIA, inicie com `WEBKIT_DISABLE_DMABUF_RENDERER=1`. É um problema conhecido do navegador embutido do sistema, não do aplicativo.
- O token do GitHub é guardado pelo credential helper do Git. Num sistema sem nenhum (um Linux recém-instalado costuma não ter), o aplicativo avisa ao conectar: configure um, por exemplo com a CLI do GitHub (`gh auth login` e depois `gh auth setup-git`), e conecte com o campo do token vazio.
