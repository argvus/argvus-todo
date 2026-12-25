---
title: ARGVUS TODO
description: Un gestore di attività locale per il desktop Linux, in una finestra o nel terminale.
---

# ARGVUS TODO

ARGVUS TODO conserva progetti, sezioni e attività sul tuo computer. Ha una finestra (GTK 4) e un'interfaccia da terminale (Ratatui), e mostrano gli stessi dati. Nulla viene inviato a un server.

ARGVUS TODO è un progetto indipendente. Funziona senza il desktop ARGVUS. Quando il pacchetto `argvus` è installato, `argvus todo` lo avvia anch'esso.

```bash
argvus-todo                 # finestra, oppure l'interfaccia da terminale quando non c'è uno schermo
argvus-todo --gui           # finestra
argvus-todo --tui           # interfaccia da terminale
argvus-todo quick-add       # piccola sovrapposizione per aggiungere un'attività
```

## Organizzazione

Il tuo lavoro è organizzato su tre livelli:

- **Progetto**: il gruppo più ampio, per esempio "Casa" o "Sito".
- **Sezione**: un elenco all'interno di un progetto, per esempio "Prossimi" o "In attesa".
- **Attività**: una voce con titolo (fino a 500 caratteri) e descrizione facoltativa (fino a 10000 caratteri, con interruzioni di riga consentite).

I nomi di progetti e sezioni sono lunghi fino a 120 caratteri. Titoli e nomi vengono ripuliti dagli spazi ai bordi, non possono essere vuoti e non possono contenere caratteri di controllo. Anche le descrizioni vengono ripulite, e una descrizione vuota viene rimossa.

## Completare ed eliminare

**Completare** un'attività è reversibile. Un'attività completata passa all'area **Completate (n)** in fondo alla sua sezione. Mantiene la posizione originale, quindi ripristinarla la rimette al suo posto. Premi **Spazio** (o usa il menu dell'attività) per completarla o ripristinarla. L'area delle completate può essere espansa o compressa. Le Impostazioni decidono se parte espansa.

**Eliminare** è permanente ed è separato dal completare. ARGVUS TODO chiede sempre conferma e mette il fuoco su **Annulla**. Eliminare un progetto elimina anche le sue sezioni e attività. Eliminare una sezione elimina anche le sue attività. La conferma mostra quante sezioni e attività verranno rimosse.

## Ricerca

Premi **/** nella finestra o nell'interfaccia da terminale per andare alla barra di ricerca sopra le sezioni. Mentre scrivi, filtra le sezioni e le attività del progetto aperto; gli altri progetti non vengono cercati.

- Maiuscole e accenti non contano: `secao` trova «Seção». Basta una parte della parola. Con più parole devono essere trovate tutte, in qualsiasi ordine, ciascuna nel nome della sezione, nel titolo dell'attività o nella descrizione dell'attività.
- Una sezione trovata per nome mostra tutte le sue attività. Altrimenti si mostrano solo le attività corrispondenti, sotto la loro sezione. Anche le attività completate e quelle nelle sezioni compresse vengono trovate; lo stato di compressione salvato non cambia. Contatori e avanzamento mostrano ancora i totali del progetto.
- **Invio** o **Giù** porta ai risultati, e **Esc** cancella la ricerca. Premere di nuovo **/** seleziona il testo, così la digitazione lo sostituisce.
- Durante una ricerca, completare, modificare ed eliminare funzionano come al solito; comprimere le sezioni e spostare gli elementi sono disattivati. Creare un progetto, una sezione o un'attività termina la ricerca. Cambiare progetto conserva il testo e cerca nel nuovo progetto.
- La barra di ricerca non viene mostrata se il progetto non ha sezioni.

## Finestra

