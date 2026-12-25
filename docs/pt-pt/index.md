---
title: ARGVUS TODO
description: Um gestor de tarefas local para o ambiente de trabalho Linux, numa janela ou no terminal.
---

# ARGVUS TODO

O ARGVUS TODO guarda os seus projetos, secções e tarefas no seu computador. Tem uma janela (GTK 4) e uma interface de terminal (Ratatui), e as duas mostram os mesmos dados. Nada é enviado para um servidor.

O ARGVUS TODO é um projeto independente. Funciona sem o ambiente de trabalho ARGVUS. Quando o pacote `argvus` está instalado, `argvus todo` também o executa.

```bash
argvus-todo                 # janela, ou a interface de terminal quando não há ecrã disponível
argvus-todo --gui           # janela
argvus-todo --tui           # interface de terminal
argvus-todo quick-add       # painel pequeno para adicionar uma tarefa
```

## Organização

O seu trabalho é organizado em três níveis:

- **Projeto**: o grupo maior, por exemplo "Casa" ou "Site".
- **Secção**: uma lista dentro de um projeto, por exemplo "Seguintes" ou "Em espera".
- **Tarefa**: um item com título (até 500 caracteres) e descrição opcional (até 10000 caracteres, com quebras de linha permitidas).

Os nomes de projetos e secções têm até 120 caracteres. Títulos e nomes são aparados, não podem ficar vazios e não podem conter caracteres de controlo. As descrições também são aparadas, e uma descrição vazia é removida.

## Concluir e eliminar

**Concluir** uma tarefa é reversível. Uma tarefa concluída passa para a área **Concluídas (n)** no fim da secção. Mantém a posição original, por isso, ao restaurá-la, volta ao lugar onde estava. Prima **Espaço** (ou use o menu da tarefa) para concluir ou restaurar. A área de concluídas pode ser expandida ou recolhida. As Definições escolhem se ela começa expandida.

**Eliminar** é permanente e separado de concluir. O ARGVUS TODO pede sempre confirmação e deixa **Cancelar** com o foco. Eliminar um projeto elimina também as suas secções e tarefas. Eliminar uma secção elimina também as suas tarefas. A confirmação mostra quantas secções e tarefas serão removidas.

## Pesquisar

Prima **/** na janela ou na interface de terminal para ir à barra de pesquisa acima das secções. Filtra as secções e as tarefas do projeto aberto à medida que escreve; outros projetos não são pesquisados.

- Maiúsculas, minúsculas e acentos não contam: `secao` encontra «Seção». Basta uma parte da palavra. Com várias palavras, todas têm de ser encontradas, em qualquer ordem, cada uma no nome da secção, no título da tarefa ou na descrição da tarefa.
- Uma secção encontrada pelo nome mostra todas as suas tarefas. Caso contrário, só as tarefas correspondentes aparecem sob a sua secção. Tarefas concluídas e tarefas de secções recolhidas também são encontradas; o estado de recolhido guardado não muda. Os contadores e o progresso continuam a mostrar os totais do projeto.
- **Enter** ou **Baixo** leva aos resultados, e **Esc** limpa a pesquisa. Premir **/** de novo seleciona o texto, pelo que escrever o substitui.
- Durante uma pesquisa, concluir, editar e eliminar funcionam normalmente; recolher secções e mover itens ficam desativados. Criar um projeto, uma secção ou uma tarefa termina a pesquisa. Mudar de projeto mantém o texto e pesquisa no novo projeto.
- A barra de pesquisa não é mostrada quando o projeto não tem secções.

## Janela

A janela abre em `1380 × 840`, o tamanho do Control Center do ARGVUS; no ARGVUS flutua, centrada no ecrã. A janela tem uma barra lateral com a lista **Projetos**, que mostra o número de tarefas pendentes de cada projeto, e as entradas **Novo projeto** (p), **Cópias de segurança e exportação** (b) e **Definições** (,). O quadro à direita começa com o nome e o resumo (tarefas pendentes, concluídas e total) do projeto selecionado. Cada secção mostra o seu nome com as contagens de pendentes e concluídas. O **+** no cabeçalho de uma secção adiciona-lhe uma tarefa (**n** faz o mesmo na secção atual). O lápis ao lado do **+** renomeia a secção (igual a **e** ou **F2**). O quadro mostra também as áreas de concluídas e **Adicionar secção**.

