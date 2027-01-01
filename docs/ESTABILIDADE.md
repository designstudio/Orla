# Estabilidade e desempenho do Smooth Islands

## Ambiente e método

Windows com 16 processadores lógicos, GeForce RTX 5070 e um monitor físico 1920 × 1080 a 96 DPI. Executável compilado com o perfil fast. As duas medições representam uso corrente do desktop. Não houve carga de jogo controlada ou ensaio prolongado de vazamentos.

Cada CSV contém 30 intervalos de aproximadamente um segundo. CPU é a variação do tempo de processador de ambos os processos dividida pelo tempo real e pelos 16 processadores lógicos. GPU é a soma das variações de RunningTime dos motores atribuídos ao processo principal, dividida pela variação de Timestamp_Sys100NS. Não inclui trabalho do compositor do Windows ou de outros processos. A soma pode diferir do motor mais ocupado exibido pelo Gerenciador de Tarefas. RAM é a soma dos conjuntos de trabalho em MiB e pode contar páginas compartilhadas duas vezes. Private mede memória privada comprometida. Watch mede RAM do processo de recuperação. Handles conta identificadores do processo principal.

## Falhas e recuperação

- Antes da correção, o Explorer foi reiniciado de verdade. O novo processo criou a barra em cerca de 0,8 s. Ela estava visível na checagem seguinte, quatro segundos depois, e voltou a ficar oculta ao verificar novamente.
- O Smooth e o Explorer possuem janelas Shell_TrayWnd. A validação identifica a janela do Explorer pelo processo proprietário. A primeira busca por classe encontrou a bandeja do Smooth e foi descartada.
- Em crates/shell/src/app.rs, TaskbarCreated agora inicia verificações a cada 250 ms durante 12 s, somente com substituição ativa. A opção de mostrar a barra cancela a rotina e o modo de teste não a inicia. A checagem apenas oculta janelas da barra visíveis. Não redefine o estado de auto-ocultação a cada passagem.
- Na versão atualizada, o teste enviou TaskbarCreated apenas ao Smooth e fez a barra nativa reaparecer 5,2 s depois. A barra foi observada visível e voltou a se ocultar em cerca de 31 ms. Esse intervalo inclui o tratamento normal de eventos. Uma segunda reinicialização integral do Explorer não foi realizada.
- Na saída normal a barra original ficou visível e o registro de recuperação foi removido. Ao encerrar abruptamente uma instância de teste do executável atualizado, o observador independente restaurou a barra e retirou o registro em cerca de 100 ms, com amostragem de 75 ms. O script reabriu o Smooth após o teste. Isso valida a restauração, sem testar o retorno automático em modo de teste após um panic de uma sessão com mais de 60 s.
- Se necessário, execute smooth-desktop.exe --restore para recuperar a barra nativa.

## Tela cheia e DPI

Os testes verificaram jogos com moldura, janelas maximizadas, sobreposições do Iniciar e identificação de tela cheia. A cobertura é calculada por monitor. A detecção de jogo também usa estado global para dispensar painéis e suspender atalhos. Esse comportamento ainda precisa de validação com jogo real e segunda tela física.

O novo teste mixed_dpi_monitors_keep_independent_margins_and_clearance em crates/shell/src/layout.rs usa quatro telas lógicas com margens distintas, incluindo uma tela vertical. A matriz de overflow cobre cinco larguras, quatro escalas e bordas superior e inferior. A renderização nativa de islands-wave gerou 438 × 128, 547 × 160, 657 × 192 e 876 × 256 px nas escalas de 100%, 125%, 150% e 200%. Nenhuma configuração de DPI do Windows foi alterada.

## Dependências

O perfil desktop_profile em crates/core/src/config.rs desativa os substitutos de arquivos, tarefas, desktop, busca e captura, além de listas pessoais, histórico de área de transferência e atualizações do upstream. O botão Iniciar mantém o encaminhamento opcional para o launcher. O calendário de Ilhas e as notificações ainda usam partes de views/home.rs.

O Cargo.toml de smooth-shell ainda declara rust-explorer e rtaskmgr-win32. parts.rs inicia os módulos opcionais, app.rs e acts.rs referenciam a captura de layout, e intercept.rs, instead.rs e autostart.rs usam rotinas de execução do gerenciador de tarefas. Remover as dependências diretamente quebraria esses caminhos. Recomenda-se separar as funções compartilhadas antes de tornar os módulos opcionais na compilação. Não houve exclusão de dependências.

Passaram 231 testes de smooth-core e smooth-shell e quatro testes direcionados de smooth-platform. Os testes de plataforma selecionados foram framed_game_needs_a_full_monitor_client, borderless_maximised_windows_are_not_full_screen, shell_overlay_identifies_windows_start_and_excludes_desktop_and_apps e strip_rect_and_work_area_check_top_and_bottom.

## Medições

| Série | CPU média / pico | GPU média / pico | RAM média / pico | Privada média |
|---|---|---|---|---|
| Inicial | 0,071% / 0,281% | 0,0043% / 0,062% | 99,6 / 99,7 MiB | 44,1 MiB |
| Final | 0,187% / 2,823% | 0,0111% / 0,094% | 87,4 / 90,3 MiB | 37,4 MiB |

O processo de recuperação ficou em 0,30 MiB na medição final. O Smooth havia sido reaberto entre as séries e a atividade do desktop não foi controlada. A diferença das médias não permite atribuir ganho ou regressão ao ajuste.
