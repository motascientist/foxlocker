# FoxLocker

<p>
<a href="README.md"><img src="docs/flags/us.svg" width="18" alt=""> English</a> ·
<a href="README.pt-BR.md"><img src="docs/flags/br.svg" width="18" alt=""> Português</a> ·
<img src="docs/flags/es.svg" width="18" alt=""> <b>Español</b> ·
<a href="README.fr.md"><img src="docs/flags/fr.svg" width="18" alt=""> Français</a> ·
<a href="README.de.md"><img src="docs/flags/de.svg" width="18" alt=""> Deutsch</a> ·
<a href="README.ru.md"><img src="docs/flags/ru.svg" width="18" alt=""> Русский</a> ·
<a href="README.zh-CN.md"><img src="docs/flags/cn.svg" width="18" alt=""> 简体中文</a> ·
<a href="README.ja.md"><img src="docs/flags/jp.svg" width="18" alt=""> 日本語</a> ·
<a href="README.ko.md"><img src="docs/flags/kr.svg" width="18" alt=""> 한국어</a>
</p>

Un gestor de contraseñas que vive en tu propio equipo. Sin cuenta, sin suscripción, sin enviar nada a nadie.

![FoxLocker](docs/en/main.png)

> Las pantallas de la aplicación están en inglés y en portugués. Los nombres de los botones aparecen aquí tal como se ven en pantalla.

## Qué obtienes

- **Una frase lo abre todo.** Tú recuerdas una frase. FoxLocker guarda todas las demás contraseñas.
- **Tus contraseñas se quedan contigo.** Se guardan en un archivo cerrado, en tu equipo. No existe un servidor de FoxLocker ni hay que crear una cuenta.
- **Una copia en papel.** FoxLocker te da 24 palabras para escribir en papel. Con ellas lo recuperas todo si el equipo deja de funcionar o si olvidas la frase.
- **Gratis.** Sin planes, sin anuncios. El código es público.

## Descargar

### Windows

1. Haz clic en **[Descargar FoxLocker para Windows](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)**.
2. Abre el archivo descargado. No hay nada que instalar.
3. La primera vez, Windows muestra un aviso azul, porque la aplicación es nueva y no está registrada en Microsoft. Haz clic en **Más información** y luego en **Ejecutar de todas formas**.

Funciona en Windows 10 y 11.

### Linux

