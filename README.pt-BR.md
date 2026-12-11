# FoxLocker

<p>
<a href="README.md"><img src="docs/flags/us.svg" width="18" alt=""> English</a> ·
<img src="docs/flags/br.svg" width="18" alt=""> <b>Português</b> ·
<a href="README.es.md"><img src="docs/flags/es.svg" width="18" alt=""> Español</a> ·
<a href="README.fr.md"><img src="docs/flags/fr.svg" width="18" alt=""> Français</a> ·
<a href="README.de.md"><img src="docs/flags/de.svg" width="18" alt=""> Deutsch</a> ·
<a href="README.ru.md"><img src="docs/flags/ru.svg" width="18" alt=""> Русский</a> ·
<a href="README.zh-CN.md"><img src="docs/flags/cn.svg" width="18" alt=""> 简体中文</a> ·
<a href="README.ja.md"><img src="docs/flags/jp.svg" width="18" alt=""> 日本語</a> ·
<a href="README.ko.md"><img src="docs/flags/kr.svg" width="18" alt=""> 한국어</a>
</p>

Um gerenciador de senhas que mora no seu computador. Sem conta, sem assinatura, nada enviado a ninguém.

![FoxLocker](docs/pt/main.png)

## O que você ganha

- **Uma frase abre tudo.** Você decora uma frase. O FoxLocker guarda todas as outras senhas.
- **As senhas ficam com você.** Elas são gravadas num arquivo trancado, no seu computador. Não existe servidor do FoxLocker nem conta para criar.
- **Uma cópia no papel.** O FoxLocker entrega 24 palavras para você anotar. Elas trazem tudo de volta se o computador quebrar ou se você esquecer a frase.
- **Gratuito.** Sem planos, sem anúncios. O código é público.

## Baixar

### Windows

1. Clique em **[Baixar o FoxLocker para Windows](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)**.
2. Abra o arquivo baixado. Não há nada para instalar.
3. Na primeira vez, o Windows mostra um aviso azul, porque o aplicativo é novo e não está registrado na Microsoft. Clique em **Mais informações** e depois em **Executar assim mesmo**.

Funciona no Windows 10 e no 11.

### Linux

