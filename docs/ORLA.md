# Orla 1.0.0

Barra de tarefas para Windows 11 x64. Derivação independente do [Smooth Desktop](https://github.com/laroping/smooth-desktop) de laroping, sob GPL-3.0. O código de WinRust mantém os avisos em licenses/winrust. A documentação da versão original está em README-UPSTREAM.md no repositório.

## Instalar e remover

Baixe Orla-Setup-1.0.0-x64.exe em https://github.com/designstudio/Orla/releases. A instalação fica em %LOCALAPPDATA%\Programs\Orla. O instalador encerra uma sessão do Orla ou Smooth Islands antes de substituir o executável. Configure **Geral → Iniciar com o Windows** na barra. A instalação preserva a entrada de inicialização do Smooth Islands e transfere o caminho para Orla.exe.

Para remover, abra Configurações do Windows → Aplicativos → Aplicativos instalados → Orla → Desinstalar. A barra original volta ao encerrar. As preferências ficam em %LOCALAPPDATA%\SmoothIslands por compatibilidade. A versão portátil usa a mesma pasta. Não execute as duas simultaneamente. Desative a inicialização automática antes de remover manualmente uma cópia portátil.

## Teste e recuperação

Execute Orla.exe --try para testar ao lado da barra do Windows. Use Orla.exe --quit para sair e Orla.exe --restore para recuperar a barra caso ela não retorne após encerrar. Não é necessário substituir o Explorer.

## Atualizar

Em **Sobre → Verificar agora**, o Orla consulta a última versão estável de designstudio/Orla. Uma versão mais nova é baixada e verificada antes de liberar **Instalar agora**. O aplicativo verifica a URL, o tamanho, o SHA-256 publicado pelo GitHub e a versão retornada pelo binário. O pacote 1.0.0 não possui assinatura Authenticode. A verificação depende da integridade da conta e do canal do GitHub. O instalador completo também pode ser executado por cima da instalação anterior.
