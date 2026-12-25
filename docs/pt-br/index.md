---
title: ARGVUS TODO
description: Um gerenciador de tarefas local para o desktop Linux, em janela ou no terminal.
---

# ARGVUS TODO

O ARGVUS TODO guarda seus projetos, seções e tarefas no seu computador. Ele tem uma janela (GTK 4) e uma interface de terminal (Ratatui), e as duas mostram os mesmos dados. Nada é enviado para um servidor.

O ARGVUS TODO é um projeto independente. Ele funciona sem o desktop ARGVUS. Quando o pacote `argvus` está instalado, `argvus todo` também o executa.

```bash
argvus-todo                 # janela, ou a interface de terminal quando não há tela disponível
argvus-todo --gui           # janela
argvus-todo --tui           # interface de terminal
argvus-todo quick-add       # painel pequeno para adicionar uma tarefa
```

## Organização

Seu trabalho é organizado em três níveis:

- **Projeto**: o grupo maior, por exemplo "Casa" ou "Site".
- **Seção**: uma lista dentro de um projeto, por exemplo "Próximas" ou "Aguardando".
- **Tarefa**: um item com título (até 500 caracteres) e descrição opcional (até 10000 caracteres, quebras de linha permitidas).

Nomes de projetos e seções têm até 120 caracteres. Títulos e nomes são aparados, não podem ficar vazios e não podem conter caracteres de controle. As descrições também são aparadas, e uma descrição vazia é removida.

## Concluir e excluir

**Concluir** uma tarefa é reversível. Uma tarefa concluída vai para a área **Concluídas (n)** no fim da seção. Ela mantém a posição original, então ao restaurá-la ela volta ao lugar de antes. Pressione **Espaço** (ou use o menu da tarefa) para concluir ou restaurar. A área de concluídas pode ser expandida ou recolhida. As Configurações definem se ela começa expandida.

**Excluir** é permanente e separado de concluir. O ARGVUS TODO sempre pergunta antes e deixa **Cancelar** com o foco. Excluir um projeto também exclui suas seções e tarefas. Excluir uma seção também exclui suas tarefas. A confirmação mostra quantas seções e tarefas serão removidas.

## Pesquisar

Pressione **/** na janela ou na interface de terminal para ir à barra de pesquisa acima das seções. Ela filtra as seções e as tarefas do projeto aberto enquanto você digita; outros projetos não são pesquisados.

- Maiúsculas, minúsculas e acentos não importam: `secao` encontra «Seção». Basta uma parte da palavra. Com várias palavras, todas devem ser encontradas, em qualquer ordem, cada uma no nome da seção, no título da tarefa ou na descrição da tarefa.
- Uma seção encontrada pelo nome mostra todas as suas tarefas. Caso contrário, só as tarefas correspondentes aparecem sob a sua seção. Tarefas concluídas e tarefas de seções recolhidas também são encontradas; o estado de recolhido salvo não muda. Os contadores e o progresso continuam mostrando os totais do projeto.
- **Enter** ou **Baixo** leva aos resultados, e **Esc** limpa a pesquisa. Pressionar **/** de novo seleciona o texto, então digitar o substitui.
- Durante uma pesquisa, concluir, editar e excluir funcionam normalmente; recolher seções e mover itens ficam desativados. Criar um projeto, uma seção ou uma tarefa encerra a pesquisa. Trocar de projeto mantém o texto e pesquisa no novo projeto.
- A barra de pesquisa não aparece quando o projeto não tem seções.

## Janela

A janela abre em `1380 × 840`, o tamanho da Central de Controle do ARGVUS; no ARGVUS ela flutua, centralizada na tela. A janela tem uma barra lateral com a lista **Projetos**, que mostra o número de tarefas pendentes de cada projeto, e as entradas **Novo projeto** (p), **Backups e exportação** (b) e **Configurações** (,). O quadro à direita começa com o nome e o resumo (tarefas pendentes, concluídas e total) do projeto selecionado. Cada seção mostra o seu nome com as contagens de pendentes e concluídas. O **+** no cabeçalho de uma seção adiciona uma tarefa a ela (**n** faz o mesmo na seção atual). O lápis ao lado do **+** renomeia a seção (igual a **e** ou **F2**). O quadro também mostra as áreas de concluídas e **Adicionar seção**.