Clique em qualquer ponto do cabeçalho de uma secção, ou prima Enter no cabeçalho selecionado, para recolher ou expandir a secção. A seta no início do cabeçalho apenas mostra o estado: aponta para baixo quando a secção está expandida e para o lado quando está recolhida, e roda por um instante quando o estado muda. O menu de ações da secção continua a oferecer **Recolher secção** ou **Expandir secção**. Uma secção recolhida mostra apenas o cabeçalho; as suas tarefas, a linha **Adicionar tarefa** e a área de concluídas ficam ocultas. O botão **Recolher tudo** ou **Expandir tudo** no cabeçalho do projeto faz o mesmo com todas as secções do projeto (Shift+C): se alguma secção estiver expandida, todas são recolhidas; se todas estiverem recolhidas, todas são expandidas. O estado é guardado na base de dados, pelo que a interface de terminal e a janela mostram o mesmo estado.

Atalhos de teclado na janela, quando nenhum campo de texto tem o foco:

| Tecla | Ação |
|---|---|
| Esquerda / Direita | Alternar entre a barra lateral e o quadro |
| Cima / Baixo | Mover a seleção |
| / | Ir para a barra de pesquisa |
| Espaço | Concluir ou restaurar a tarefa selecionada |
| n | Nova tarefa (no quadro) ou novo projeto (na barra lateral) |
| s | Nova secção |
| p | Novo projeto |
| e, E ou F2 | Editar o item selecionado |
| d ou Delete | Eliminar o item selecionado (após confirmação) |
| Alt + Cima / Baixo | Mover o item selecionado para cima ou para baixo |
| b | Cópias de segurança e exportação |
| vírgula | Definições |
| c | Recolher ou expandir a secção da linha selecionada |
| Shift + C | Recolher ou expandir todas as secções do projeto (a tecla Shift é que decide, não o Caps Lock) |
| Esc | Primeiro limpa uma pesquisa ativa; senão, voltar, ou fechar a janela a partir da barra lateral |

No editor, Tab passa para o campo seguinte, **Ctrl+S** ou **Ctrl+Enter** guarda, e Esc cancela. **Ctrl+P** alterna entre os separadores **Escrever** e **Pré-visualização** da descrição de uma tarefa. Na página de cópias de segurança, **c** cria uma cópia e **x** exporta JSON.

O ARGVUS TODO verifica a base de dados a cada segundo. Quando uma tarefa é alterada na interface de terminal ou na linha de comandos, a janela atualiza-se sozinha.

Por baixo do título de cada tarefa, o quadro mostra a descrição formatada em Markdown, até quatro linhas; o texto completo fica na dica. A descrição tem dois separadores, **Escrever** e **Pré-visualização**, ao lado do rótulo Descrição; aparecem um de cada vez, em largura total. O editor abre em **Escrever**, que tem o campo de texto e, logo abaixo, uma linha com a sintaxe do Markdown. O separador **Pré-visualização** mostra o texto formatado. Suportados: títulos, **negrito**, *itálico*, ~~rasurado~~, `código em linha`, blocos de código, listas com marcadores, numeradas e encadeadas, listas de tarefas `[x]`, citações, linhas horizontais e ligações. Só as ligações `http`, `https` e `mailto` são clicáveis; o HTML em bruto aparece como texto. A descrição é guardada tal como a escreveu.

As teclas mortas e a tecla Compose criam letras acentuadas nos campos de texto da janela e na sobreposição de adição rápida (por exemplo, ´ seguido de a dá á), mesmo sem método de introdução. A interface de terminal também as aceita, mesmo quando aberta a partir do lançador (requer o pacote `argvus` atualizado).