- **Ubuntu, Debian, Linux Mint e parentes:** baixe o **[foxlocker_amd64.deb](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker_amd64.deb)** e abra o arquivo, ou rode `sudo apt install ./foxlocker_amd64.deb` na pasta onde ele foi salvo. Ele instala o aplicativo e o comando `fox`.
- **Qualquer outra distribuição:** baixe o **[FoxLocker-x86_64.AppImage](https://github.com/motascientist/foxlocker/releases/latest/download/FoxLocker-x86_64.AppImage)**, permita que ele execute (`chmod +x FoxLocker-x86_64.AppImage`) e abra.

Funciona em sistemas Intel/AMD de 64 bits, a partir do Ubuntu 22.04 ou do Debian 12. A cópia no GitHub precisa do Git instalado.

## Primeira vez: cerca de 5 minutos

![Primeira vez: cerca de 5 minutos](docs/pt/guide-first-time.png)

### 1. Abra o FoxLocker

Baixe e abra, como descrito acima.

### 2. Clique em **Criar cofre**

O cofre é o arquivo trancado que vai guardar as suas senhas.

![Clique em **Criar cofre**](docs/pt/welcome.png)

### 3. Escolha onde salvar e a frase-mestra

1. Clique em **Escolher onde salvar** e escolha uma pasta. A pasta Documentos serve.
2. Digite uma frase-mestra: algumas palavras de que você vai se lembrar. **Sugerir** sorteia seis palavras para você.
3. Digite de novo e clique em **Criar cofre**.

A frase-mestra é a única coisa que você vai digitar todo dia. Ninguém consegue redefini-la para você, então escolha algo que não vá esquecer.

![Escolha onde salvar e a frase-mestra](docs/pt/create.png)

### 4. Anote as 24 palavras no papel

O FoxLocker mostra 24 palavras, uma única vez. Anote no papel, na ordem, e guarde o papel num lugar seguro, longe do computador. Depois marque **Anotei as palavras e guardei**.

Você vai precisar delas em duas situações: num computador novo e se esquecer a frase-mestra.

![Anote as 24 palavras no papel](docs/pt/recovery-words.png)

### 5. Guarde a primeira senha

1. Clique em **Novo**.
2. Preencha **Título** (por exemplo, "E-mail"), **Usuário** e **Senha**. **Gerar** cria uma senha forte para você.
3. Clique em **Salvar**.

O mesmo formulário guarda outras duas coisas, escolhidas no topo: um **Token de API** e uma **Nota segura**, que é qualquer texto particular.

![Guarde a primeira senha](docs/pt/new.png)

## No dia a dia

![No dia a dia](docs/pt/guide-every-day.png)

1. **Abra o FoxLocker e digite a frase-mestra.** As correntes giram por cerca de um segundo e o cofre abre.
2. **Ache o item.** Digite parte do nome em **Buscar** e clique nele.
3. **Clique em copiar, ao lado da senha.** O olho mostra a senha na tela por 30 segundos.
4. **Cole onde precisar**, com Ctrl+V.

O FoxLocker apaga a senha copiada depois de 30 segundos e se tranca sozinho depois de 5 minutos sem uso. Os dois tempos mudam em **Ajustes**.

| A tela de destrancar | Um item, com a senha à mostra |
|---|---|
| ![A tela de destrancar](docs/pt/lock.png) | ![Um item, com a senha à mostra](docs/pt/revealed.png) |

Para organizar, clique em **Nova pasta** na coluna da esquerda. Para mover um item, clique em **Editar** e escolha outra pasta.

## Traga suas senhas do Chrome ou do Bitwarden

Você não precisa digitar de novo o que outro aplicativo já guarda. O FoxLocker lê o arquivo que esse aplicativo exporta.

1. **Exporte do outro aplicativo.** Chrome, Edge, Brave ou Firefox: nas configurações de senhas do navegador, escolha **Exportar senhas**. Bitwarden: **Ferramentas → Exportar cofre**, formato `.json`, sem senha no arquivo.
2. **No FoxLocker, abra Ajustes → Importar senhas** e clique em **Escolher o arquivo exportado**.
3. **Leia a lista.** Linhas do mesmo site e do mesmo usuário viram um item só. Se a mesma conta veio com senhas diferentes, o FoxLocker fica com a mais recente quando o arquivo traz as datas, e pede para você escolher quando não traz. O que o cofre já tem fica como está.
4. **Clique em Importar.** As senhas que não foram escolhidas não se perdem: ficam na nota do item.

![Traga suas senhas do Chrome ou do Bitwarden](docs/pt/import.png)

**O 1Password** não precisa de arquivo. Com o programa de linha de comando dele (`op`) instalado, clique em **Buscar no 1Password** no mesmo lugar: o 1Password pede a sua autorização e a mesma lista abre.

O arquivo exportado guarda suas senhas em texto aberto. O FoxLocker apaga esse arquivo ao terminar, a não ser que você desmarque. Mudou de ideia? **Ajustes → Desfazer a última importação** volta tudo atrás, enquanto nada mais tiver sido alterado.

Com um agente de IA, o agente roda `fox import <arquivo> --from chrome` (ou `bitwarden`). A mesma lista abre no FoxLocker para você confirmar, e o agente fica sabendo só os nomes do que entrou.

## Ache os logins que não funcionam mais

Um cofre preenchido ao longo dos anos junta senhas que foram trocadas em outro lugar. Cada login mostra se foi conferido: **Funciona**, **Não funciona** ou **Nunca conferida**.

- **Abra o login e clique em Testar no site.** O FoxLocker diz em qual site vai conectar, tenta entrar uma vez e grava o resultado no item.
- **Isso funciona nos sites cujo login o FoxLocker conhece** (hoje: n8n e sites com autenticação HTTP Basic). Para qualquer outro site ele não envia nada e pergunta a você: entre no site e responda **Sim** ou **Não**.
- **Use o filtro acima da lista** para ver só os logins nunca conferidos, os que não funcionam ou os **repetidos**: dois itens para o mesmo site e o mesmo usuário, dos quais um costuma estar velho.

![Ache os logins que não funcionam mais](docs/pt/checked.png)

Trocar a senha ou o usuário de um item apaga a marca dele. Com um agente de IA: `fox verify NOME` pergunta a você na janela e conta ao agente só o resultado.

## Guarde uma cópia em lugar seguro

O seu cofre é um arquivo. Se o computador quebrar e não houver cópia desse arquivo, as senhas se perdem. Escolha um destes caminhos:

| Onde | Como |
|---|---|
| **Uma pasta na nuvem** (o mais simples) | Ao criar o cofre, salve dentro da pasta do Google Drive, do OneDrive ou do Dropbox. O arquivo está trancado, então o serviço de nuvem não consegue ler as suas senhas. |
| **Um pendrive** | Copie o arquivo do cofre para ele de tempos em tempos. |
| **GitHub** (automático, para quem já usa) | Crie um repositório **privado** e vazio. No FoxLocker, abra **Ajustes → Sincronização com o GitHub**, digite `usuario/repositorio` e clique em **Conectar**. Dali em diante cada mudança é guardada lá sozinha. Precisa do Git instalado; as [notas técnicas](docs/technical.pt-BR.md#sincronização-com-o-github) trazem os detalhes. |

Já criou o cofre em outro lugar? Feche o FoxLocker, mova o arquivo para a pasta da nuvem e abra o FoxLocker de novo. Ele avisa **Cofre não encontrado**: clique em **Abrir outro cofre** e escolha o arquivo.

## Computador novo

![Computador novo](docs/pt/guide-new-computer.png)

1. **Baixe o FoxLocker no computador novo e abra.**
2. **Diga onde está o seu cofre.**
   - No GitHub: clique em **Usar um repositório do GitHub**, digite `usuario/repositorio` e conecte.
   - Numa pasta da nuvem ou num pendrive: clique em **Abrir cofre existente** e escolha o arquivo.
3. **Digite as 24 palavras do papel.** O FoxLocker mostra uma tela chamada **Computador novo**.
4. **Escolha a frase-mestra deste computador** e clique em **Configurar este computador**.

A frase-mestra do computador antigo não funciona no novo, de propósito: uma cópia do seu arquivo não serve para nada a quem não tem o papel.

![Computador novo](docs/pt/new-computer.png)

## Com um agente de IA

O FoxLocker deixa um agente de IA, como o Claude Code, usar uma senha ou um token sem nunca enxergar o valor. O agente pede, **você clica num botão para permitir**, e o valor vai direto para o programa que precisa dele.

![Com um agente de IA](docs/pt/guide-agent.png)

1. **Baixe o [`fox.exe`](https://github.com/motascientist/foxlocker/releases/latest/download/fox.exe)** e salve numa pasta que o terminal do agente alcance, por exemplo ao lado do seu projeto. É o pequeno comando que o agente usa para pedir.
2. **Ligue o Acesso do agente**, a chave no pé da coluna da esquerda do FoxLocker. Ela começa desligada.
3. **Ensine o agente a pedir.** Cole o texto do [AGENTS.md](AGENTS.md) (em inglês) nas instruções do agente.
4. **Quando o agente precisar de um segredo, o FoxLocker mostra uma janela** com o comando que ele quer rodar e os itens que pede. Clique em **Permitir uma vez**. **Sempre permitir este comando** para de perguntar para aquele mesmo comando, e **Negar** não entrega nada.
5. **O FoxLocker roda o comando com o valor.** O valor nunca chega ao agente nem ao terminal dele: se o programa imprimir, sai como `[NOME]`.

Por que o botão existe: nada sai do cofre sem que uma pessoa, na frente da tela, diga sim. O agente enxerga os nomes dos seus itens, nunca os valores. Se ninguém responder em dois minutos, o pedido é negado, e todo pedido fica listado em **Atividade**.

O agente também pode pedir para criar, trocar ou apagar um item. O FoxLocker pergunta a você toda vez, e nada muda sem a sua permissão.

![Com um agente de IA](docs/pt/approve.png)

O FoxLocker precisa estar aberto e destrancado. Os comandos que o agente pode usar estão nas [notas técnicas](docs/technical.pt-BR.md#scripts-e-agentes-de-ia).

No Linux, o comando `fox` vem junto com o `.deb`. Com o AppImage, baixe o [`fox`](https://github.com/motascientist/foxlocker/releases/latest/download/fox-linux-x86_64), permita que ele execute (`chmod +x`) e coloque numa pasta do seu `PATH`.

## Se algo der errado

| O que aconteceu | O que fazer |
|---|---|
| Esqueci a frase-mestra | Na tela de destrancar, clique em **Usar as palavras de recuperação**, digite as 24 palavras e escolha uma frase nova. |
| Meu computador quebrou ou foi roubado | Siga **Computador novo**, com a sua cópia do arquivo do cofre. Quem estiver com o computador antigo ainda precisa da sua frase-mestra para abrir qualquer coisa. |
| Perdi o papel com as 24 palavras | Enquanto ainda consegue abrir o cofre, vá em **Ajustes → Mostrar as palavras de recuperação** e anote de novo. |
| Perdi a frase-mestra **e** as 24 palavras | O cofre não pode ser aberto, nem por você nem por mais ninguém. Não existe porta dos fundos nem a quem recorrer. |
| O Windows diz que o arquivo pode ser perigoso | Ele diz isso de todo aplicativo novo cujo autor não comprou um certificado. Clique em **Mais informações** e depois em **Executar assim mesmo**. |
| Não quero as correntes nem o som | **Ajustes → Ao abrir o cofre**: escolha **Correntes, sem som** ou **Nada**. |
| O FoxLocker diz que o cofre mudou fora dele | Algo foi adicionado, alterado ou removido sem o aplicativo: outro computador, o comando `fox` com o aplicativo fechado, uma edição à mão ou alguém com acesso ao arquivo. Se foi você, clique em **Confirmar**. Marque **Desfazer** no que não reconhecer, e aquele item volta a ser como este computador viu da última vez. |
| O FoxLocker diz que este não é o cofre que este computador conhece | A chave dentro do arquivo foi trocada, então ele deixou de ser o seu cofre. Clique em **Devolver a cópia em que este computador confiava**. Essa tela nunca pede a frase-mestra nem as 24 palavras; não as digite em lugar nenhum por causa dela. |

## Perguntas comuns

**É seguro?**
Cada senha é criptografada no seu computador antes de ser gravada, e a chave que abre o arquivo nunca fica dentro do arquivo. O código é público, então qualquer pessoa pode conferir. Ele ainda não passou pela revisão de uma empresa de segurança independente. Os detalhes estão no [SECURITY.md](SECURITY.md) (em inglês).

**Precisa de internet?**
Não. O FoxLocker só se conecta quando você pede: para a cópia no GitHub, e quando você clica em **Testar no site**, que fala só com aquele site.

**Ele digita a senha no navegador para mim?**
Não. Você copia a senha no FoxLocker e cola no site.

**Funciona no celular ou no Mac?**
Ainda não. Só Windows e Linux.

**Quanto custa?**
Nada.

## Para desenvolvedores

A parte técnica está em [docs/technical.pt-BR.md](docs/technical.pt-BR.md): o formato do arquivo, a criptografia, todos os comandos do `fox` e como compilar o aplicativo. O modelo de segurança está no [SECURITY.md](SECURITY.md) (em inglês).

## Licença

MIT. Fontes: Instrument Sans e JetBrains Mono (SIL OFL). Ícones: Lucide (ISC). Bandeiras: flag-icons (MIT). Marcas: Simple Icons (CC0); são marcas registradas dos seus donos e aparecem só para identificar os itens.