Clique em qualquer ponto do cabeçalho de uma seção, ou pressione Enter no cabeçalho selecionado, para recolher ou expandir a seção. A seta no início do cabeçalho apenas mostra o estado: aponta para baixo quando a seção está expandida e para o lado quando está recolhida, e gira por um instante quando o estado muda. O menu de ações da seção continua oferecendo **Recolher seção** ou **Expandir seção**. Uma seção recolhida mostra apenas o cabeçalho; as suas tarefas, a linha **Adicionar tarefa** e a área de concluídas ficam ocultas. O botão **Recolher tudo** ou **Expandir tudo** no cabeçalho do projeto faz o mesmo com todas as seções do projeto (Shift+C): se alguma seção estiver expandida, todas são recolhidas; se todas estiverem recolhidas, todas são expandidas. O estado é salvo no banco de dados, por isso a interface de terminal e a janela mostram o mesmo estado.

Atalhos de teclado na janela, quando nenhum campo de texto tem o foco:

| Tecla | Ação |
|---|---|
| Esquerda / Direita | Alternar entre a barra lateral e o quadro |
| Cima / Baixo | Mover a seleção |
| / | Ir à barra de pesquisa |
| Espaço | Concluir ou restaurar a tarefa selecionada |
| n | Nova tarefa (no quadro) ou novo projeto (na barra lateral) |
| s | Nova seção |
| p | Novo projeto |
| e, E ou F2 | Editar o item selecionado |
| d ou Delete | Excluir o item selecionado (após confirmação) |
| Alt + Cima / Baixo | Mover o item selecionado para cima ou para baixo |
| b | Backups e exportação |
| vírgula | Configurações |
| c | Recolher ou expandir a seção da linha selecionada |
| Shift + C | Recolher ou expandir todas as seções do projeto (a tecla Shift decide, não o Caps Lock) |
| Esc | Primeiro limpa uma pesquisa ativa; senão, voltar, ou fechar a janela a partir da barra lateral |

No editor, Tab passa para o próximo campo, **Ctrl+S** ou **Ctrl+Enter** salva, e Esc cancela. **Ctrl+P** alterna entre as abas **Escrever** e **Prévia** da descrição de uma tarefa. Na página de backups, **c** cria um backup e **x** exporta JSON.

O ARGVUS TODO verifica o banco de dados a cada segundo. Quando uma tarefa muda na interface de terminal ou na linha de comando, a janela se atualiza sozinha.

Sob o título de cada tarefa, o quadro mostra a descrição formatada em Markdown, em até quatro linhas; o texto completo fica na dica de ferramenta. A descrição tem duas abas, **Escrever** e **Prévia**, ao lado do rótulo Descrição; elas aparecem uma de cada vez, em largura total. O editor abre em **Escrever**, que tem o campo de texto e, logo abaixo, uma linha com a sintaxe do Markdown. A aba **Prévia** mostra o texto formatado. Suportados: títulos, **negrito**, *itálico*, ~~tachado~~, `código em linha`, blocos de código, listas com marcadores, numeradas e aninhadas, listas de tarefas `[x]`, citações, linhas horizontais e links. Só links `http`, `https` e `mailto` são clicáveis; HTML bruto aparece como texto. A descrição é salva exatamente como você digitou.

Teclas mortas e a tecla Compose criam letras acentuadas nos campos de texto da janela e na sobreposição de adição rápida (por exemplo, ´ seguido de a resulta em á), mesmo sem um método de entrada. A interface de terminal também aceita essas teclas, inclusive quando aberta pelo lançador (requer o pacote `argvus` atualizado).