## Adição rápida

`argvus-todo quick-add` abre um painel pequeno para adicionar uma tarefa. Escreva o título, escolha a secção na lista filtrável (apresentada como "Projeto › Secção") e prima Enter. O painel fecha depois de adicionar. Cima e Baixo escolhem uma secção, Tab passa para o campo seguinte, e Esc fecha o painel. A entrada do ambiente de trabalho tem também a ação **Adição rápida**. Num compositor Wayland com suporte a layer-shell aparece como sobreposição; caso contrário, é uma janela normal pequena.

## Interface de terminal

Inicie com `argvus-todo --tui`. O tamanho mínimo é 60 colunas por 18 linhas.

As secções mostram ▾ quando expandidas e ▸ quando recolhidas. `c` recolhe ou expande a secção da linha selecionada, `Shift+C` faz o mesmo com todas as secções do projeto, e Enter sobre o cabeçalho de uma secção também a recolhe ou expande; uma secção recolhida mostra apenas o cabeçalho. `e` ou F2 sobre o cabeçalho de uma secção muda-lhe o nome. O quadro mostra, em cada secção, a contagem de tarefas pendentes e concluídas e, abaixo do título de cada tarefa, a primeira linha da descrição, sem as marcas do Markdown. Fora do editor de tarefas, a interface de terminal não capta o rato: em todas as outras páginas o terminal mantém o seu próprio ponteiro, a seleção, a cópia e a colagem com o botão direito, e a interface não tem controlos com rato nelas.

`v` sobre uma tarefa abre a descrição formatada numa janela sobreposta só de leitura; uma tarefa sem descrição mostra o aviso "Esta tarefa não tem descrição.". Na janela, ↑↓ / j k, PgUp / PgDn e Home / End deslocam o texto, Enter abre o editor da tarefa, e Esc, q ou v fecham a janela.

Enter sobre uma tarefa abre o editor de tarefas, uma página com o campo Título e o campo Descrição. A descrição tem dois separadores, **Escrever** (o texto) e **Pré-visualização** (o Markdown formatado), e a linha com a sintaxe do Markdown aparece por baixo. `n` no quadro e a linha de adicionar tarefa abrem a mesma página vazia. Tab alterna entre título e descrição, Ctrl+P alterna entre Escrever e Pré-visualização, e na Pré-visualização ↑↓ / j k, PgUp / PgDn e Home / End deslocam o texto. Ctrl+S guarda, Enter no título também guarda, e Esc cancela. O título é obrigatório: guardar sem título mostra um erro e a página continua aberta.