La finestra si apre a `1380 × 840`, la dimensione del Centro di Controllo di ARGVUS; in ARGVUS è flottante e centrata sullo schermo. La finestra ha una barra laterale con l'elenco **Progetti**, che mostra il numero di attività in sospeso di ciascun progetto, e le voci **Nuovo progetto** (p), **Backup ed esportazione** (b) e **Impostazioni** (,). La lavagna a destra si apre con il nome e il riepilogo (attività in sospeso, completate e totali) del progetto selezionato. Ogni sezione mostra il proprio nome con i conteggi di attività in sospeso e completate. Il **+** nell'intestazione di una sezione aggiunge un'attività a quella sezione (**n** fa lo stesso nella sezione corrente). La matita accanto al **+** rinomina la sezione (come **e** o **F2**). La lavagna mostra anche le aree delle completate e **Aggiungi sezione**.

Fai clic in un punto qualsiasi dell'intestazione di una sezione, oppure premi Invio sull'intestazione selezionata, per comprimere o espandere la sezione. La freccia all'inizio mostra solo lo stato: punta in basso quando la sezione è espansa e di lato quando è compressa, e ruota brevemente quando lo stato cambia. Il menu azioni della sezione offre comunque **Comprimi sezione** o **Espandi sezione**. Una sezione compressa mostra solo la sua intestazione; le sue attività, la riga **Aggiungi attività** e la sua area delle completate sono nascoste. Il pulsante **Comprimi tutto** o **Espandi tutto** nell'intestazione del progetto agisce su tutte le sezioni del progetto (Maiusc+C): se almeno una sezione è espansa, si comprimono tutte; se tutte sono compresse, si espandono tutte. Lo stato viene salvato nel database, quindi l'interfaccia da terminale e la finestra mostrano lo stesso stato.

Scorciatoie da tastiera nella finestra, quando nessun campo di testo ha il fuoco:

| Tasto | Azione |
|---|---|
| Sinistra / Destra | Passa tra barra laterale e lavagna |
| Su / Giù | Sposta la selezione |
| / | Vai alla barra di ricerca |
| Spazio | Completa o ripristina l'attività selezionata |
| n | Nuova attività (sulla lavagna) o nuovo progetto (nella barra laterale) |
| s | Nuova sezione |
| p | Nuovo progetto |
| e, E o F2 | Modifica l'elemento selezionato |
| d o Canc | Elimina l'elemento selezionato (dopo conferma) |
| Alt + Su / Giù | Sposta l'elemento selezionato in su o in giù |
| b | Backup ed esportazione |
| Virgola | Impostazioni |
| c | Comprimi o espandi la sezione della riga selezionata |
| Maiusc + C | Comprimi o espandi tutte le sezioni del progetto (decide il tasto Maiusc, non Bloc Maiusc) |
| Esc | Cancella prima una ricerca attiva; altrimenti torna indietro, oppure chiude la finestra dalla barra laterale |

Nell'editor, Tab passa al campo successivo, **Ctrl+S** o **Ctrl+Invio** salva, ed Esc annulla. **Ctrl+P** passa dalla scheda **Scrivi** alla scheda **Anteprima** della descrizione di un'attività e viceversa. Nella pagina dei backup, **c** crea un backup e **x** esporta in JSON.

ARGVUS TODO controlla il database ogni secondo. Quando un'attività cambia nell'interfaccia da terminale o dalla riga di comando, la finestra si aggiorna da sola.

Sotto il titolo di ogni attività, la lavagna mostra la descrizione formattata in Markdown, fino a quattro righe; il testo completo è nel suggerimento. La descrizione ha due schede, **Scrivi** e **Anteprima**, accanto all'etichetta Descrizione; si mostrano una alla volta a tutta larghezza. L'editor si apre su **Scrivi**, che contiene il campo di testo con sotto una riga che elenca la sintassi Markdown. **Anteprima** mostra il testo formattato. Sono supportati: titoli, **grassetto**, *corsivo*, ~~barrato~~, `codice inline`, blocchi di codice, elenchi puntati, numerati e annidati, elenchi di attività `[x]`, citazioni, linee orizzontali e link. Solo i link `http`, `https` e `mailto` sono cliccabili; l'HTML grezzo viene mostrato come testo. La descrizione viene salvata come l'hai scritta.

I tasti morti e il tasto Compose creano lettere accentate nei campi di testo della finestra e nella sovrapposizione di aggiunta rapida (per esempio ´ seguito da a dà á), anche senza un metodo di input. Anche l'interfaccia terminale le accetta, anche quando viene aperta dal lanciatore (richiede il pacchetto `argvus` aggiornato).