## Adição rápida

`argvus-todo quick-add` abre um painel pequeno para adicionar uma tarefa. Digite o título, escolha a seção na lista filtrável (mostrada como "Projeto › Seção") e pressione Enter. O painel fecha depois de adicionar. Cima e Baixo escolhem uma seção, Tab passa para o próximo campo, e Esc fecha o painel. A entrada do desktop também tem a ação **Adição rápida**. Em um compositor Wayland com suporte a layer-shell ela aparece como sobreposição; caso contrário, é uma janela normal pequena.

## Interface de terminal

Inicie com `argvus-todo --tui`. O tamanho mínimo é 60 colunas por 18 linhas.

As seções mostram ▾ quando expandidas e ▸ quando recolhidas. `c` recolhe ou expande a seção da linha selecionada, `Shift+C` faz o mesmo com todas as seções do projeto, e Enter sobre o cabeçalho de uma seção também a recolhe ou expande; uma seção recolhida mostra apenas o cabeçalho. `e` ou F2 sobre o cabeçalho de uma seção a renomeia. O quadro mostra, em cada seção, a contagem de tarefas pendentes e concluídas, e, abaixo do título de cada tarefa, a primeira linha da descrição, sem as marcações do Markdown. Fora do editor de tarefas, a interface de terminal não captura o mouse: em todas as outras páginas o terminal mantém o próprio ponteiro, a seleção, a cópia e a colagem com o botão direito, e a interface não tem controles com mouse nelas.

`v` sobre uma tarefa abre a descrição formatada dela em um pop-up somente leitura; uma tarefa sem descrição mostra o aviso "Esta tarefa não tem descrição.". No pop-up, ↑↓ / j k, PgUp / PgDn e Home / End rolam o texto, Enter abre o editor da tarefa, e Esc, q ou v fecham o pop-up.

Enter sobre uma tarefa abre o editor de tarefas, uma página com o campo Título e o campo Descrição. A descrição tem duas abas, **Escrever** (o texto) e **Prévia** (o Markdown formatado), e a linha com a sintaxe do Markdown aparece abaixo delas. `n` no quadro e a linha de adicionar tarefa abrem a mesma página vazia. Tab alterna entre título e descrição, Ctrl+P alterna entre Escrever e Prévia, e na Prévia ↑↓ / j k, PgUp / PgDn e Home / End rolam. Ctrl+S salva, Enter no título também salva, e Esc cancela. O título é obrigatório: salvar sem título mostra um erro e a página continua aberta.