O editor de tarefas ocupa toda a largura e os seus campos não têm bordas laterais, por isso uma seleção copia apenas o texto, sem bordas, margens ou espaços no fim. No editor de tarefas, arrastar com o botão esquerdo seleciona apenas dentro do título ou da descrição (Escrever ou Pré-visualização), nunca o resto da página, e os caracteres inicial e final entram na seleção. Ao largar o botão, a seleção é copiada uma vez e a linha de estado mostra "Copiado para a área de transferência"; um clique sozinho apenas coloca o teclado e o cursor ali e não copia nada. Em Escrever e no título, a seleção com rato é a mesma de Shift com as setas: escrever substitui-a, Backspace ou Delete remove-a, e Ctrl+C copia-a. Um parágrafo longo que se parte no ecrã é copiado sem quebras de linha extra. Na Pré-visualização, a seleção é copiada tal como aparece, uma linha por linha do ecrã e sem as marcas do Markdown. Manter o arrasto na primeira ou na última linha da descrição, ou fora da caixa, faz o texto avançar uma linha de cada vez e estende a seleção, até ao início ou ao fim do texto. A roda do rato desloca a descrição três linhas de cada vez e, durante um arrasto, também estende a seleção; o cursor fica onde estava, e a tecla seguinte traz a vista de volta até ele. O botão direito cola a área de transferência no campo em uso, como Ctrl+V. Manter Shift premido ao usar o rato devolve-o ao terminal: a seleção dele apanha linhas inteiras do ecrã (duplo clique seleciona uma palavra, e o botão do meio também funciona), e o texto copiado assim recebe uma quebra de linha no fim de cada linha; para copiar exatamente, selecione com Shift e as setas (ou Ctrl+A) e prima Ctrl+C. No campo Descrição (separador **Escrever**), ↑ e ↓ percorrem as linhas tal como aparecem no ecrã, incluindo as linhas de um parágrafo longo quebrado na largura da caixa, e mantêm a coluna; na primeira linha, ↑ vai para o início do texto, e na última, ↓ vai para o fim. Home e End vão para o início e o fim da linha, e **Ctrl+Home** e **Ctrl+End** para o início e o fim do texto. Shift com as setas, Home ou End seleciona texto no título e na descrição, e **Ctrl+A** seleciona o campo inteiro. Escrever ou colar substitui a seleção, e Backspace ou Delete remove-a. **Ctrl+Z** anula a última alteração no título ou na descrição, uma palavra ou uma sequência de eliminações de cada vez (até 100 passos por campo), e **Ctrl+Y** refaz. **Ctrl+C** copia a seleção, ou o campo inteiro quando nada está selecionado (na Pré-visualização, a descrição como foi escrita, com o Markdown), e a linha de estado mostra "Copiado para a área de transferência". **Ctrl+V** cola a área de transferência no título, na descrição e nas janelas de mudança de nome; no Wayland é lida com `wl-paste` (pacote `wl-clipboard`), e, se não puder ser lida, a linha de estado indica colar com **Ctrl+Shift+V**, a colagem do próprio terminal. No Wayland, a cópia usa `wl-copy` (mesmo pacote); caso contrário, a sequência de escape da área de transferência do terminal (OSC 52). No terminal do ARGVUS (kitty), o texto que o próprio terminal seleciona com o rato é copiado automaticamente, e **Ctrl+Shift+C** também copia.

| Tecla | Ação |
|---|---|
| Cima / Baixo, j / k | Mover a seleção |
| / | Ir para a barra de pesquisa |
| Home / End | Ir para a primeira ou a última linha |
| Tab, Esquerda / Direita | Alternar entre a lista de projetos e o quadro |
| Enter | Abrir um projeto; no cabeçalho de uma secção, recolhê-la ou expandi-la; numa tarefa, abrir o editor de tarefas |
| Espaço | Concluir ou repor a tarefa selecionada |
| n | Nova tarefa (no quadro) ou novo projeto (na lista de projetos) |
| s | Nova secção |
| p | Novo projeto |
| e ou F2 | Mudar o nome do projeto ou da secção |
| v | Ver a descrição formatada (janela: ↑↓ / j k deslocam, PgUp / PgDn, Home / End; Enter edita, Esc, q ou v fecham) |
| c | Recolher ou expandir a secção da linha selecionada |
| Shift+C | Recolher ou expandir todas as secções do projeto |
| d ou Delete | Eliminar o item selecionado (após confirmação) |
| K / J ou Alt + Cima / Baixo | Mover o item selecionado para cima ou para baixo |
| b | Cópias de segurança (c cria uma cópia, x exporta JSON) |
| Vírgula | Definições |
| ? | Ajuda |
| Esc | Primeiro limpa uma pesquisa ativa; senão, voltar, ou sair a partir da lista de projetos |
| q | Sair (Ctrl+C também sai) |

O Caps Lock não altera estas teclas em terminais que suportam o protocolo de teclado do kitty (o kitty suporta); a interface ativa esse protocolo enquanto nenhum campo de texto tiver o teclado. Noutros terminais, o Caps Lock envia letras maiúsculas, que atuam como Shift: com o Caps Lock ligado, `c` atua como `Shift+C`.

## Escolher a interface

`argvus-todo` sem parâmetros escolhe a interface por esta ordem:

1. O parâmetro `--gui` ou `--tui`.
2. Com o ARGVUS instalado, vale a escolha do Centro de Controle do ARGVUS (ver abaixo).
3. Sem o ARGVUS, a definição `interface` no `config.toml`.
4. A janela, quando há um ecrã disponível (`WAYLAND_DISPLAY` ou `DISPLAY`); caso contrário, a interface de terminal.

Com o ARGVUS instalado, vale a escolha do Centro de Controle do ARGVUS: Aparência → Estilo de Aplicação → Interfaces das aplicações → ARGVUS TODO (ou `argvus control-center appearance todo`). A definição **Interface aberta por predefinição** altera o mesmo valor e mostra «Partilhado com o Centro de Controle do ARGVUS». Se o ARGVUS recusar o valor, a aplicação mostra um erro e mantém a escolha anterior. No modo Janelas flutuantes do ARGVUS, abre-se a janela em vez da interface de terminal.

Quando a interface de terminal é iniciada fora de um terminal, por exemplo pelo menu de aplicações, o ARGVUS TODO abre uma janela de terminal para ela através de `argvus tui-terminal`. Isto requer o pacote `argvus`.

## Uma única instância

Cada janela e interface de terminal fica numa única cópia. Voltar a abri-la traz para a frente a que já está aberta, em vez de abrir outra.

- `argvus-todo --gui` traz para a frente a janela aberta; no Hyprland, muda também para o espaço de trabalho dessa janela.
- `argvus-todo --tui` executado dentro de um terminal corre nesse terminal e não é verificado. Iniciado fora de um terminal (por exemplo, pelo menu de aplicações), traz para a frente a janela de terminal já aberta, se existir; isto só funciona no Hyprland.
- Fora do Hyprland, o arranque da interface de terminal não é comparado com uma janela aberta. O ficheiro de bloqueio `argvus-todo-tui.lock` em `$XDG_RUNTIME_DIR` só impede dois arranques ao mesmo tempo.
- Sem opções, quando a janela é escolhida, o `argvus-todo` comporta-se como `--gui`: traz a janela aberta para a frente e, no Hyprland, muda para o workspace dela.
- A adição rápida (`argvus-todo quick-add`) é separada e não é afetada.

## Definições

Abra as Definições com a vírgula ou pela barra lateral. As definições só são guardadas no `config.toml` quando as guarda:

- **Interface**: `gui` ou `tui`, usada quando não é dado nenhum parâmetro.
- **Mostrar concluídas**: se as áreas de concluídas começam expandidas.

A página de definições também mostra a pasta de dados, com um botão para a abrir.

## Onde estão os seus dados

Tudo fica numa pasta:

```text
~/.config/argvus/todo/        (ou $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               definições, gravadas só quando as guarda
├── data/argvus-todo.db       os seus projetos, secções e tarefas
├── backups/sqlite/           cópias de segurança SQLite
├── backups/json/             exportações JSON feitas por omissão
└── exports/                  pasta sugerida para exportações
```

As pastas são legíveis apenas por si, e os ficheiros são privados ao seu utilizador. Os dados não guardam caminhos da sua máquina, por isso a pasta pode ser copiada tal como está.

## Cópias de segurança

As cópias são feitas na janela (**Cópias de segurança e exportação**, depois **Criar cópia de segurança**), na interface de terminal (**b**, depois **c**), ou pela linha de comandos:

```bash
argvus-todo backup                 # cria uma cópia agora
argvus-todo backups                # lista as cópias, da mais recente para a mais antiga
argvus-todo backups --json         # a mesma lista em JSON
argvus-todo verify FILE            # verifica uma cópia e conta o conteúdo
```

Uma cópia é um ficheiro SQLite completo, com um nome como `argvus-todo-2026-12-15_22-30-00.db`. É consistente mesmo enquanto a aplicação está em uso. As cópias nunca são apagadas automaticamente: remova os ficheiros antigos por si quando já não precisar deles.

### Restaurar

```bash
argvus-todo restore FILE
```

