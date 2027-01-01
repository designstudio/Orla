<p align="center"><img src="docs/orla/banner.png" width="100%" alt="Orla · Windows 11"></p>
<p align="center">
  <a href="https://github.com/designstudio/Orla/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/designstudio/Orla?style=flat-square&color=178577"></a>
  <a href="https://github.com/designstudio/Orla/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/designstudio/Orla/total?style=flat-square&color=166477"></a>
  <a href="https://github.com/designstudio/Orla/actions/workflows/ci.yml"><img alt="Windows CI" src="https://img.shields.io/github/actions/workflow/status/designstudio/Orla/ci.yml?branch=main&style=flat-square&label=Windows"></a>
  <a href="LICENSE"><img alt="GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-344c64?style=flat-square"></a>
</p>
<h1 align="center">Orla · Uma barra flutuante para Windows 11</h1>
<p align="center">
  <a href="https://github.com/designstudio/Orla/releases/latest"><b>Baixar para Windows x64</b></a> ·
  <a href="CHANGELOG.md">Novidades</a> ·
  <a href="ROADMAP.md">Próximos passos</a> ·
  <a href="https://github.com/designstudio/Orla/issues/new/choose">Enviar sugestão</a> ·
  <a href="README.md">English</a>
</p>

Uma ilha de vidro reúne os aplicativos. A outra reúne música, bandeja e relógio. Por padrão, os apps ficam no centro. Passe o mouse sobre uma música e os botões de reprodução aparecem à esquerda, sem deslocar os aplicativos.

> **Experimente ao lado da barra do Windows.** Baixe o arquivo portátil [Orla.exe](https://github.com/designstudio/Orla/releases/latest/download/Orla.exe) e execute `.\Orla.exe --try` no PowerShell. Ao abrir normalmente, o Orla oculta a barra do Windows até você sair. O Explorer continua em execução.

## Do seu jeito

Clique com o botão direito em um espaço livre da barra e abra **Configurações → Ilhas**. Arraste os controles para ver as mudanças na hora. Ative **Só neste monitor** para ajustar outra tela separadamente. Exporte seu estilo em JSON antes de experimentar os perfis.

| Cantos e sombras | Troca de perfis |
|:--:|:--:|
| ![Ajuste ao vivo dos cantos e da sombra](docs/orla/corners.gif) | ![Aurora, Grafite, Laguna e Smooth](docs/orla/profiles.gif) |

<details>
<summary>Ver as configurações completas nos temas claro e escuro</summary>

![Ajustes do vidro](docs/orla/studio.png)
![Cores das ilhas](docs/orla/studio-colours.png)

</details>

## Da música à previsão do tempo

Clique na capa para abrir o player. Arraste a barra de progresso para avançar quando o aplicativo permitir. Clique no título na barra para pausar. Quando a música parar, a previsão pode ocupar o mesmo espaço. Passe o mouse sobre o clima para ver as próximas horas.

<p align="center"><img src="docs/orla/player.gif" width="520" alt="Player expandido com progresso da música"></p>

| Controles de mídia | Clima em repouso |
|:--:|:--:|
| ![Anterior, pausar e próxima](docs/orla/islands-controls.png) | ![Clima atual, mínima e máxima](docs/orla/islands-weather.png) |

Em **Geral → Prioridade**, escolha o que aparece quando uma notificação chega durante a reprodução. O modo automático mostra volume, brilho e conexões por alguns instantes. Escolha Música para manter a faixa visível.

## Veja de perto

| Controles no tema claro | Monocromático no tema escuro |
|:--:|:--:|
| ![Controles claros](docs/orla/islands-quick.png) | ![Controles neutros](docs/orla/quick-mono.png) |

Use a roda do mouse sobre um app para ajustar o volume dele. Clique no relógio ou pressione **Win+N** para ver as notificações acima do calendário. Use **Alt+Tab** para trocar de janela. Em **Barra**, escolha o tamanho e o atraso das prévias ou ative o indicador de áreas de trabalho virtuais.

<details>
<summary>Histórico, previsão, alternador e prévias de janelas</summary>

<p align="center"><img src="docs/orla/islands-center.png" width="44%" alt="Central de notificações"> <img src="docs/orla/weather.png" width="48%" alt="Previsão"></p>

![Alt+Tab](docs/orla/switcher.png)
<p align="center"><img src="docs/orla/media-preview.png" alt="Prévia de mídia"></p>

</details>

_Os dois primeiros GIFs foram gravados nas configurações do Orla. O banner, os prints e os quadros do player usam o renderizador nativo com dados de demonstração. As miniaturas do Alt+Tab são ilustrativas para preservar a privacidade._

## Instalação e recuperação

1. Baixe o instalador x64 na [última versão](https://github.com/designstudio/Orla/releases/latest). A instalação é feita na sua conta do Windows. Os binários não têm assinatura digital. Compare o arquivo baixado com `SHA256SUMS.txt`.
2. Em **Geral → Iniciar com o Windows**, escolha se o Orla inicia com sua sessão. Use **Sobre → Verificar agora** para consultar novas versões no GitHub.
3. Use **Sobre → Sair** para trazer a barra do Windows de volta. Um processo separado monitora encerramentos inesperados. Se a barra continuar ausente, execute os comandos abaixo na pasta do Orla.exe.

```powershell
.\Orla.exe --quit
.\Orla.exe --restore
```

Desinstale em **Configurações do Windows → Aplicativos → Aplicativos instalados**. As preferências permanecem em `%LOCALAPPDATA%\SmoothIslands`.

## Desempenho e limites

Em um desktop 1080p com 16 processadores lógicos e RTX 5070, 30 amostras registraram médias de **0,19% de CPU** e **87,4 MiB** de memória residente, incluindo o processo de recuperação. A GPU atribuída ao processo principal ficou em **0,011%**. A medição foi curta e exclui o trabalho do compositor do Windows. [Relatório de testes](docs/ESTABILIDADE.md)

Soltar arquivos depende do suporte do aplicativo. Os badges refletem eventos do Windows e podem divergir das mensagens não lidas em cada app. Testamos escalas mistas em simulação. Ainda falta ampliar os testes com várias telas físicas e jogos em tela cheia.

## Privacidade

O clima é opcional. A busca de cidades e a previsão usam o Open-Meteo. A detecção por IP consulta o ipwho.is quando solicitada. O Orla salva cidade e coordenadas localmente. O acesso às notificações alimenta o histórico e os badges. Limpar notificações no Orla também as dispensa no Windows. Evite publicar endereços privados de calendário e arquivos de configuração.

## Compilar e contribuir

O Orla usa Rust, Win32, Windows Composition, Direct2D e DirectWrite. No Windows x64, instale Rust MSVC, Visual Studio C++ Build Tools e o Windows SDK.

```powershell
cargo build --locked --profile fast -p smooth-shell
.\target\fast\smooth-desktop.exe --try
```

[Contribuir](CONTRIBUTING.md) · [Distribuição e upstream](docs/RELEASING.md) · [Guia de recursos](docs/ILHAS.md) · [Relatar um problema](https://github.com/designstudio/Orla/issues/new/choose)

O Orla é uma derivação independente de [Smooth Desktop](https://github.com/laroping/smooth-desktop) 1.0.5. Agradecimentos a [fursonek](https://github.com/fursonek/smooth), laroping, Lemxy e aos colaboradores do Smooth e do WinRust. [GPL-3.0-only](LICENSE) · [WinRust](licenses/winrust) · [README original](README-UPSTREAM.md)