O editor de tarefas ocupa toda a largura e seus campos não têm bordas laterais, então uma seleção copia apenas o texto, sem bordas, margens ou espaços no fim. No editor de tarefas, arrastar com o botão esquerdo seleciona apenas dentro do título ou da descrição (Escrever ou Prévia), nunca o resto da página, e os caracteres inicial e final entram na seleção. Ao soltar o botão, a seleção é copiada uma vez e a linha de status mostra "Copiado para a área de transferência"; um clique sozinho apenas coloca o teclado e o cursor ali e não copia nada. Em Escrever e no título, a seleção com mouse é a mesma de Shift com as setas: digitar a substitui, Backspace ou Delete a remove, e Ctrl+C a copia. Um parágrafo longo que se quebra na tela é copiado sem quebras de linha extras. Na Prévia, a seleção é copiada como aparece, uma linha por linha da tela e sem as marcações do Markdown. Manter o arrasto na primeira ou na última linha da descrição, ou fora da caixa, rola o texto uma linha por vez e estende a seleção, até o início ou o fim do texto. A roda do mouse rola a descrição três linhas por vez e, durante um arrasto, também estende a seleção; o cursor continua onde estava, e a próxima tecla traz a visualização de volta até ele. O botão direito cola a área de transferência no campo em uso, como Ctrl+V. Manter Shift pressionado enquanto usa o mouse devolve o mouse ao terminal: a seleção dele pega linhas inteiras da tela (duplo clique seleciona uma palavra, e o botão do meio também funciona), e o texto copiado assim recebe uma quebra de linha no fim de cada linha quebrada; para copiar exatamente, selecione com Shift e as setas (ou Ctrl+A) e pressione Ctrl+C. No campo Descrição (aba **Escrever**), ↑ e ↓ passam pelas linhas como aparecem na tela, inclusive pelas linhas de um parágrafo longo quebrado na largura da caixa, e mantêm a coluna; na primeira linha, ↑ vai para o início do texto, e na última, ↓ vai para o fim. Home e End vão para o início e o fim da linha, e **Ctrl+Home** e **Ctrl+End** para o início e o fim do texto. Shift com as setas, Home ou End seleciona texto no título e na descrição, e **Ctrl+A** seleciona o campo inteiro. Digitar ou colar substitui a seleção, e Backspace ou Delete a remove. **Ctrl+Z** desfaz a última alteração no título ou na descrição, uma palavra ou uma sequência de apagamentos por vez (até 100 passos por campo), e **Ctrl+Y** refaz. **Ctrl+C** copia a seleção, ou o campo inteiro quando nada está selecionado (na Prévia, a descrição como foi escrita, com o Markdown), e a linha de status mostra "Copiado para a área de transferência". **Ctrl+V** cola a área de transferência no título, na descrição e nos pop-ups de renomear; no Wayland ela é lida com `wl-paste` (pacote `wl-clipboard`), e, se não puder ser lida, a linha de status indica colar com **Ctrl+Shift+V**, a colagem do próprio terminal. No Wayland, a cópia usa `wl-copy` (mesmo pacote); caso contrário, a sequência de escape da área de transferência do terminal (OSC 52). No terminal do ARGVUS (kitty), o texto que o próprio terminal seleciona com o mouse é copiado automaticamente, e **Ctrl+Shift+C** também copia.

| Tecla | Ação |
|---|---|
| Cima / Baixo, j / k | Mover a seleção |
| / | Ir à barra de pesquisa |
| Home / End | Ir para a primeira ou a última linha |
| Tab, Esquerda / Direita | Alternar entre a lista de projetos e o quadro |
| Enter | Abrir um projeto; no cabeçalho de uma seção, recolhê-la ou expandi-la; em uma tarefa, abrir o editor de tarefas |
| Espaço | Concluir ou restaurar a tarefa selecionada |
| n | Nova tarefa (no quadro) ou novo projeto (na lista de projetos) |
| s | Nova seção |
| p | Novo projeto |
| e ou F2 | Renomear o projeto ou a seção |
| v | Ver a descrição formatada (pop-up: ↑↓ / j k rolam, PgUp / PgDn, Home / End; Enter edita, Esc, q ou v fecham) |
| c | Recolher ou expandir a seção da linha selecionada |
| Shift+C | Recolher ou expandir todas as seções do projeto |
| d ou Delete | Excluir o item selecionado (após confirmação) |
| K / J ou Alt + Cima / Baixo | Mover o item selecionado para cima ou para baixo |
| b | Backups (c cria um backup, x exporta JSON) |
| Vírgula | Configurações |
| ? | Ajuda |
| Esc | Primeiro limpa uma pesquisa ativa; senão, voltar, ou sair pela lista de projetos |
| q | Sair (Ctrl+C também sai) |

O Caps Lock não altera essas teclas em terminais que suportam o protocolo de teclado do kitty (o kitty suporta); a interface ativa esse protocolo enquanto nenhum campo de texto tiver o teclado. Em outros terminais, o Caps Lock envia letras maiúsculas, que agem como Shift: com o Caps Lock ligado, `c` age como `Shift+C`.

## Escolher a interface

`argvus-todo` sem um parâmetro escolhe a interface nesta ordem:

1. O parâmetro `--gui` ou `--tui`.
2. Com o ARGVUS instalado, vale a escolha da Central de Controle do ARGVUS (veja abaixo).
3. Sem o ARGVUS, a configuração `interface` no `config.toml`.
4. A janela, quando há uma tela disponível (`WAYLAND_DISPLAY` ou `DISPLAY`); caso contrário, a interface de terminal.

Com o ARGVUS instalado, vale a escolha da Central de Controle do ARGVUS: Aparência → Estilo dos aplicativos → Interfaces dos aplicativos → ARGVUS TODO (ou `argvus control-center appearance todo`). A configuração **Interface aberta por padrão** altera o mesmo valor e mostra «Compartilhado com a Central de Controle do ARGVUS». Se o ARGVUS recusar o valor, o app mostra um erro e mantém a escolha anterior. A interface escolhida é usada nos dois modos de janela do ARGVUS.

Quando a interface de terminal é iniciada fora de um terminal, por exemplo pelo menu de aplicativos, o ARGVUS TODO abre uma janela de terminal para ela por meio de `argvus tui-terminal`. Isso precisa do pacote `argvus`.

## Uma única instância

Cada janela e interface de terminal fica em uma única cópia. Abri-la de novo traz para frente a que já está aberta, em vez de abrir outra.

- `argvus-todo --gui` traz para frente a janela aberta; no Hyprland, também muda para a área de trabalho dessa janela.
- `argvus-todo --tui` executado dentro de um terminal roda nesse terminal e não é verificado. Iniciado fora de um terminal (por exemplo, pelo menu de aplicativos), traz para frente a janela de terminal já aberta, se houver; isso só funciona no Hyprland.
- Fora do Hyprland, o início da interface de terminal não é comparado com uma janela aberta. O arquivo de trava `argvus-todo-tui.lock` em `$XDG_RUNTIME_DIR` só impede duas inicializações ao mesmo tempo.
- Sem opção, quando a janela é escolhida, o `argvus-todo` se comporta como `--gui`: traz a janela aberta para a frente e, no Hyprland, troca para o workspace dela.
- A adição rápida (`argvus-todo quick-add`) é separada e não é afetada.

## Configurações

Abra as Configurações com a vírgula ou pela barra lateral. As configurações são salvas no `config.toml` somente quando você as salva:

- **Interface**: `gui` ou `tui`, usada quando nenhum parâmetro é dado.
- **Mostrar concluídas**: se as áreas de concluídas começam expandidas.

A página de configurações também mostra a pasta de dados, com um botão para abri-la.

## Onde ficam seus dados

Tudo fica em uma pasta:

```text
~/.config/argvus/todo/        (ou $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               configurações, gravadas somente quando você as salva
├── data/argvus-todo.db       seus projetos, seções e tarefas
├── backups/sqlite/           backups SQLite
├── backups/json/             exportações JSON feitas por padrão
└── exports/                  pasta sugerida para exportações
```

As pastas são legíveis somente por você, e os arquivos são privados ao seu usuário. Os dados não guardam caminhos da sua máquina, então a pasta pode ser copiada como está.

## Backups

Os backups são feitos na janela (**Backups e exportação**, depois **Criar backup**), na interface de terminal (**b**, depois **c**), ou pela linha de comando:

```bash
argvus-todo backup                 # cria um backup agora
argvus-todo backups                # lista os backups, do mais novo para o mais antigo
argvus-todo backups --json         # a mesma lista em JSON
argvus-todo verify FILE            # verifica um backup e conta o conteúdo
```

Um backup é um arquivo SQLite completo, com nome como `argvus-todo-2026-12-15_22-30-00.db`. Ele é consistente mesmo enquanto o aplicativo está em uso. Os backups nunca são apagados automaticamente: remova os arquivos antigos por conta própria quando não precisar mais deles.

### Restaurar

```bash
argvus-todo restore FILE
```