## Aggiunta rapida

`argvus-todo quick-add` apre una piccola sovrapposizione per aggiungere un'attività. Scrivi il titolo, scegli la sezione nell'elenco filtrabile (mostrato come "Progetto › Sezione") e premi Invio. La sovrapposizione si chiude dopo l'aggiunta. Su e Giù scelgono una sezione, Tab passa al campo successivo, ed Esc chiude la sovrapposizione. La voce del desktop ha anche l'azione **Aggiunta rapida**. Su un compositor Wayland con supporto a layer-shell appare come sovrapposizione; altrimenti è una piccola finestra normale.

## Interfaccia da terminale

Avviala con `argvus-todo --tui`. La dimensione minima è di 60 colonne per 18 righe.

Le sezioni mostrano ▾ quando sono espanse e ▸ quando sono compresse. `c` comprime o espande la sezione della riga selezionata, `Shift+C` tutte le sezioni del progetto; anche Invio sull'intestazione di una sezione la comprime o espande. Una sezione compressa mostra solo la sua intestazione. `e` o F2 sull'intestazione di una sezione la rinomina. La lavagna mostra per ogni sezione il numero di attività da completare e quelle completate, e sotto il titolo di ogni attività la prima riga della sua descrizione, senza segni Markdown. Fuori dall'editor delle attività, l'interfaccia da terminale non cattura il mouse: in ogni altra pagina il terminale mantiene il proprio puntatore, la selezione, la copia e l'incolla con il pulsante destro, e l'interfaccia non ha comandi con il mouse in quelle pagine.

`v` su un'attività apre la sua descrizione formattata in una finestra a sola lettura; se l'attività non ha descrizione, compare il messaggio "Questa attività non ha una descrizione.". Nella finestra, ↑↓ / j k, PgSu / PgGiù e Home / Fine scorrono il testo, Invio apre l'editor dell'attività, e Esc, q o v la chiudono.

Invio su un'attività apre l'editor delle attività, una pagina con il campo Titolo e il campo Descrizione. La descrizione ha due schede, **Scrivi** (il testo) e **Anteprima** (il Markdown formattato), e sotto compare la riga con la sintassi Markdown. `n` sulla lavagna e la riga di aggiunta attività aprono la stessa pagina vuota. Tab passa tra titolo e descrizione, Ctrl+P alterna tra Scrivi e Anteprima, e in Anteprima ↑↓ / j k, PgSu / PgGiù e Home / Fine scorrono. Ctrl+S salva, Invio nel titolo salva anch'esso, ed Esc annulla. Il titolo è obbligatorio: salvare senza titolo mostra un errore e la pagina resta aperta.

