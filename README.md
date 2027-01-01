# Orla

![Orla](distribution/orla.png)

Barra de tarefas flutuante para Windows 11 x64 em Rust, com Windows Composition, Direct2D, DirectWrite e Win32.

[Baixar a versão mais recente](https://github.com/designstudio/Orla/releases/latest) · [Instalação e recuperação](docs/ORLA.md) · [Personalização](docs/ILHAS.md)

O Orla agrupa aplicativos, mídia, previsão do tempo, notificações e controles em duas ilhas. A barra do Windows volta ao sair. Para experimentar com as duas barras visíveis, execute `Orla.exe --try`.

### Compilar

Em Windows x64 com Rust MSVC, Visual Studio Build Tools e Windows SDK, execute na raiz do repositório em PowerShell:

```powershell
cargo build --locked --profile fast -p smooth-shell
cargo test --locked --profile fast -p smooth-core -p smooth-shell -p smooth-compose
./distribution/package.ps1
```

A etapa de empacotamento usa Inno Setup 6 e gera Orla.exe e o instalador na pasta out. O nome interno do artefato Rust continua smooth-desktop.exe. VERSION identifica o Orla. A versão do workspace identifica a base original.

### Atualizações e upstream

O canal de distribuição é designstudio/Orla. Para uma release estável, use a tag vX.Y.Z correspondente a VERSION e anexe Orla.exe, instalador, código-fonte correspondente e SHA256SUMS.txt. O atualizador exige um asset Orla.exe com SHA-256 fornecido pelo GitHub. Não substitua assets já publicados.

O projeto deriva do Smooth Desktop 1.0.5 (e3cefb2), com correções de estabilidade do renderizador WARP e de arredondamento no blur trazidas de e2fbb72 e eb3809d. O arquivo distribution/upstream.lock registra a última revisão consultada, sem implicar integração de todas as alterações. A revisão efadc1f trouxe mudanças de layout, dispositivos e composição ainda pendentes de portabilidade para as ilhas.

Execute ./distribution/check-upstream.ps1 para consultar novidades sem modificar o código. Revise as diferenças numa branch separada, porte correções selecionadas, teste as ilhas e a recuperação e só então atualize o marcador. O script interrompe a análise automática se o histórico for reescrito.

### Créditos

Derivação independente de [laroping/smooth-desktop](https://github.com/laroping/smooth-desktop), sob [GPL-3.0](LICENSE). Atribuições e licenças do WinRust estão em [licenses/winrust](licenses/winrust). [Documentação do projeto original](README-UPSTREAM.md).