- **Ubuntu, Debian, Linux Mint y derivadas:** descarga **[foxlocker_amd64.deb](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker_amd64.deb)** y ábrelo, o ejecuta `sudo apt install ./foxlocker_amd64.deb` en la carpeta donde se guardó. Instala la aplicación y el comando `fox`.
- **Cualquier otra distribución:** descarga **[FoxLocker-x86_64.AppImage](https://github.com/motascientist/foxlocker/releases/latest/download/FoxLocker-x86_64.AppImage)**, dale permiso de ejecución (`chmod +x FoxLocker-x86_64.AppImage`) y ábrelo.

Funciona en sistemas Intel/AMD de 64 bits, a partir de Ubuntu 22.04 o Debian 12. La copia en GitHub necesita tener Git instalado.

## Primera vez: unos 5 minutos

![Primera vez: unos 5 minutos](docs/es/guide-first-time.png)

### 1. Abre FoxLocker

Descárgalo y ábrelo, como se explica arriba.

### 2. Haz clic en **Create a vault** (crear una bóveda)

La bóveda es el archivo cerrado que guardará tus contraseñas.

![Haz clic en **Create a vault** (crear una bóveda)](docs/en/welcome.png)

### 3. Elige dónde guardarla y una frase maestra

1. Haz clic en **Choose where to save** y elige una carpeta. La carpeta Documentos sirve.
2. Escribe una frase maestra (*Passphrase*): unas pocas palabras que vayas a recordar. **Suggest** elige seis palabras al azar.
3. Escríbela otra vez y haz clic en **Create vault**.

La frase maestra es lo único que escribirás cada día. Nadie puede restablecerla por ti, así que elige algo que no vayas a olvidar.

![Elige dónde guardarla y una frase maestra](docs/en/create.png)

### 4. Escribe las 24 palabras en papel

FoxLocker muestra 24 palabras, una sola vez. Escríbelas en papel, en orden, y guarda el papel en un lugar seguro, lejos del equipo. Después marca **I wrote the words down and stored them**.

Las necesitarás en dos casos: en un equipo nuevo y si olvidas la frase maestra.

![Escribe las 24 palabras en papel](docs/en/recovery-words.png)

### 5. Guarda tu primera contraseña

1. Haz clic en **New**.
2. Rellena **Title** (por ejemplo, "Correo"), **Username** (usuario) y **Password** (contraseña). **Generate** crea una contraseña fuerte.
3. Haz clic en **Save**.

El mismo formulario guarda otras dos cosas, que se eligen arriba: un **API token** y una **Secure note**, que es cualquier texto privado.

![Guarda tu primera contraseña](docs/en/new.png)

## Cada día

![Cada día](docs/es/guide-every-day.png)

1. **Abre FoxLocker y escribe tu frase maestra.** Las cadenas giran un segundo y la bóveda se abre.
2. **Busca la entrada.** Escribe parte del nombre en **Search** y haz clic en ella.
3. **Haz clic en el icono de copiar, junto a la contraseña.** El icono del ojo muestra la contraseña en pantalla durante 30 segundos.
4. **Pégala donde la necesites**, con Ctrl+V.

FoxLocker borra la contraseña copiada a los 30 segundos y se bloquea solo tras 5 minutos sin uso. Los dos tiempos se cambian en **Settings**.

| La pantalla de desbloqueo | Una entrada, con la contraseña visible |
|---|---|
| ![La pantalla de desbloqueo](docs/en/lock.png) | ![Una entrada, con la contraseña visible](docs/en/revealed.png) |

Para ordenar, haz clic en **New folder** en la columna izquierda. Para mover una entrada, haz clic en **Edit** y elige otra carpeta.

## Trae tus contraseñas de Chrome o de Bitwarden

No hace falta volver a escribir lo que otra aplicación ya guarda. FoxLocker lee el archivo que esa aplicación exporta.

1. **Exporta desde la otra aplicación.** Chrome, Edge, Brave o Firefox: en los ajustes de contraseñas del navegador, elige **Exportar contraseñas**. Bitwarden: **Herramientas → Exportar caja fuerte**, formato `.json`, sin contraseña en el archivo.
2. **En FoxLocker, abre Settings → Import passwords** y haz clic en **Choose the exported file**.
3. **Lee la lista.** Las líneas del mismo sitio y el mismo usuario se convierten en una sola entrada. Si la misma cuenta llegó con contraseñas distintas, FoxLocker se queda con la más reciente cuando el archivo trae las fechas, y te pide elegir cuando no las trae. Lo que la caja fuerte ya tiene se deja como está.
4. **Haz clic en Import.** Las contraseñas que no se eligieron no se pierden: quedan en la nota de la entrada.

![Trae tus contraseñas de Chrome o de Bitwarden](docs/en/import.png)

**1Password** no necesita archivo. Con su herramienta de línea de comandos (`op`) instalada, haz clic en **Fetch from 1Password** en el mismo lugar: 1Password te pide permiso y se abre la misma lista.

El archivo exportado guarda tus contraseñas en texto sin cifrar. FoxLocker lo borra al terminar, salvo que desmarques esa casilla. ¿Cambiaste de idea? **Settings → Undo the last import** lo deshace todo, mientras no se haya cambiado nada más.

Con un agente de IA, el agente ejecuta `fox import <archivo> --from chrome` (o `bitwarden`). La misma lista se abre en FoxLocker para que la confirmes, y el agente solo conoce los nombres de lo que entró.

## Encuentra los inicios de sesión que ya no funcionan

Una caja fuerte que se llena durante años acumula contraseñas que se cambiaron en otro sitio. Cada inicio de sesión muestra si fue comprobado: **Works**, **Does not work** o **Never checked**.

- **Abre el inicio de sesión y haz clic en Test on the site.** FoxLocker indica a qué sitio se va a conectar, intenta iniciar sesión una vez y anota el resultado en la entrada.
- **Funciona con los sitios cuyo inicio de sesión FoxLocker conoce** (hoy: n8n y los sitios con autenticación HTTP Basic). Para cualquier otro sitio no envía nada y te pregunta a ti: inicia sesión por tu cuenta y responde **Yes** o **No**.
- **Usa el filtro que está sobre la lista** para ver solo los inicios de sesión nunca comprobados, los que no funcionan o los **repetidos**: dos entradas para el mismo sitio y el mismo usuario, de las que una suele estar obsoleta.

![Encuentra los inicios de sesión que ya no funcionan](docs/en/checked.png)

Cambiar la contraseña o el usuario de una entrada borra su marca. Con un agente de IA: `fox verify NOMBRE` te pregunta en la ventana y le dice al agente solo el resultado.

## Guarda una copia en un lugar seguro

Tu bóveda es un archivo. Si el equipo deja de funcionar y no hay copia de ese archivo, las contraseñas se pierden. Elige una de estas opciones:

| Dónde | Cómo |
|---|---|
| **Una carpeta en la nube** (lo más sencillo) | Al crear la bóveda, guárdala dentro de la carpeta de Google Drive, OneDrive o Dropbox. El archivo está cerrado, así que el servicio de nube no puede leer tus contraseñas. |
| **Una memoria USB** | Copia en ella el archivo de la bóveda de vez en cuando. |
| **GitHub** (automático, para quien ya lo usa) | Crea un repositorio **privado** y vacío. En FoxLocker, abre **Settings → GitHub sync**, escribe `usuario/repositorio` y haz clic en **Connect**. Desde entonces cada cambio se guarda allí solo. Necesita Git instalado; los detalles están en las [notas técnicas](docs/technical.md#github-sync) (en inglés). |

¿Ya creaste la bóveda en otro sitio? Cierra FoxLocker, mueve el archivo a la carpeta de la nube y abre FoxLocker de nuevo. Dirá **Vault not found**: haz clic en **Open another vault** y elige el archivo.

## Un equipo nuevo

![Un equipo nuevo](docs/es/guide-new-computer.png)

1. **Descarga FoxLocker en el equipo nuevo y ábrelo.**
2. **Indícale dónde está tu bóveda.**
   - En GitHub: haz clic en **Use a GitHub repository**, escribe `usuario/repositorio` y conecta.
   - En una carpeta de la nube o en una memoria USB: haz clic en **Open an existing vault** y elige el archivo.
3. **Escribe las 24 palabras de tu papel.** FoxLocker muestra una pantalla llamada **New computer**.
4. **Elige una frase maestra para este equipo** y haz clic en **Set up this computer**.

La frase maestra del equipo anterior no funciona en el nuevo, a propósito: una copia de tu archivo no le sirve de nada a quien no tenga el papel.

![Un equipo nuevo](docs/en/new-computer.png)

## Con un agente de IA

FoxLocker permite que un agente de IA, como Claude Code, use una contraseña o un token sin llegar a verlo. El agente lo pide, **tú haces clic en un botón para permitirlo**, y el valor va directo al programa que lo necesita.

![Con un agente de IA](docs/es/guide-agent.png)

1. **Descarga [`fox.exe`](https://github.com/motascientist/foxlocker/releases/latest/download/fox.exe)** y guárdalo en una carpeta a la que llegue la terminal del agente, por ejemplo junto a tu proyecto. Es el pequeño comando que el agente usa para pedir.
2. **Activa Agent access**, el interruptor al pie de la columna izquierda de FoxLocker. Empieza apagado.
3. **Enseña al agente a pedir.** Pega el texto de [AGENTS.md](AGENTS.md) (en inglés) en las instrucciones del agente.
4. **Cuando el agente necesita un secreto, FoxLocker muestra una ventana** con el comando que quiere ejecutar y las entradas que pide. Haz clic en **Allow once** (permitir una vez). **Always allow this command** deja de preguntar para ese mismo comando, y **Deny** no entrega nada.
5. **FoxLocker ejecuta el comando con el valor.** El valor nunca llega al agente ni a su terminal: si el programa lo imprime, se ve como `[NAME]`.

Por qué existe el botón: nada sale de la bóveda sin que una persona, delante de la pantalla, diga que sí. El agente ve los nombres de tus entradas, nunca sus valores. Si nadie responde en dos minutos, la solicitud se deniega, y todas quedan registradas en **Activity**.

El agente también puede pedir crear, reemplazar o borrar una entrada. FoxLocker te pregunta cada vez, y nada cambia si no lo permites.

![Con un agente de IA](docs/en/approve.png)

FoxLocker tiene que estar abierto y desbloqueado. Los comandos que el agente puede usar están en las [notas técnicas](docs/technical.md#scripts-and-ai-agents) (en inglés).

En Linux, el comando `fox` viene con el `.deb`. Con el AppImage, descarga [`fox`](https://github.com/motascientist/foxlocker/releases/latest/download/fox-linux-x86_64), dale permiso de ejecución (`chmod +x`) y colócalo en una carpeta de tu `PATH`.

## Si algo sale mal

| Qué pasó | Qué hacer |
|---|---|
| Olvidé la frase maestra | En la pantalla de desbloqueo, haz clic en **Use the recovery words**, escribe las 24 palabras y elige una frase nueva. |
| Mi equipo dejó de funcionar o me lo robaron | Sigue **Un equipo nuevo**, con tu copia del archivo de la bóveda. Quien tenga el equipo anterior sigue necesitando tu frase maestra para abrir cualquier cosa. |
| Perdí el papel con las 24 palabras | Mientras todavía puedas abrir la bóveda, ve a **Settings → Show the recovery words** y escríbelas de nuevo. |
| Perdí la frase maestra **y** las 24 palabras | La bóveda no se puede abrir, ni tú ni nadie. No hay puerta trasera ni a quién llamar. |
| Windows dice que el archivo puede ser peligroso | Lo dice de toda aplicación nueva cuyo autor no compró un certificado. Haz clic en **Más información** y luego en **Ejecutar de todas formas**. |
| No quiero las cadenas ni el sonido | **Settings → When the vault opens**: elige **Chains, no sound** o **Nothing**. |
| FoxLocker dice que la bóveda cambió fuera de la aplicación | Algo se añadió, cambió o eliminó sin la aplicación: otro equipo, el comando `fox` con la aplicación cerrada, una edición a mano o alguien con acceso al archivo. Si fuiste tú, haz clic en **Confirm**. Marca **Undo** en lo que no reconozcas, y esa entrada vuelve a estar como este equipo la vio por última vez. |
| FoxLocker dice que esta no es la bóveda que este equipo conoce | La clave dentro del archivo fue reemplazada, así que ya no es tu bóveda. Haz clic en **Put back the copy this computer trusted**. Esa pantalla nunca pide tu frase maestra ni las 24 palabras; no las escribas en ningún sitio por ella. |

## Preguntas frecuentes

**¿Es seguro?**
Cada contraseña se cifra en tu equipo antes de guardarse, y la clave que abre el archivo nunca se guarda dentro del archivo. El código es público, así que cualquiera puede comprobarlo. Todavía no lo ha revisado una empresa de seguridad independiente. Los detalles están en [SECURITY.md](SECURITY.md) (en inglés).

**¿Necesita internet?**
No. FoxLocker solo se conecta cuando tú lo pides: para la copia en GitHub, y cuando haces clic en **Test on the site**, que habla solo con ese sitio.

**¿Escribe las contraseñas en el navegador por mí?**
No. Copias la contraseña en FoxLocker y la pegas en el sitio web.

**¿Funciona en el teléfono o en Mac?**
Todavía no. Solo Windows y Linux.

**¿Cuánto cuesta?**
Nada.

## Para desarrolladores

La parte técnica está en [docs/technical.md](docs/technical.md) (en inglés): el formato del archivo, el cifrado, todos los comandos de `fox` y cómo compilar la aplicación. El modelo de seguridad está en [SECURITY.md](SECURITY.md).

## Licencia

MIT. Fuentes: Instrument Sans y JetBrains Mono (SIL OFL). Iconos: Lucide (ISC). Banderas: flag-icons (MIT). Marcas: Simple Icons (CC0); son marcas registradas de sus dueños y se muestran solo para identificar las entradas.