L'editor delle attività occupa tutta la larghezza e i suoi campi non hanno bordi laterali, quindi una selezione copia solo il testo, senza bordi, margini o spazi finali. Nell'editor delle attività, trascinare con il pulsante sinistro seleziona solo nel titolo o nella descrizione (Scrivi o Anteprima), mai il resto della pagina, e i caratteri iniziale e finale sono inclusi. Rilasciando il pulsante la selezione viene copiata una volta e la riga di stato mostra "Copiato negli appunti"; un clic da solo mette la tastiera e il cursore in quel punto e non copia nulla. In Scrivi e nel titolo, la selezione con il mouse è la stessa di Maiusc con le frecce: digitare la sostituisce, Backspace o Canc la elimina, e Ctrl+C la copia. Un paragrafo lungo spezzato sullo schermo viene copiato senza a capo extra. In Anteprima la selezione viene copiata come appare, una riga per ogni riga dello schermo e senza segni Markdown. Tenere il trascinamento sulla prima o sull'ultima riga della descrizione, o fuori dal riquadro, fa scorrere il testo una riga alla volta ed estende la selezione, fino all'inizio o alla fine del testo. La rotella del mouse fa scorrere la descrizione di tre righe alla volta e, durante un trascinamento, estende anche la selezione; il cursore resta dov'era, e il tasto successivo riporta la vista su di esso. Il pulsante destro incolla gli appunti nel campo in uso, come Ctrl+V. Tenere premuto Maiusc mentre si usa il mouse lo restituisce al terminale: la sua selezione prende righe intere dello schermo (il doppio clic seleziona una parola, e anche il pulsante centrale funziona), e il testo copiato così riceve un a capo alla fine di ogni riga spezzata; per copiarlo esattamente, seleziona con Maiusc e le frecce (o Ctrl+A) e premi Ctrl+C. Nel campo Descrizione (scheda **Scrivi**), ↑ e ↓ si spostano tra le righe come appaiono sullo schermo, comprese quelle di un paragrafo lungo spezzato alla larghezza del riquadro, mantenendo la colonna; sulla prima riga ↑ va all'inizio del testo e sull'ultima ↓ alla fine. Home e Fine vanno all'inizio e alla fine della riga, **Ctrl+Home** e **Ctrl+Fine** all'inizio e alla fine del testo. Maiusc con le frecce, Home o Fine selezionano testo nel titolo e nella descrizione, e **Ctrl+A** seleziona l'intero campo. Digitare o incollare sostituisce la selezione, e Backspace o Canc la elimina. **Ctrl+Z** annulla l'ultima modifica nel titolo o nella descrizione, una parola o una serie di cancellazioni alla volta (fino a 100 passaggi per campo), e **Ctrl+Y** la ripristina. **Ctrl+C** copia la selezione, o l'intero campo se non c'è selezione (in Anteprima, la descrizione come è scritta, con il suo Markdown), e la riga di stato mostra "Copiato negli appunti". **Ctrl+V** incolla gli appunti nel titolo, nella descrizione e nelle finestre di rinomina; su Wayland vengono letti con `wl-paste` (pacchetto `wl-clipboard`), e se non si possono leggere la riga di stato indica di incollare con **Ctrl+Maiusc+V**, l'incolla del terminale stesso. Su Wayland la copia usa `wl-copy` (stesso pacchetto); altrimenti la sequenza di escape degli appunti del terminale (OSC 52). Nel terminale di ARGVUS (kitty), il testo che il terminale seleziona con il mouse viene copiato automaticamente, e **Ctrl+Maiusc+C** copia anch'esso.