A restauração verifica primeiro o ficheiro. Depois guarda os dados atuais como uma cópia de segurança chamada `argvus-todo-before-restore-….db` em `backups/sqlite/`, atualiza as cópias antigas para o formato atual e substitui os dados. As janelas e as interfaces de terminal abertas mostram os dados restaurados. Sem `--yes`, o comando pede confirmação num terminal e não é executado sem um terminal.

A mesma restauração está disponível nas interfaces. Na janela, abra **Cópias de segurança e exportação** (`b`): a lista mostra todas as cópias, e ao escolher uma é pedida confirmação antes de a restaurar. **Restaurar a partir de um ficheiro…** abre um seletor de ficheiros. Na interface de terminal, prima `b`, escolha uma cópia com Enter, ou escolha **Restaurar a partir de um ficheiro…** para escrever um caminho. Na confirmação, o foco inicial está em **Cancelar**.

## Exportação e importação em JSON

A exportação grava todos os projetos, secções e tarefas, com a ordem, o estado de conclusão e as datas, num ficheiro JSON que pode ler sem o ARGVUS TODO:

```bash
argvus-todo export-json                 # em backups/json/
argvus-todo export-json ~/todo.json     # num caminho à sua escolha
```

Também pode escolher **Exportar JSON** na página de cópias de segurança da janela (x na interface de terminal).

```bash
argvus-todo import-json FILE            # pede confirmação
argvus-todo import-json FILE --yes      # importa sem perguntar
```

A importação **substitui todos os dados** pelo conteúdo do ficheiro. O ficheiro é verificado por completo primeiro; se for inválido, nada muda. Cada secção tem um campo `"collapsed"` (`true` ou `false`). A versão do formato mantém-se 1: um ficheiro sem o campo é importado com todas as secções expandidas, e as versões anteriores ignoram o campo. Quando é válido, os dados atuais são guardados primeiro como uma cópia de segurança chamada `argvus-todo-before-import-….db` em `backups/sqlite/`.

A janela e a interface de terminal também exportam e importam. Na página **Cópias de segurança e exportação**, **Exportar JSON** guarda o ficheiro na pasta predefinida, **Exportar JSON para…** pede um destino (um seletor de ficheiros na janela, um caminho na interface de terminal), e **Importar JSON…** substitui todos os dados pelo ficheiro escolhido após confirmação, com o foco inicial em **Cancelar**.

## Levar para outro computador

Copie a pasta `~/.config/argvus/todo/` para o mesmo sítio no outro computador, ou copie apenas `backups/json/` ou um ficheiro de exportação e use `import-json` lá. A cópia funciona noutra instalação Linux, e um repositório de dotfiles pode levá-la junto com o resto das suas configurações.

## Base de dados danificada

Se `data/argvus-todo.db` estiver danificada, ou não for uma base de dados do ARGVUS TODO, as interfaces mostram uma sugestão. Para recuperar, execute:

```bash
argvus-todo restore FILE
```

O ficheiro danificado não é apagado. É renomeado para `argvus-todo.db.damaged.<time>` ao lado da base de dados, e a cópia é restaurada numa nova base de dados.

## Referência da linha de comandos

| Comando | Finalidade |
|---|---|
| `argvus-todo` | Abre a interface escolhida pelo parâmetro ou pelas definições |
| `argvus-todo --gui`, `--tui` | Abre a janela ou a interface de terminal |
| `argvus-todo quick-add` | Abre o painel de adição rápida |
| `argvus-todo backup` | Cria uma cópia SQLite |
| `argvus-todo backups [--json]` | Lista as cópias |
| `argvus-todo verify FILE` | Verifica uma cópia SQLite |
| `argvus-todo restore FILE [--yes]` | Substitui os dados por uma cópia |
| `argvus-todo export-json [PATH]` | Exporta para JSON |
| `argvus-todo import-json FILE [--yes]` | Substitui os dados por uma exportação JSON |
| `argvus-todo --help`, `--version` | Ajuda e versão |

`argvus todo` executa os mesmos comandos quando o pacote `argvus` está instalado.