A restauração verifica o arquivo primeiro. Em seguida salva os dados atuais como um backup de segurança chamado `argvus-todo-before-restore-….db` em `backups/sqlite/`, atualiza backups antigos para o formato atual e substitui os dados. As janelas e interfaces de terminal abertas mostram os dados restaurados. Sem `--yes`, o comando pede confirmação em um terminal e não é executado sem um terminal.

A mesma restauração está disponível nas interfaces. Na janela, abra **Backups e exportação** (`b`): a lista mostra todos os backups, e ao selecionar um a restauração pede confirmação antes de acontecer. **Restaurar de um arquivo…** abre um seletor de arquivos. Na interface de terminal, pressione `b`, selecione um backup com Enter, ou escolha **Restaurar de um arquivo…** para digitar um caminho. A confirmação tem **Cancelar** com o foco primeiro.

## Exportação e importação em JSON

A exportação grava todos os projetos, seções e tarefas, com a ordem, o estado de conclusão e as datas, em um arquivo JSON que você pode ler sem o ARGVUS TODO:

```bash
argvus-todo export-json                 # em backups/json/
argvus-todo export-json ~/todo.json     # em um caminho escolhido por você
```

Você também pode escolher **Exportar JSON** na página de backups da janela (x na interface de terminal).

```bash
argvus-todo import-json FILE            # pede confirmação
argvus-todo import-json FILE --yes      # importa sem perguntar
```

A importação **substitui todos os dados** pelo conteúdo do arquivo. O arquivo é verificado por completo antes; se for inválido, nada muda. Cada seção tem um campo `"collapsed"` (`true` ou `false`). A versão do formato continua 1: um arquivo sem o campo é importado com todas as seções expandidas, e versões anteriores ignoram o campo. Quando ele é válido, os dados atuais são salvos primeiro como um backup de segurança chamado `argvus-todo-before-import-….db` em `backups/sqlite/`.

A janela e a interface de terminal também exportam e importam. Na página **Backups e exportação**, **Exportar JSON** salva o arquivo na pasta padrão, **Exportar JSON para…** pede um destino (um seletor de arquivos na janela, um caminho na interface de terminal), e **Importar JSON…** substitui todos os dados pelo arquivo escolhido após uma confirmação, com **Cancelar** com o foco primeiro.

## Levar para outro computador

Copie a pasta `~/.config/argvus/todo/` para o mesmo lugar no outro computador, ou copie apenas `backups/json/` ou um arquivo de exportação e use `import-json` lá. A cópia funciona em outra instalação Linux, e um repositório de dotfiles pode levá-la junto com o resto das suas configurações.

## Banco de dados danificado

Se `data/argvus-todo.db` estiver danificado, ou não for um banco de dados do ARGVUS TODO, as interfaces mostram uma dica. Para recuperar, execute:

```bash
argvus-todo restore FILE
```

O arquivo danificado não é apagado. Ele é renomeado para `argvus-todo.db.damaged.<time>` ao lado do banco de dados, e o backup é restaurado em um novo banco de dados.

## Referência da linha de comando

| Comando | Finalidade |
|---|---|
| `argvus-todo` | Abre a interface escolhida pelo parâmetro ou pelas configurações |
| `argvus-todo --gui`, `--tui` | Abre a janela ou a interface de terminal |
| `argvus-todo quick-add` | Abre o painel de adição rápida |
| `argvus-todo backup` | Cria um backup SQLite |
| `argvus-todo backups [--json]` | Lista os backups |
| `argvus-todo verify FILE` | Verifica um backup SQLite |
| `argvus-todo restore FILE [--yes]` | Substitui os dados por um backup |
| `argvus-todo export-json [PATH]` | Exporta em JSON |
| `argvus-todo import-json FILE [--yes]` | Substitui os dados por uma exportação JSON |
| `argvus-todo --help`, `--version` | Ajuda e versão |

`argvus todo` executa os mesmos comandos quando o pacote `argvus` está instalado.