| Tasto | Azione |
|---|---|
| Su / Giù, j / k | Sposta la selezione |
| / | Vai alla barra di ricerca |
| Home / Fine | Vai alla prima o all'ultima riga |
| Tab, Sinistra / Destra | Passa tra elenco dei progetti e lavagna |
| Invio | Apri un progetto; sull'intestazione di una sezione, comprimila o espandila; su un'attività, apri l'editor dell'attività |
| Spazio | Completa o ripristina l'attività selezionata |
| n | Nuova attività (sulla lavagna) o nuovo progetto (nell'elenco dei progetti) |
| s | Nuova sezione |
| p | Nuovo progetto |
| e o F2 | Rinomina il progetto o la sezione |
| v | Mostra la descrizione formattata (finestra: ↑↓ / j k scorrono, PgSu / PgGiù, Home / Fine; Invio modifica, Esc, q o v chiude) |
| c | Comprimi o espandi la sezione della riga selezionata |
| Shift+C | Comprimi o espandi tutte le sezioni del progetto |
| d o Canc | Elimina l'elemento selezionato (dopo conferma) |
| K / J o Alt + Su / Giù | Sposta l'elemento selezionato in su o in giù |
| b | Backup (c crea un backup, x esporta in JSON) |
| Virgola | Impostazioni |
| ? | Aiuto |
| Esc | Cancella prima una ricerca attiva; altrimenti torna indietro, oppure esci dall'elenco dei progetti |
| q | Esci (anche Ctrl+C esce) |

Caps Lock non cambia questi tasti nei terminali che supportano il protocollo di tastiera kitty (kitty lo supporta); l'interfaccia lo attiva finché nessun campo di testo ha la tastiera. In altri terminali, Caps Lock invia lettere maiuscole che agiscono come Shift: con Caps Lock attivo, `c` agisce come `Shift+C`.

## Scegliere l'interfaccia

`argvus-todo` senza parametri sceglie l'interfaccia in questo ordine:

1. Il parametro `--gui` o `--tui`.
2. Con ARGVUS installato, vale la scelta del Centro di controllo ARGVUS (vedi sotto).
3. Senza ARGVUS, l'impostazione `interface` in `config.toml`.
4. La finestra, quando è disponibile uno schermo (`WAYLAND_DISPLAY` o `DISPLAY`); altrimenti l'interfaccia da terminale.

Con ARGVUS installato vale la scelta del Centro di controllo ARGVUS: Aspetto → Stile dell'applicazione → Interfacce delle applicazioni → ARGVUS TODO (o `argvus control-center appearance todo`). L'impostazione **Interfaccia aperta per impostazione predefinita** modifica lo stesso valore e mostra «Condiviso con il Centro di controllo ARGVUS». Se ARGVUS rifiuta il valore, l'app mostra un errore e mantiene la scelta precedente. Con la modalità Finestre mobili di ARGVUS si apre la finestra al posto dell'interfaccia da terminale.

Quando l'interfaccia da terminale viene avviata fuori da un terminale, per esempio dal menu delle applicazioni, ARGVUS TODO apre per essa una finestra di terminale tramite `argvus tui-terminal`. Questo richiede il pacchetto `argvus`.

## Una sola istanza

Ogni finestra e ogni interfaccia da terminale restano in una sola copia. Riavviarla porta in primo piano quella già aperta, invece di aprirne un'altra.

- `argvus-todo --gui` porta in primo piano la finestra aperta; con Hyprland passa anche allo spazio di lavoro di quella finestra.
- `argvus-todo --tui` avviato in un terminale viene eseguito in quel terminale e non viene verificato. Avviato fuori da un terminale (per esempio dal menu delle applicazioni), porta in primo piano la finestra di terminale già aperta, se esiste; questo vale solo con Hyprland.
- Fuori da Hyprland, l'avvio dell'interfaccia da terminale non viene confrontato con una finestra aperta. Il file di blocco `argvus-todo-tui.lock` in `$XDG_RUNTIME_DIR` impedisce solo due avvii nello stesso momento.
- Senza opzioni, quando si sceglie la finestra, `argvus-todo` si comporta come `--gui`: porta in primo piano la finestra aperta e, sotto Hyprland, passa al suo workspace.
- L'aggiunta rapida (`argvus-todo quick-add`) è separata e non è interessata.

## Impostazioni

Apri le Impostazioni con la virgola o dalla barra laterale. Le impostazioni vengono salvate in `config.toml` solo quando le salvi:

- **Interfaccia**: `gui` o `tui`, usata quando non è indicato alcun parametro.
- **Mostra completate**: se le aree delle completate partono espanse.

La pagina delle impostazioni mostra anche la cartella dei dati, con un pulsante per aprirla.

## Dove si trovano i tuoi dati

Tutto è in un'unica cartella:

```text
~/.config/argvus/todo/        (oppure $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               impostazioni, scritte solo quando le salvi
├── data/argvus-todo.db       i tuoi progetti, sezioni e attività
├── backups/sqlite/           backup SQLite
├── backups/json/             esportazioni JSON create per impostazione predefinita
└── exports/                  cartella suggerita per le esportazioni
```

Le cartelle sono leggibili solo da te, e i file sono privati del tuo utente. I dati non memorizzano percorsi della tua macchina, quindi la cartella può essere copiata così com'è.

## Backup

I backup si creano nella finestra (**Backup ed esportazione**, poi **Crea backup**), nell'interfaccia da terminale (**b**, poi **c**) o dalla riga di comando:

```bash
argvus-todo backup                 # crea subito un backup
argvus-todo backups                # elenca i backup, dal più recente
argvus-todo backups --json         # lo stesso elenco in JSON
argvus-todo verify FILE            # verifica un backup e conta il contenuto
```

Un backup è un file SQLite completo, con un nome come `argvus-todo-2026-12-15_22-30-00.db`. È coerente anche mentre l'applicazione è in uso. I backup non vengono mai eliminati automaticamente: rimuovi tu i file vecchi quando non ti servono più.

### Ripristinare

```bash
argvus-todo restore FILE
```

Il ripristino controlla prima il file. Poi salva i dati attuali come backup di sicurezza chiamato `argvus-todo-before-restore-….db` in `backups/sqlite/`, aggiorna i backup più vecchi al formato attuale e sostituisce i dati. Le finestre e le interfacce da terminale aperte mostrano i dati ripristinati. Senza `--yes`, il comando chiede conferma in un terminale e non viene eseguito senza un terminale.

Lo stesso ripristino è disponibile nelle interfacce. Nella finestra apri **Backup ed esportazione** (`b`): l'elenco mostra ogni backup, e sceglierne uno chiede conferma prima di ripristinarlo. **Ripristina da file…** apre una finestra di selezione dei file. Nell'interfaccia da terminale premi `b`, scegli un backup con Invio, oppure scegli **Ripristina da file…** per digitare un percorso. Nella conferma il fuoco va prima su **Annulla**.

## Esportazione e importazione JSON

L'esportazione scrive tutti i progetti, le sezioni e le attività, con ordine, stato di completamento e date, in un file JSON che puoi leggere senza ARGVUS TODO:

```bash
argvus-todo export-json                 # in backups/json/
argvus-todo export-json ~/todo.json     # in un percorso a tua scelta
```

Puoi anche scegliere **Esporta JSON** nella pagina dei backup della finestra (x nell'interfaccia da terminale).

```bash
argvus-todo import-json FILE            # chiede conferma
argvus-todo import-json FILE --yes      # importa senza chiedere
```

L'importazione **sostituisce tutti i dati** con il contenuto del file. Il file viene controllato interamente prima; se non è valido, non cambia nulla. Ogni sezione ha un campo `"collapsed"` (`true` o `false`). La versione del formato resta 1: un file senza il campo viene importato con tutte le sezioni espanse, e le versioni precedenti ignorano il campo. Se è valido, i dati attuali vengono prima salvati come backup di sicurezza chiamato `argvus-todo-before-import-….db` in `backups/sqlite/`.

Anche la finestra e l'interfaccia da terminale esportano e importano. Nella pagina **Backup ed esportazione**, **Esporta JSON** salva il file nella cartella predefinita, **Esporta JSON in…** chiede una destinazione (una finestra di selezione nella finestra, un percorso nell'interfaccia da terminale), e **Importa JSON…** sostituisce tutti i dati con il file scelto dopo la conferma, con **Annulla** con il fuoco per primo.

## Spostarsi su un altro computer

Copia la cartella `~/.config/argvus/todo/` nello stesso punto dell'altro computer, oppure copia solo `backups/json/` o un file di esportazione e usa lì `import-json`. La copia funziona su un'altra installazione Linux, e un repository di dotfiles può portarla insieme al resto della tua configurazione.

## Database danneggiato

Se `data/argvus-todo.db` è danneggiato, oppure non è un database di ARGVUS TODO, le interfacce mostrano un suggerimento. Per recuperare, esegui:

```bash
argvus-todo restore FILE
```

Il file danneggiato non viene eliminato. Viene rinominato `argvus-todo.db.damaged.<time>` accanto al database, e il backup viene ripristinato in un nuovo database.

## Riferimento della riga di comando

| Comando | Scopo |
|---|---|
| `argvus-todo` | Apre l'interfaccia scelta da parametro o impostazioni |
| `argvus-todo --gui`, `--tui` | Apre la finestra o l'interfaccia da terminale |
| `argvus-todo quick-add` | Apre la sovrapposizione di aggiunta rapida |
| `argvus-todo backup` | Crea un backup SQLite |
| `argvus-todo backups [--json]` | Elenca i backup |
| `argvus-todo verify FILE` | Verifica un backup SQLite |
| `argvus-todo restore FILE [--yes]` | Sostituisce i dati con un backup |
| `argvus-todo export-json [PATH]` | Esporta in JSON |
| `argvus-todo import-json FILE [--yes]` | Sostituisce i dati con un'esportazione JSON |
| `argvus-todo --help`, `--version` | Aiuto e versione |

`argvus todo` esegue gli stessi comandi quando il pacchetto `argvus` è installato.
