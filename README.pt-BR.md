# FoxLocker

[English](README.md) · **Português**

Um gerenciador de senhas que mora no seu computador. Sem conta, sem assinatura, nada enviado a ninguém.

![FoxLocker](docs/pt/main.png)

## O que você ganha

- **Uma frase abre tudo.** Você decora uma frase. O FoxLocker guarda todas as outras senhas.
- **As senhas ficam com você.** Elas são gravadas num arquivo trancado, no seu computador. Não existe servidor do FoxLocker nem conta para criar.
- **Uma cópia no papel.** O FoxLocker entrega 24 palavras para você anotar. Elas trazem tudo de volta se o computador quebrar ou se você esquecer a frase.
- **Gratuito.** Sem planos, sem anúncios. O código é público.

## Baixar

1. Clique em **[Baixar o FoxLocker para Windows](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)**.
2. Abra o arquivo baixado. Não há nada para instalar.
3. Na primeira vez, o Windows mostra um aviso azul, porque o aplicativo é novo e não está registrado na Microsoft. Clique em **Mais informações** e depois em **Executar assim mesmo**.

Funciona no Windows 10 e no 11.

## Primeira vez: cerca de 5 minutos

![Primeira vez: baixar e abrir, criar o cofre, escolher a frase-mestra, anotar as 24 palavras no papel, guardar a primeira senha](docs/pt/guide-first-time.png)

### 1. Abra o FoxLocker

Baixe e abra, como descrito acima.

### 2. Clique em **Criar cofre**

O cofre é o arquivo trancado que vai guardar as suas senhas.

![A primeira tela, com o botão Criar cofre](docs/pt/welcome.png)

### 3. Escolha onde salvar e a frase-mestra

1. Clique em **Escolher onde salvar** e escolha uma pasta. A pasta Documentos serve.
2. Digite uma frase-mestra: algumas palavras de que você vai se lembrar. **Sugerir** sorteia seis palavras para você.
3. Digite de novo e clique em **Criar cofre**.

A frase-mestra é a única coisa que você vai digitar todo dia. Ninguém consegue redefini-la para você, então escolha algo que não vá esquecer.

![Novo cofre: onde salvar e a frase-mestra](docs/pt/create.png)

### 4. Anote as 24 palavras no papel

O FoxLocker mostra 24 palavras, uma única vez. Anote no papel, na ordem, e guarde o papel num lugar seguro, longe do computador. Depois marque **Anotei as palavras e guardei**.

Você vai precisar delas em duas situações: num computador novo e se esquecer a frase-mestra.

![As 24 palavras de recuperação](docs/pt/recovery-words.png)

### 5. Guarde a primeira senha

1. Clique em **Novo**.
2. Preencha **Título** (por exemplo, "E-mail"), **Usuário** e **Senha**. **Gerar** cria uma senha forte para você.
3. Clique em **Salvar**.

O mesmo formulário guarda outras duas coisas, escolhidas no topo: um **Token de API** e uma **Nota segura**, que é qualquer texto particular.

![Novo item](docs/pt/new.png)

## No dia a dia

![No dia a dia: abrir e digitar a frase-mestra, achar o item, clicar em copiar, colar](docs/pt/guide-every-day.png)

1. **Abra o FoxLocker e digite a frase-mestra.** As correntes giram por cerca de um segundo e o cofre abre.
2. **Ache o item.** Digite parte do nome em **Buscar** e clique nele.
3. **Clique em copiar, ao lado da senha.** O olho mostra a senha na tela por 30 segundos.
4. **Cole onde precisar**, com Ctrl+V.

O FoxLocker apaga a senha copiada depois de 30 segundos e se tranca sozinho depois de 5 minutos sem uso. Os dois tempos mudam em **Ajustes**.

| A tela de destrancar | Um item, com a senha à mostra |
|---|---|
| ![Tela de destrancar](docs/pt/lock.png) | ![Um item](docs/pt/revealed.png) |

Para organizar, clique em **Nova pasta** na coluna da esquerda. Para mover um item, clique em **Editar** e escolha outra pasta.

## Guarde uma cópia em lugar seguro

O seu cofre é um arquivo. Se o computador quebrar e não houver cópia desse arquivo, as senhas se perdem. Escolha um destes caminhos:

| Onde | Como |
|---|---|
| **Uma pasta na nuvem** (o mais simples) | Ao criar o cofre, salve dentro da pasta do Google Drive, do OneDrive ou do Dropbox. O arquivo está trancado, então o serviço de nuvem não consegue ler as suas senhas. |
| **Um pendrive** | Copie o arquivo do cofre para ele de tempos em tempos. |
| **GitHub** (automático, para quem já usa) | Crie um repositório **privado** e vazio. No FoxLocker, abra **Ajustes → Sincronização com o GitHub**, digite `usuario/repositorio` e clique em **Conectar**. Dali em diante cada mudança é guardada lá sozinha. Precisa do Git instalado; as [notas técnicas](docs/technical.pt-BR.md#sincronização-com-o-github) trazem os detalhes. |

Já criou o cofre em outro lugar? Feche o FoxLocker, mova o arquivo para a pasta da nuvem e abra o FoxLocker de novo. Ele avisa **Cofre não encontrado**: clique em **Abrir outro cofre** e escolha o arquivo.

## Computador novo

![Computador novo: baixar, dizer onde está o arquivo do cofre, digitar as 24 palavras, escolher a frase-mestra deste computador](docs/pt/guide-new-computer.png)

1. **Baixe o FoxLocker no computador novo e abra.**
2. **Diga onde está o seu cofre.**
   - No GitHub: clique em **Usar um repositório do GitHub**, digite `usuario/repositorio` e conecte.
   - Numa pasta da nuvem ou num pendrive: clique em **Abrir cofre existente** e escolha o arquivo.
3. **Digite as 24 palavras do papel.** O FoxLocker mostra uma tela chamada **Computador novo**.
4. **Escolha a frase-mestra deste computador** e clique em **Configurar este computador**.

A frase-mestra do computador antigo não funciona no novo, de propósito: uma cópia do seu arquivo não serve para nada a quem não tem o papel.

![A tela Computador novo](docs/pt/new-computer.png)

## Se algo der errado

| O que aconteceu | O que fazer |
|---|---|
| Esqueci a frase-mestra | Na tela de destrancar, clique em **Usar as palavras de recuperação**, digite as 24 palavras e escolha uma frase nova. |
| Meu computador quebrou ou foi roubado | Siga **Computador novo**, com a sua cópia do arquivo do cofre. Quem estiver com o computador antigo ainda precisa da sua frase-mestra para abrir qualquer coisa. |
| Perdi o papel com as 24 palavras | Enquanto ainda consegue abrir o cofre, vá em **Ajustes → Mostrar as palavras de recuperação** e anote de novo. |
| Perdi a frase-mestra **e** as 24 palavras | O cofre não pode ser aberto, nem por você nem por mais ninguém. Não existe porta dos fundos nem a quem recorrer. |
| O Windows diz que o arquivo pode ser perigoso | Ele diz isso de todo aplicativo novo cujo autor não comprou um certificado. Clique em **Mais informações** e depois em **Executar assim mesmo**. |
| Não quero as correntes nem o som | **Ajustes → Ao abrir o cofre**: escolha **Correntes, sem som** ou **Nada**. |

## Perguntas comuns

**É seguro?**
Cada senha é cifrada no seu computador antes de ser gravada, e a chave que abre o arquivo nunca fica dentro do arquivo. O código é público, então qualquer pessoa pode conferir. Ele ainda não passou pela revisão de uma empresa de segurança independente. Os detalhes estão no [SECURITY.md](SECURITY.md) (em inglês).

**Precisa de internet?**
Não. O FoxLocker não se conecta a nada, a não ser que você ligue a cópia no GitHub.

**Ele digita a senha no navegador para mim?**
Não. Você copia a senha no FoxLocker e cola no site.

**Funciona no celular ou no Mac?**
Ainda não. Só no Windows.

**Quanto custa?**
Nada.

## Para desenvolvedores e agentes de IA

A parte técnica está em [docs/technical.pt-BR.md](docs/technical.pt-BR.md): o formato do arquivo, a criptografia, o comando `fox`, que deixa scripts e agentes de IA usarem um segredo sem lê-lo, e como compilar o aplicativo. O modelo de segurança está no [SECURITY.md](SECURITY.md), e o [AGENTS.md](AGENTS.md) traz instruções para colar no contexto de um agente (os dois em inglês).

## Licença

MIT. Fontes: Instrument Sans e JetBrains Mono (SIL OFL). Ícones: Lucide (ISC). Marcas: Simple Icons (CC0); são marcas registradas dos seus donos e aparecem só para identificar os itens.
