# Orla para Windows 11

Documentação técnica da derivação de [Smooth Desktop](https://github.com/laroping/smooth-desktop) 1.0.5, revisão `e3cefb2`, branch `desktop/ilhas`. Alterações de 30/12/2026. O remoto `upstream` acompanha o projeto original. A cópia local inclui a licença GPL-3.0-only, as atribuições do Smooth de fursonek e colaboradores e as licenças dos componentes WinRust de Lemxy. Consulte também [README original](../README-UPSTREAM.md#licence-and-thanks), [LICENSE](../LICENSE) e [licenses](../licenses).

## Começar e sair

Abra **smooth-desktop.exe** sem argumentos. A ilha de aplicativos fica no centro e o relógio à direita. A barra do Windows fica oculta enquanto o app roda. Clique com o botão direito em uma área livre das ilhas e abra **Configurações → Barra**. Desative **Substituir a barra de tarefas** para exibir ambas. Escolha **Esquerda**, **Centro** ou **Direita** separadamente em **Aplicativos** e **Relógio e status**. Os controles aplicam as mudanças na hora e salvam a preferência. Abrir o executável outra vez também mostra as configurações. Para encerrar, use Sair ou execute smooth-desktop.exe --quit.

O perfil usa `%LOCALAPPDATA%\SmoothIslands\config.toml`. A variável opcional `SMOOTH_HOME` muda a pasta de dados e deve ser a mesma em todos os comandos da instância. Mantenha uma pasta distinta do Smooth original. A primeira execução grava os valores padrão. A opção de iniciar no login e a ativação permanente foram desabilitadas neste perfil.

## Comportamento

- **Iniciar** solicita Ctrl+Esc ao Windows. Os ícones, agrupamento, pins, cliques, miniaturas e menu de cada aplicativo continuam com o Smooth. Os pontos marcam janelas abertas. O marcador maior indica o app ativo. Os badges contam novas notificações do Windows desde o início da sessão do Smooth, com limite visual de 9+. O histórico inicial fica fora da contagem. Dar foco ao app zera o indicador local sem apagar as notificações do Windows. Enquanto o app está em primeiro plano, novas notificações dele não aumentam o indicador. A remoção pela central do Windows também atualiza a contagem. Se houver notificações, a barra confere a lista periodicamente mesmo sem mudanças registradas no arquivo. O Smooth não tem acesso ao estado interno de leitura de cada aplicativo.
- **Mídia** alterna reprodução e pausa quando existe uma sessão. O clique direito na cápsula não abre menus. Sem sessão, o clique abre o painel inicial. Passe o ponteiro sobre o player para revelar anterior, reproduzir ou pausar e próxima à esquerda. Com o player na primeira posição, os controles se expandem 96 unidades para a esquerda na tela apontada. O compositor mantém a borda direita fixa e o cálculo dos espaços dos apps ignora a expansão. Sem espaço ou com outro módulo à esquerda, os botões ocupam o espaço da música. Em modo compacto sem área para expansão, o clique simples continua alternando a reprodução. Botões sem suporte na sessão ficam esmaecidos. Com ocultação automática, a pausa mantém os controles até o ponteiro sair.
- **Ocultar o player quando nada estiver tocando** fica em Configurações → Barra → Ilhas, abaixo de Música. Com Música habilitada e essa opção ativa, o player aparece apenas durante reprodução informada pelo Windows. Pausar todas as sessões ou encerrar a última recolhe o player sem alterar a ordem. Novos perfis começam com essa opção desligada.
- **Bandeja** em teste envia Win+B, que direciona o foco à área de notificação do Windows. Use as setas e Enter para navegar. A seta não expande diretamente os ícones ocultos. O host próprio da bandeja só assume no modo de substituição temporária.
- **Rede e volume** abrem o painel rápido do Smooth com controles do sistema. O perfil deixa a tecla Windows, Win+E, o menu do desktop e o gerenciador de tarefas com o sistema.
- **Posição** O centro usa a largura total do monitor. O layout compacta a mídia e usa o menu de excesso quando necessário. Em larguras muito pequenas, prioriza a separação das ilhas. Se ambas tiverem o mesmo alinhamento, ficam agrupadas com espaço entre elas. Para mover a ilha, segure **Shift** antes de arrastar. O arrasto normal dos aplicativos continua disponível para reordená-los. O botão de redefinição de espaçamentos em Configurações → Barra também remove as margens personalizadas do monitor em uso. A posição do Iniciar é relativa aos apps.

## Recursos do Smooth

As opções ficam em **Configurações → Geral**. Os campos novos de [islands] começam ativos, inclusive nos perfis anteriores. Música, avisos, brilho e volume compartilham o tamanho de 168 × 40 unidades lógicas em monitores largos, 132 × 40 em telas intermediárias ou 36 × 40 no modo compacto. A troca de título e subtítulo adapta [Text states swap](https://transitions.dev/detail.html?t=text-states-swap) em Rust e Direct2D. Cada fase dura 150 ms com ease-in-out, deslocamento de 4 unidades e desfoque gaussiano de até 2. A preferência de movimento reduzido do Windows desativa o efeito.

- **Dynamic Island** (dynamic) usa a posição do player para mostrar o volume e o brilho por 1,5 s. Ao terminar, a cápsula recupera a música ou se recolhe. As teclas de volume e o aviso nativo continuam com o Windows.
- **Notificações** tem uma página própria nas Configurações. O modo padrão **Dynamic Island** mostra a mensagem mais recente na cápsula do player. A opção **Toast Smooth** exibe até três cartões de vidro no monitor principal, junto à ilha de status. Eles somem após 4, 6, 10 ou 20 segundos. Clique no cartão para abrir a notificação ou use o X para fechar apenas o cartão e manter a mensagem na central. O histórico inicial fica fora da pilha. **Toast Smooth + Dynamic Island** usa as duas formas. **Windows** desliga as apresentações do Smooth e mantém a central e os badges. Desativar a opção geral Notificações interrompe a leitura. Não perturbe silencia os avisos temporários do Smooth.
- **Ocultar banners do Windows** ajusta temporariamente ShowBanner no perfil do usuário para aplicativos com histórico, após a primeira leitura bem-sucedida e com a recuperação ativa. Preserva a central e os avisos do sistema. Aplicativos novos podem mostrar o primeiro banner. Ações rápidas do banner nativo ficam indisponíveis. Ao desligar a opção ou as notificações, escolher Windows, perder permissão ou sair, o Smooth restaura as escolhas salvas em native-banners.txt. O processo de recuperação e a próxima inicialização também tentam restaurar valores pendentes. O modo de teste não aplica a supressão.
- Jogos Unreal, Unity e SDL com moldura redimensionável fora da tela também ocultam a barra quando a área cliente coincide com o monitor inteiro.
- O campo [islands].notification_style aceita smooth, windows, island ou both. O perfil anterior com banners = false preserva a escolha de não exibir avisos no Smooth.
- **Privacidade** (privacy) mostra os indicadores de câmera e microfone em uso, conforme o Windows. Passe o mouse para conferir os programas e clique para abrir as permissões correspondentes. A opção controla a exibição e não altera permissões.
- **Alt+Tab** (switcher) usa o alternador original do Smooth. Mantenha Alt pressionado para ver as janelas e digite para filtrar. O modo --try deixa esse atalho com o Windows.
- **Calendário** (calendar) abre pelo relógio. Clique no mês para alternar a visualização semanal e mensal. Selecione um dia, digite um compromisso como “Reunião 15:00” e pressione Enter. Os eventos locais ficam em events.json. O painel original mostra até quatro itens e indica a quantidade adicional. Calendários externos usam endereços HTTPS de arquivos .ics e são somente leitura. A URL é salva no perfil e pode conter credenciais privadas. Com o calendário do Smooth ligado, o relógio e **Win+N** alternam as duas ilhas. A de cima mostra as notificações ainda disponíveis no Windows agrupadas por aplicativo. A de baixo mostra o calendário. Use a roda do mouse sobre cada painel para rolar e Tab para percorrer os controles. O botão de fechar uma notificação e **Limpar tudo** também solicitam a remoção no Windows. Desative Notificações em Geral para manter apenas a agenda. Clique com o botão direito no relógio para acessar a central do Windows. Desativar o calendário do Smooth devolve o clique simples e Win+N ao Windows. No modo de teste e durante jogos detectados, o atalho continua nativo.

## Ícones do sistema

Abra **Configurações → Ícones do sistema**. A página adapta as opções do [Taskbar tray system icon tweaks de m417z](https://windhawk.net/mods/taskbar-tray-system-icon-tweaks) ao renderizador nativo do Smooth. Não instala o mod, não altera o Explorer e não muda a bandeja do Windows quando ela está visível.

- Rede, volume, bandeja e relógio compartilham a configuração de **Barra → Ilhas**, incluindo a ordem salva. A lista de aplicativos da bandeja continua em **Barra → Ícones da bandeja → Escolher** no modo de substituição.
- A bateria só ocupa espaço quando o Windows informa sua presença. O modo monocromático elimina as cores de carga e economia. O idioma do teclado mostra a abreviação do idioma da janela em primeiro plano. Clique para abrir as configurações de idioma.
- O sino abre o painel duplo quando o calendário e as notificações estão ativos. O clique direito abre a central do Windows. **Só novas** segue os badges pendentes da sessão do Smooth e depende de Notificações em Geral. **Sempre** mantém o sino e exibe um ponto quando há pendências. **Nunca** oculta o sino.
- Mostrar área de trabalho adiciona uma faixa clicável na extremidade direita da ilha. Use o interruptor para ocultar ou exibir a faixa. Quando ativa, a opção Tamanho ajusta sua largura em unidades lógicas.
- A seta da bandeja aponta para baixo enquanto o painel rápido está aberto na tela atual. Os indicadores de câmera e microfone vêm logo depois da seta e podem ser ocultados separadamente. O de localização usa o registro de uso do Windows, sem obter coordenadas. Mostrar ou ocultar os indicadores não muda permissões. O Smooth não desenha ícones próprios do Recall ou do Studio Effects.
- As novas opções de bateria, idioma, sino, localização e área de trabalho começam desligadas. As escolhas anteriores de visibilidade são mantidas.

## Personalização

Em Configurações → Barra, ajuste módulos, ordem dos controles da direita, posição do Iniciar, tamanho dos ícones, monitores, ocultação e espaçamento vertical. Em Aparência, escolha tema, transparência e cor de destaque. Os demais campos estão no TOML. Edite as seções existentes sem duplicar cabeçalhos.

```toml
[islands]
apps_anchor = "center"
status_anchor = "right"
hide_windows = true
left = 12
right = 8
gap = 20
radius = 26
blur = 0
shadows = false
controls = ["media", "tray", "network", "volume", "clock"]
hidden_controls = []
auto_hide_media = false

[islands.monitors]
# Exemplo de nome de tela. Shift + arrastar grava o nome real automaticamente.
'\\.\DISPLAY1' = [12, 8]

[bar]
icon_size = 24.0
edge_gap = 3
start_on_left = true
magnify = false

[look]
theme = "auto"
glass = "live"
tint = 0.43
accent = ""
```

As medidas são unidades lógicas antes da escala do monitor. `gap` soma até 36 à largura do ícone, com passo mínimo de 38. A altura esquerda é 52 e a direita 48. O raio é limitado à metade da dimensão menor. `blur` entre 0 e 24 acrescenta desfoque gaussiano à composição do Windows. Zero mantém o vidro nativo. Sombras são opcionais. A transparência do Windows precisa estar ativa. O renderizador preserva as alternativas de papel de parede e cor sólida. A ordem completa fica em `controls`. Ocultar um módulo em Configurações → Barra altera apenas `hidden_controls`. O módulo volta à posição salva mesmo após reiniciar. Se um perfil antigo já tinha removido o player, ele volta ao início da lista ao ser reativado. Ao menos um componente permanece visível. Os ajustes por monitor nesta etapa são as duas margens. Os demais valores são globais.

## Arquitetura e plano incremental

1. **Base preservada.** Uma janela visual e uma janela de entrada por monitor, com recortes de clique e miniaturas do DWM. O loop orientado a eventos, Direct2D, DirectWrite, Windows Composition, Win32, motion, shapes e as integrações de janelas, áudio, rede e bandeja continuam na base. O observador confirma que acompanha o processo antes de a barra do Windows ser ocultada.
2. **Perfil.** `core/src/config.rs` concentra valores e a política dos módulos. `shell/src/main.rs` e `app.rs` isolam dados, aplicam a preferência de substituição, acompanham a área útil e evitam a atualização automática para a versão do upstream. O launcher próprio, pesquisa rápida, desktop, arquivos, gerenciador de tarefas, tarefas pessoais e captura própria ficam fora do fluxo padrão. Os crates files, tasks, common e picker continuam vinculados. O WebView2 já constava em files e não participa da barra. O launcher GPUI fica para uma etapa separada.
3. **Duas ilhas.** `shell/src/layout.rs` seleciona Apps e Status, mantendo o algoritmo original disponível no código. Pill permanece no modelo legado de configuração. Os painéis flutuam separadamente. `overlay.rs` e `surface.rs` alinham máscaras e vidro. `compose/src/glass.rs` permite blur adicional. `input.rs` grava margens por monitor.
4. **Conteúdo.** `shell/src/views/bar.rs`, `views/mod.rs`, `views/settings.rs`, `ui.rs`, `state.rs`, `acts.rs` e `platform/src/keys.rs` implementam os controles, desenho, invalidação por eventos, cache de badges e atalhos. `shell/src/render.rs` oferece duas cenas de demonstração.
5. **Validações adicionais.** Conferir configurações físicas com múltiplos monitores de DPI misto, reconexão, tela cheia, ocultação automática e reinício do Explorer.

## Segurança e recuperação

O parâmetro **--try** mantém a barra original visível durante essa sessão e oculta o interruptor de substituição sem mudar a preferência salva. O parâmetro **--replace** solicita a substituição explicitamente. Sem parâmetros, vale a opção hide_windows. Perfis antigos sem a opção usam o novo padrão, preservando a ordem dos controles. Feche a instância antes de trocar os parâmetros.

O observador separado confirma a inicialização e o app grava taskbar.txt antes de ocultar a barra. Se a confirmação falhar, o app inicia em modo de teste. Caso o observador reinicie o aplicativo após uma falha, ele usa --try. Em caso de problema, execute smooth-desktop.exe --quit e depois smooth-desktop.exe --restore com a mesma pasta de dados. Não exclua essa pasta com o app aberto.

## Compilar e conferir

Rust para Windows MSVC, ferramentas C++ do Visual Studio e Windows SDK. Comandos na raiz do repositório, em PowerShell.

```powershell
cargo build --locked --profile fast -p smooth-shell
cargo test --locked --profile fast -p smooth-core -p smooth-shell -p smooth-platform -p smooth-motion -p smooth-compose -p smooth-shapes
.\target\fast\smooth-desktop.exe --render islands-idle escuro.png
.\target\fast\smooth-desktop.exe --render islands claro.png light scale=1.5
.\target\fast\smooth-desktop.exe --try
```

**Resultados locais**

- Base e versão modificada compiladas no perfil fast, sem mudar o Cargo.lock. O compilador sinaliza código sem uso após a desativação do modo permanente. O executável local não tem assinatura digital.
- Na base, os 79 testes do shell passaram. A suíte completa do upstream encontrou seis alvos com falhas. Quatro testes de idioma do winrust-common esperavam inglês e receberam português. Os executáveis de teste de files e tasks retornaram 0xc0000139. Cópias temporárias com o manifesto original do Smooth aplicado via mt.exe passaram em 719 e 226 testes, respectivamente. Nenhum binário do sistema foi alterado. Esses problemas da suíte original ficaram fora da refatoração.
- Última execução conjunta com 314 testes aprovados e 4 ignorados nas seis crates nativas selecionadas. São 124 em core, 82 no shell, 87 em platform, 5 em compose, 7 em motion, 4 em shapes e 5 em tests/garbage.rs. Após corrigir o arrasto, os 83 testes do shell passaram, incluindo o caso de margens excessivas. Depois da correção dos badges, passaram 84 testes do shell e 87 de plataforma, com 4 ignorados. Os testes cobrem persistência e geometria com 90 apps, bordas superior e inferior, margens por tela e escalas de 100%, 125%, 150% e 200%.
- A primeira versão foi medida em modo de teste. Duas execuções breves em --try com o mesmo identificador da barra do Explorer visível nas amostras, saída 0 e sem arquivo de recuperação. Na segunda, depois de 20 segundos de aquecimento, a memória residente ao final foi 80,4 MiB, com queda de 5,2 MiB em 15,18 s. O contador do processo não avançou na resolução da medição nesse intervalo. A amostra inicial anterior consumiu 2,5 s de CPU em 6,08 s durante o aquecimento. Essas amostras curtas não medem consumo contínuo, GPU ou latência.
- Na versão com alinhamento, o teste de interface confirmou a restauração e nova ocultação pelo interruptor. O encerramento normal e o término forçado isolado restauraram a barra do Windows. Na sessão de 1920 pixels, a ilha de aplicativos ocupou 494 pixels a partir de x = 713, com centro em x = 960.
- Prévias do renderizador nativo com dados de demonstração, fundo sintético e horário da referência. O vidro ao vivo depende do compositor e do conteúdo real atrás da janela. As prévias não são capturas do desktop do usuário.

### Volume por aplicativo

Em **Configurações → Barra → Aplicativos**, ative **Volume por aplicativo**. A roda sobre um ícone altera as sessões do mesmo executável na saída padrão do mixer. Cada passo vale 10 pontos percentuais por padrão, com opções de 1, 2 e 5. Ao chegar a zero, o app fica sem som. Subir o volume reativa o som. Ctrl + clique alterna o mudo sem mudar o nível. É possível exigir Ctrl para a roda e atribuir o mudo ao botão do meio, que nesse caso assume o lugar de abrir ou fechar janelas.

O aviso sobre o ícone informa o nível ou a ausência de uma sessão. A barra de status continua controlando o volume geral. Aplicativos que reproduzem o áudio por outro executável podem não ser reconhecidos. O Smooth usa eventos de roda do Windows, sem captura direta de gestos do touchpad.

Referência de interação em [Taskbar Volume Control Per-App, de m417z](https://windhawk.net/mods/taskbar-volume-control-per-app). Implementação própria em Rust com o mixer existente. Para verificar uma sessão local silenciosa, execute `cargo run -p smooth-platform --example check_app_volume`.

### Clima e onda sonora

A cápsula mantém a largura de repouso ao mudar entre clima, música e avisos. Volume e brilho têm prioridade sobre notificações, que têm prioridade sobre música e clima. Após pausar pelo player aberto, os controles permanecem até o ponteiro sair. Com **Música** visível e **Dynamic Island** ligada, o clima aparece por padrão quando não há reprodução. Se preferir recolher a cápsula, desligue o clima e ative a ocultação do player.

Em **Configurações → Clima**, escolha uma cidade manualmente ou use **Detectar pelo IP**. A consulta pontual a ipwho.is usa a conexão atual e pode refletir a localização da operadora ou da VPN. O perfil guarda a cidade, região e coordenadas aproximadas, sem armazenar o IP. Para corrigir, remova a cidade e escolha outra. A variável de ambiente SMOOTH_DETECT_TOWN=1 solicita essa consulta na inicialização sem cidade salva, fora do modo de teste. Use apenas no processo que está iniciando, sem definir uma variável permanente. A abertura normal não consulta o IP.

O [Open-Meteo](https://open-meteo.com/) recebe as coordenadas para a previsão a cada 30 minutos. Uma falha mantém os últimos dados da sessão e agenda nova tentativa em um minuto. Clique no clima para ver sensação térmica, umidade, vento, previsão por horário e cinco dias. Em telas compactas, passe o ponteiro pelo ícone para ler as temperaturas.

A opção **Configurações → Barra → Onda sonora** usa as cinco bandas do compositor original. Em cápsulas de largura completa, as barras acompanham a saída de áudio durante a reprodução. A animação respeita a preferência por movimento reduzido. Nenhum arquivo de áudio é criado. Para conferir o desenho com dados fictícios, use --render com islands-wave, islands-weather, islands-climate ou weather.

Em **Configurações → Aparência → Rolar títulos longos**, o título da música em reprodução usa o espaço entre a capa e a onda sonora. Se ultrapassar esse espaço, aguarda três segundos e desliza em ciclo pelo compositor nativo. O artista, o clima e os avisos ficam fixos. A rolagem respeita a preferência de animações do Windows e aguarda o fim da troca de faixa.

## Personalização visual

Abra **Configurações → Ilhas**. A prévia fica acima dos controles e usa um fundo ilustrativo, com desfoque aproximado e conteúdo de exemplo. A barra real recebe os ajustes em tempo real e mostra o efeito do vidro sobre o papel de parede e as janelas. A transparência depende das preferências do Windows e do material selecionado em Aparência.

- **Vidro** ajusta opacidade, desfoque adicional, cantos independentes e intensidade da sombra.
- **Cores** permite escolher a tonalidade de cada ilha e da sombra. O pincel acompanha o tema.
- **Aplicativos** ajusta os indicadores de atividade, os badges, o espaçamento dos ícones e a velocidade dos títulos longos. Confira a velocidade com uma música em reprodução.
- **Posição** controla o alinhamento de cada ilha e as margens laterais. O afastamento vertical é global.
- **Perfis** aplica Smooth, Laguna, Grafite ou Aurora. Exporte o estilo atual em JSON antes de experimentar outros perfis se quiser recuperá-lo. O arquivo inclui o acabamento visual e os ajustes da aba Aplicativos. Posições, margens, aplicativos fixados, localização e notificações ficam fora dele.

Ative **Só neste monitor** na tela desejada para copiar o estilo global e personalizar essa tela. Ao desativar essa opção, o Smooth descarta os ajustes visuais, alinhamentos e margens locais e volta aos valores globais.

Para gerar imagens de demonstração com --render, use studio, studio-colours, studio-apps, studio-position ou studio-profiles.

## Iniciar com o Windows

Em **Configurações → Geral**, ative **Iniciar com o Windows** para abrir a barra ao entrar na sua conta. O controle fica oculto no modo de teste (--try). A opção começa desligada em uma instalação nova.

O Smooth registra o caminho do executável atual como **Smooth Islands** em HKCU\Software\Microsoft\Windows\CurrentVersion\Run. O Explorer continua iniciando normalmente. Para mudar a pasta do programa, desative a opção, mova o executável e ative a opção na nova cópia. Desative também antes de remover o programa.

## Cores e painéis

Em **Configurações → Aparência**, digite seis dígitos hexadecimais com ou sem #. A amostra ao lado do campo mostra a cor. Pressione Enter ou saia do campo para aplicar. O Smooth mantém o destaque anterior quando a entrada é inválida. No tema claro, o tom pode escurecer para preservar o contraste.

**Monocromático** substitui o destaque global por um tom neutro. Desligá-lo volta à cor do Windows. Escolher uma cor ou confirmar um novo HEX também sai do modo monocromático.

Em **Configurações rápidas**, Auto acompanha o modo escolhido. Neutro usa branco translúcido no tema escuro e cinza escuro translúcido no claro. Destaque usa a cor do tema e ajusta o contraste dos ícones. Para remover o azul apenas desse painel, escolha Neutro.

Calendário, central de notificações, banners, Alt+Tab, prévias de janelas e controles rápidos usam cantos de 24 unidades e seguem a tonalidade e opacidade da ilha de status do monitor. O zoom dos painéis flutuantes ficou mais discreto e continua respeitando a preferência de animações do Windows. Para conferir as telas de exemplo use --render islands-look ou --render quick-mono.

## Dynamic Island e reprodução

Clique na capa da sessão principal para abrir o player acima da ilha. O título na barra continua alternando entre reproduzir e pausar. No painel, clique na capa para abrir o app ou use os controles de faixa. Arraste a posição quando o player oferecer busca e duração. O seletor de fonte aparece com várias sessões. Na tela compacta o clique abre o painel. Para conferir o desenho use --render islands-player.

Com a previsão carregada, deixe o mouse sobre o clima para ver os detalhes. A janela acompanha o ponteiro sem precisar de clique e fecha ao sair. O clique continua disponível.

Em **Configurações → Geral → Prioridade**, Auto mostra primeiro volume, brilho e conexões, depois notificações. Notificações coloca os avisos de apps antes desses indicadores. Música mantém a sessão principal em reprodução visível durante esses eventos. Os indicadores expiram e o clima ocupa o espaço livre quando ativado. A central continua acessível por Win+N.

Volume e brilho aparecem por 1,5 segundo. Novas saídas de áudio e conexões Bluetooth informadas pelo Windows após a leitura inicial aparecem por 2,6 segundos. O Bluetooth é verificado após mudanças de hardware e na tela de dispositivos. A detecção depende da atualização da lista pelo Windows.

## Experiência desktop

Em **Configurações → Barra**, ative **Áreas de trabalho virtuais** para ver o índice da área junto ao Iniciar. Passe o mouse para ver a posição e o total. Clique para abrir a Visão de Tarefas (Win+Tab). A leitura acompanha a atualização da lista de janelas. Na ausência de identificadores do Explorer, a barra indica a primeira área.

**Prévias de janelas** oferece três tamanhos, com ajuste do número de colunas à largura da tela. **Atraso da prévia** controla a espera inicial de 200, 450 ou 800 ms. A troca entre prévias já abertas continua rápida.

**Launcher** aceita o caminho absoluto de um executável local confiável. Pressione Enter para confirmar. O clique no Iniciar chama esse executável sem argumentos. Para a integração futura, o launcher em Rust + GPUI pode encaminhar chamadas subsequentes à própria instância e alternar sua janela. Com o campo vazio ou falha ao iniciar o processo, o Smooth abre o Iniciar nativo. Para desfazer, apague o caminho e pressione Enter. A tecla Windows continua sob controle do sistema.

Arraste arquivos do Explorer sobre um ícone. Após 450 ms uma janela aberta do aplicativo vai para frente, permitindo arrastar até o documento. Soltar no próprio ícone usa o receptor OLE do executável quando ele aceita a operação de cópia. A compatibilidade varia conforme o aplicativo. Nenhum comando é montado com os nomes dos arquivos.
