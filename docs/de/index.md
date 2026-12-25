---
title: ARGVUS TODO
description: Ein lokaler Aufgabenverwalter für den Linux-Desktop, im Fenster oder im Terminal.
---

# ARGVUS TODO

ARGVUS TODO speichert deine Projekte, Abschnitte und Aufgaben auf deinem Computer. Es gibt ein Fenster (GTK 4) und eine Terminal-Oberfläche (Ratatui), und beide zeigen dieselben Daten. Nichts wird an einen Server gesendet.

ARGVUS TODO ist ein eigenständiges Projekt. Es funktioniert ohne den ARGVUS-Desktop. Wenn das Paket `argvus` installiert ist, führt `argvus todo` es ebenfalls aus.

```bash
argvus-todo                 # Fenster, oder die Terminal-Oberfläche, wenn kein Bildschirm verfügbar ist
argvus-todo --gui           # Fenster
argvus-todo --tui           # Terminal-Oberfläche
argvus-todo quick-add       # kleines Overlay zum Hinzufügen einer Aufgabe
```

## Organisation

Deine Arbeit ist in drei Ebenen gegliedert:

- **Projekt**: die größte Gruppe, zum Beispiel „Zuhause“ oder „Website“.
- **Abschnitt**: eine Liste innerhalb eines Projekts, zum Beispiel „Als Nächstes“ oder „Wartet“.
- **Aufgabe**: ein Eintrag mit Titel (bis 500 Zeichen) und optionaler Beschreibung (bis 10000 Zeichen, Zeilenumbrüche erlaubt).

Projekt- und Abschnittsnamen sind bis zu 120 Zeichen lang. Titel und Namen werden gekürzt, dürfen nicht leer sein und keine Steuerzeichen enthalten. Auch Beschreibungen werden gekürzt; eine leere Beschreibung wird entfernt.

## Erledigen und Löschen

**Erledigen** einer Aufgabe lässt sich rückgängig machen. Eine erledigte Aufgabe wandert in den Bereich **Erledigt (n)** am Ende ihres Abschnitts. Sie behält ihre ursprüngliche Position, sodass sie beim Wiederherstellen an ihren Platz zurückkehrt. Drücke **Leertaste** (oder nutze das Menü der Aufgabe), um sie zu erledigen oder wiederherzustellen. Der Bereich „Erledigt“ lässt sich ein- und ausklappen. In den Einstellungen legst du fest, ob er geöffnet startet.

**Löschen** ist dauerhaft und vom Erledigen getrennt. ARGVUS TODO fragt immer nach, und **Abbrechen** hat den Fokus. Wenn du ein Projekt löschst, werden auch seine Abschnitte und Aufgaben gelöscht. Wenn du einen Abschnitt löschst, werden auch seine Aufgaben gelöscht. Die Bestätigung zeigt, wie viele Abschnitte und Aufgaben entfernt werden.

## Suche

Drücke **/** im Fenster oder in der Terminal-Oberfläche, um zur Suchleiste über den Abschnitten zu gelangen. Sie filtert beim Tippen die Abschnitte und Aufgaben des geöffneten Projekts; andere Projekte werden nicht durchsucht.

- Groß- und Kleinschreibung sowie Akzente spielen keine Rolle: `secao` findet „Seção“. Ein Teil eines Wortes genügt. Bei mehreren Wörtern müssen alle gefunden werden, in beliebiger Reihenfolge, jeweils im Abschnittsnamen, im Aufgabentitel oder in der Aufgabenbeschreibung.
- Ein Abschnitt, der über seinen Namen gefunden wird, zeigt alle seine Aufgaben. Sonst werden nur die passenden Aufgaben unter ihrem Abschnitt angezeigt. Erledigte Aufgaben und Aufgaben in eingeklappten Abschnitten werden ebenfalls gefunden; der gespeicherte Einklappzustand ändert sich nicht. Zähler und Fortschritt zeigen weiterhin die Summen des Projekts.
- **Enter** oder **Runter** springt zu den Ergebnissen, **Esc** leert die Suche. Ein erneutes **/** markiert den Text, sodass die Eingabe ihn ersetzt.
- Während einer Suche funktionieren Erledigen, Bearbeiten und Löschen wie gewohnt; Abschnitte ein- und ausklappen und Elemente verschieben ist deaktiviert. Ein neues Projekt, ein neuer Abschnitt oder eine neue Aufgabe beendet die Suche. Beim Wechsel des Projekts bleibt der Text erhalten und wird im neuen Projekt gesucht.
- Die Suchleiste wird nicht angezeigt, wenn das Projekt keine Abschnitte hat.

## Fenster

Das Fenster öffnet sich mit `1380 × 840`, der Größe des ARGVUS Control Centers; in ARGVUS schwebt es zentriert auf dem Bildschirm. Das Fenster hat eine Seitenleiste mit der Liste **Projekte**, in der die Anzahl offener Aufgaben je Projekt steht, sowie den Einträgen **Neues Projekt** (p), **Sicherungen und Export** (b) und **Einstellungen** (,). Die Ansicht rechts beginnt mit Name und Zusammenfassung (offene, erledigte und alle Aufgaben) des gewählten Projekts. Jeder Abschnitt zeigt seinen Namen mit der Anzahl offener und erledigter Aufgaben. Das **+** in der Abschnittszeile fügt dem Abschnitt eine Aufgabe hinzu (**n** tut dasselbe im aktuellen Abschnitt). Der Stift neben dem **+** benennt den Abschnitt um (wie **e** oder **F2**). Außerdem zeigt die Ansicht die Bereiche „Erledigt“ und **Abschnitt hinzufügen**.

Ein Klick irgendwo auf eine Abschnittszeile oder Enter auf der ausgewählten Zeile klappt den Abschnitt ein oder aus. Der Pfeil am Anfang zeigt nur den Zustand: Er zeigt nach unten, wenn der Abschnitt ausgeklappt ist, und zur Seite, wenn er eingeklappt ist; er dreht sich kurz, wenn sich der Zustand ändert. Das Aktionsmenü des Abschnitts bietet weiterhin **Abschnitt einklappen** oder **Abschnitt ausklappen**. Ein eingeklappter Abschnitt zeigt nur seine Zeile; seine Aufgaben, die Zeile **Aufgabe hinzufügen** und sein Bereich „Erledigt“ sind ausgeblendet. Die Schaltfläche **Alle einklappen** bzw. **Alle ausklappen** in der Projektzeile wirkt auf alle Abschnitte des Projekts (Shift+C): Ist ein Abschnitt ausgeklappt, klappen alle ein; sind alle eingeklappt, klappen alle aus. Der Zustand wird in der Datenbank gespeichert, sodass Fenster und Terminal-Oberfläche dasselbe zeigen.

Tastenkürzel im Fenster, wenn kein Textfeld den Fokus hat:

| Taste | Aktion |
|---|---|
| Links / Rechts | Zwischen Seitenleiste und Ansicht wechseln |
| Hoch / Runter | Auswahl bewegen |
| / | Zur Suchleiste wechseln |
| Leertaste | Ausgewählte Aufgabe erledigen oder wiederherstellen |
| n | Neue Aufgabe (in der Ansicht) oder neues Projekt (in der Seitenleiste) |
| s | Neuer Abschnitt |
| p | Neues Projekt |
| e, E oder F2 | Ausgewähltes Element bearbeiten |
| d oder Entf | Ausgewähltes Element löschen (nach Bestätigung) |
| Alt + Hoch / Runter | Ausgewähltes Element nach oben oder unten verschieben |
| b | Sicherungen und Export |
| Komma | Einstellungen |
| c | Den Abschnitt der ausgewählten Zeile ein- oder ausklappen |
| Shift + C | Alle Abschnitte des Projekts ein- oder ausklappen (die Shift-Taste entscheidet, nicht die Feststelltaste) |
| Esc | Zuerst eine aktive Suche leeren; sonst zurück, oder das Fenster aus der Seitenleiste schließen |

Im Editor wechselt Tab zum nächsten Feld, **Strg+S** oder **Strg+Enter** speichert, und Esc bricht ab. **Strg+P** wechselt bei der Aufgabenbeschreibung zwischen den Tabs **Schreiben** und **Vorschau**. Auf der Sicherungsseite erstellt **c** eine Sicherung und **x** exportiert JSON.

ARGVUS TODO prüft die Datenbank jede Sekunde. Wenn sich eine Aufgabe in der Terminal-Oberfläche oder in der Befehlszeile ändert, aktualisiert sich das Fenster von selbst.

Unter jedem Aufgabentitel zeigt die Ansicht die Beschreibung als Markdown formatiert, bis zu vier Zeilen; der vollständige Text steht im Tooltip. Die Beschreibung hat zwei Tabs, **Schreiben** und **Vorschau**, neben der Beschriftung „Beschreibung“; sie werden jeweils einzeln in voller Breite angezeigt. Der Editor öffnet sich auf **Schreiben**, dem Tab mit dem Textfeld und darunter der Zeile mit der Markdown-Syntax. Der Tab **Vorschau** zeigt den formatierten Text. Unterstützt werden: Überschriften, **fett**, *kursiv*, ~~durchgestrichen~~, `Code`, Codeblöcke, Aufzählungs-, nummerierte und verschachtelte Listen, Aufgabenlisten `[x]`, Zitate, Trennlinien und Links. Nur `http`-, `https`- und `mailto`-Links sind anklickbar; rohes HTML wird als Text angezeigt. Die Beschreibung wird so gespeichert, wie du sie eingegeben hast.

Tote Tasten und die Compose-Taste erzeugen akzentuierte Buchstaben in den Textfeldern des Fensters und im Schnellhinzufügen-Overlay (zum Beispiel ergibt ´ gefolgt von a ein á), auch ohne Eingabemethode. Die Terminal-Oberfläche akzeptiert sie ebenfalls, auch wenn sie über den Launcher geöffnet wird (erfordert das aktualisierte Paket `argvus`).

## Schnelles Hinzufügen

`argvus-todo quick-add` öffnet ein kleines Overlay zum Hinzufügen einer Aufgabe. Gib den Titel ein, wähle den Abschnitt in der filterbaren Liste (angezeigt als „Projekt › Abschnitt“) und drücke Enter. Das Overlay schließt sich nach dem Hinzufügen. Hoch und Runter wählen einen Abschnitt, Tab wechselt zum nächsten Feld, und Esc schließt das Overlay. Der Desktop-Eintrag hat außerdem die Aktion **Schnell hinzufügen**. Unter einem Wayland-Compositor mit layer-shell-Unterstützung erscheint es als Overlay, andernfalls als kleines normales Fenster.

## Terminal-Oberfläche

Starte sie mit `argvus-todo --tui`. Die Mindestgröße beträgt 60 Spalten mal 18 Zeilen.

Abschnitte zeigen ▾, wenn sie ausgeklappt sind, und ▸, wenn sie eingeklappt sind. `c` klappt den Abschnitt der ausgewählten Zeile ein oder aus, `Shift+C` alle Abschnitte des Projekts; Enter auf einer Abschnittsüberschrift klappt diesen Abschnitt ein oder aus. Ein eingeklappter Abschnitt zeigt nur seine Überschrift. `e` oder F2 auf einer Abschnittsüberschrift benennt den Abschnitt um. Die Ansicht zeigt bei jedem Abschnitt die Zahl der offenen und erledigten Aufgaben und unter jedem Aufgabentitel die erste Zeile der Beschreibung ohne Markdown-Zeichen. Außerhalb des Aufgaben-Editors erfasst die Terminal-Oberfläche die Maus nie: Auf jeder anderen Seite behält das Terminal Zeiger, Auswahl, Kopieren und Einfügen per rechter Taste, und die Oberfläche hat keine Mausbedienung.

`v` auf einer Aufgabe öffnet ihre formatierte Beschreibung in einem schreibgeschützten Popup; hat die Aufgabe keine Beschreibung, erscheint der Hinweis „Diese Aufgabe hat keine Beschreibung.“. Im Popup scrollen ↑↓ / j k, Bild auf / Bild ab und Pos1 / Ende; Enter öffnet den Aufgaben-Editor, Esc, q oder v schließt das Popup.

Enter auf einer Aufgabe öffnet den Aufgaben-Editor, eine Seite mit dem Feld Titel und dem Feld Beschreibung. Die Beschreibung hat zwei Reiter, **Schreiben** (der Text) und **Vorschau** (das formatierte Markdown); darunter steht die Zeile mit der Markdown-Syntax. `n` in der Ansicht und die Zeile zum Hinzufügen öffnen dieselbe Seite leer. Tab wechselt zwischen Titel und Beschreibung, Strg+P zwischen Schreiben und Vorschau; in der Vorschau scrollen ↑↓ / j k, Bild auf / Bild ab und Pos1 / Ende. Strg+S speichert, Enter im Titel speichert ebenfalls, Esc bricht ab. Der Titel ist Pflicht: Ohne Titel zeigt das Speichern eine Fehlermeldung, und die Seite bleibt offen.

Der Aufgaben-Editor füllt die ganze Breite, und seine Felder haben keine seitlichen Rahmen. Vom Terminal bei gedrückter Umschalttaste mit der Maus markierter Text wird daher nur als Text kopiert, ohne Rahmen, Ränder oder nachfolgende Leerzeichen. Ein langer Absatz, der auf dem Bildschirm über mehrere Zeilen umbricht, wird bei dieser Markierung mit einem Zeilenumbruch am Ende jeder Zeile kopiert; die Mausmarkierung im Editor kopiert ihn ohne Zeilenumbrüche. Für eine genaue Kopie mit Umschalt und den Pfeiltasten (oder Strg+A) markieren und Strg+C drücken. Im Beschreibungsfeld (Reiter **Schreiben**) wechseln ↑ und ↓ zwischen den Zeilen, wie sie auf dem Bildschirm stehen, auch zwischen den Zeilen eines langen Absatzes, der an der Breite des Kastens umbricht, und behalten die Spalte bei; in der ersten Zeile springt ↑ zum Textanfang, in der letzten ↓ zum Textende. Pos1 und Ende springen zum Anfang und Ende der Zeile, **Strg+Pos1** und **Strg+Ende** zum Anfang und Ende des Textes. Umschalt mit den Pfeiltasten, Pos1 oder Ende markiert Text im Titel und in der Beschreibung, **Strg+A** markiert das ganze Feld. Tippen oder Einfügen ersetzt die Markierung, Rück- oder Entf-Taste entfernt sie. **Strg+Z** macht die letzte Änderung in Titel oder Beschreibung rückgängig, jeweils ein Wort oder eine Reihe von Löschungen (bis zu 100 Schritte je Feld), **Strg+Y** stellt sie wieder her. **Strg+C** kopiert die Markierung, oder das ganze Feld, wenn nichts markiert ist (in der Vorschau die Markierung ohne Markdown-Zeichen, sonst die Beschreibung wie geschrieben, mit Markdown); die Statuszeile zeigt „In die Zwischenablage kopiert“. **Strg+V** fügt die Zwischenablage in Titel, Beschreibung und die Umbenennen-Dialoge ein; unter Wayland wird sie mit `wl-paste` gelesen (Paket `wl-clipboard`). Lässt sie sich nicht lesen, weist die Statuszeile darauf hin, mit **Strg+Umschalt+V** einzufügen, also das Einfügen des Terminals selbst. Unter Wayland wird mit `wl-copy` kopiert (gleiches Paket), sonst über die Zwischenablage-Escape-Sequenz des Terminals (OSC 52). Im ARGVUS-Terminal (kitty) wird vom Terminal mit der Maus markierter Text automatisch kopiert; **Strg+Umschalt+C** kopiert ebenfalls.

Im Aufgaben-Editor markiert das Ziehen mit der linken Maustaste Text nur im Titel oder in der Beschreibung (Schreiben oder Vorschau), nie auf der übrigen Seite; beide Endzeichen gehören zur Markierung. Ein Klick allein setzt Tastatur und Cursor an diese Stelle und kopiert nichts. Beim Loslassen wird die Markierung einmal kopiert, und die Statuszeile zeigt „In die Zwischenablage kopiert“. Hält man beim Ziehen die erste oder letzte Zeile der Beschreibung oder den Zeiger außerhalb des Kastens, scrollt der Text Zeile für Zeile weiter und erweitert die Markierung, bis Anfang oder Ende des Textes erreicht ist. Das Mausrad scrollt die Beschreibung um drei Zeilen; während des Ziehens erweitert es auch die Markierung. Der Cursor bleibt, wo er ist, und die nächste Taste bringt die Ansicht zu ihm zurück. In Schreiben und im Titel verhält sich die Mausmarkierung wie Umschalt mit den Pfeiltasten. In der Vorschau wird sie formatiert kopiert, eine Zeile je Bildschirmzeile und ohne Markdown-Zeichen. Die rechte Maustaste fügt die Zwischenablage in das gerade benutzte Feld ein, wie Strg+V. Bei gedrückter Umschalttaste gehört die Maus wieder dem Terminal: Dessen eigene Auswahl markiert ganze Bildschirmzeilen, ein Doppelklick ein Wort, und die mittlere Taste verhält sich wie im Terminal üblich. Auch diese Auswahl kopiert nur den Text; da die Felder keine Seitenrahmen haben, bekommt ein umbrochener Absatz dabei einen Zeilenumbruch je Bildschirmzeile.

| Taste | Aktion |
|---|---|
| Hoch / Runter, j / k | Auswahl bewegen |
| / | Zur Suchleiste wechseln |
| Pos1 / Ende | Zur ersten oder letzten Zeile springen |
| Tab, Links / Rechts | Zwischen Projektliste und Ansicht wechseln |
| Enter | Projekt öffnen; auf einer Abschnittsüberschrift ein- oder ausklappen; auf einer Aufgabe den Aufgaben-Editor öffnen |
| Leertaste | Ausgewählte Aufgabe erledigen oder wiederherstellen |
| n | Neue Aufgabe (in der Ansicht) oder neues Projekt (in der Projektliste) |
| s | Neuer Abschnitt |
| p | Neues Projekt |
| e oder F2 | Projekt oder Abschnitt umbenennen |
| v | Formatierte Beschreibung anzeigen (Popup: ↑↓ / j k scrollen, Bild auf / Bild ab, Pos1 / Ende; Enter bearbeitet, Esc, q oder v schließt) |
| c | Den Abschnitt der ausgewählten Zeile ein- oder ausklappen |
| Shift+C | Alle Abschnitte des Projekts ein- oder ausklappen |
| d oder Entf | Ausgewähltes Element löschen (nach Bestätigung) |
| K / J oder Alt + Hoch / Runter | Ausgewähltes Element nach oben oder unten verschieben |
| b | Sicherungen (c erstellt eine Sicherung, x exportiert JSON) |
| Komma | Einstellungen |
| ? | Hilfe |
| Esc | Zuerst eine aktive Suche leeren; sonst zurück, oder aus der Projektliste beenden |
| q | Beenden (Strg+C beendet ebenfalls) |

Caps Lock ändert diese Tasten nicht in Terminals, die das kitty-Tastaturprotokoll unterstützen (kitty tut das); die Oberfläche schaltet es ein, solange kein Textfeld die Tastatur hat. In anderen Terminals sendet Caps Lock Großbuchstaben, die wie Shift wirken: Bei aktiviertem Caps Lock wirkt `c` wie `Shift+C`.

## Oberfläche wählen

`argvus-todo` ohne Parameter wählt die Oberfläche in dieser Reihenfolge:

1. Der Parameter `--gui` oder `--tui`.
2. Mit installiertem ARGVUS gilt die Wahl in der ARGVUS-Systemsteuerung (siehe unten).
3. Ohne ARGVUS die Einstellung `interface` in `config.toml`.
4. Das Fenster, wenn ein Bildschirm verfügbar ist (`WAYLAND_DISPLAY` oder `DISPLAY`); andernfalls die Terminal-Oberfläche.

Mit installiertem ARGVUS gilt die Wahl in der ARGVUS-Systemsteuerung: Erscheinungsbild → Anwendungsstil → Anwendungsoberflächen → ARGVUS TODO (oder `argvus control-center appearance todo`). Die Einstellung **Standardmäßig geöffnete Oberfläche** ändert denselben Wert und zeigt „Mit dem ARGVUS-Kontrollzentrum geteilt“. Lehnt ARGVUS den Wert ab, zeigt die App einen Fehler und behält die bisherige Wahl.

Wird die Terminal-Oberfläche außerhalb eines Terminals gestartet, etwa aus dem Anwendungsmenü, öffnet ARGVUS TODO dafür ein Terminalfenster über `argvus tui-terminal`. Dafür wird das Paket `argvus` benötigt.

## Nur eine Instanz

Fenster und Terminal-Oberfläche laufen jeweils nur als eine Kopie. Wird eine erneut gestartet, wird die bereits geöffnete nach vorn geholt, statt eine zweite zu öffnen.

- `argvus-todo --gui` holt das offene Fenster nach vorn. Unter Hyprland wechselt es außerdem zum Arbeitsbereich dieses Fensters.
- `argvus-todo --tui` in einem Terminal läuft in diesem Terminal und wird nicht geprüft. Gestartet außerhalb eines Terminals (etwa aus dem Anwendungsmenü), holt es ein bereits offenes Terminalfenster nach vorn, sofern vorhanden. Das funktioniert nur unter Hyprland.
- Außerhalb von Hyprland wird der Start der Terminal-Oberfläche nicht mit einem offenen Fenster abgeglichen. Die Sperrdatei `argvus-todo-tui.lock` in `$XDG_RUNTIME_DIR` verhindert nur zwei Starts im selben Moment.
- Ohne Flag und mit gewähltem Fenster verhält sich `argvus-todo` wie `--gui`: Es bringt das offene Fenster in den Vordergrund und wechselt unter Hyprland zu dessen Workspace.
- Das Schnelle Hinzufügen (`argvus-todo quick-add`) ist getrennt und nicht betroffen.

## Einstellungen

Öffne die Einstellungen mit dem Komma oder über die Seitenleiste. Die Einstellungen werden erst in `config.toml` gespeichert, wenn du sie speicherst:

- **Oberfläche**: `gui` oder `tui`, verwendet, wenn kein Parameter angegeben ist.
- **Erledigte anzeigen**: ob die Bereiche „Erledigt“ geöffnet starten.

Die Einstellungsseite zeigt außerdem den Datenordner mit einer Schaltfläche, um ihn zu öffnen.

## Wo deine Daten liegen

Alles liegt in einem Ordner:

```text
~/.config/argvus/todo/        (oder $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               Einstellungen, nur beim Speichern geschrieben
├── data/argvus-todo.db       deine Projekte, Abschnitte und Aufgaben
├── backups/sqlite/           SQLite-Sicherungen
├── backups/json/             standardmäßige JSON-Exporte
└── exports/                  vorgeschlagener Ordner für Exporte
```

Die Ordner sind nur für dich lesbar, und die Dateien sind nur für deinen Benutzer zugänglich. Die Daten enthalten keine Pfade deines Rechners, daher kann der Ordner unverändert kopiert werden.

## Sicherungen

Sicherungen erstellst du im Fenster (**Sicherungen und Export**, dann **Sicherung erstellen**), in der Terminal-Oberfläche (**b**, dann **c**) oder in der Befehlszeile:

```bash
argvus-todo backup                 # jetzt eine Sicherung erstellen
argvus-todo backups                # Sicherungen auflisten, neueste zuerst
argvus-todo backups --json         # dieselbe Liste als JSON
argvus-todo verify FILE            # eine Sicherung prüfen und ihren Inhalt zählen
```

Eine Sicherung ist eine vollständige SQLite-Datei mit einem Namen wie `argvus-todo-2026-12-15_22-30-00.db`. Sie ist auch während der Nutzung konsistent. Sicherungen werden nie automatisch gelöscht: Entferne alte Dateien selbst, wenn du sie nicht mehr brauchst.

### Wiederherstellen

```bash
argvus-todo restore FILE
```

Das Wiederherstellen prüft zuerst die Datei. Danach speichert es die aktuellen Daten als Sicherung für den Fall eines Fehlers mit dem Namen `argvus-todo-before-restore-….db` in `backups/sqlite/`, aktualisiert ältere Sicherungen auf das aktuelle Format und ersetzt die Daten. Geöffnete Fenster und Terminal-Oberflächen zeigen die wiederhergestellten Daten. Ohne `--yes` fragt der Befehl in einem Terminal nach einer Bestätigung und läuft ohne Terminal nicht.

Dieselbe Wiederherstellung ist in den Oberflächen verfügbar. Im Fenster öffnest du **Sicherungen und Export** (`b`): Die Liste zeigt jede Sicherung, und wenn du eine auswählst, wird vor der Wiederherstellung nachgefragt. **Aus Datei wiederherstellen…** öffnet einen Dateidialog. In der Terminal-Oberfläche drückst du `b`, wählst eine Sicherung mit Enter oder wählst **Aus Datei wiederherstellen…**, um einen Pfad einzugeben. In der Bestätigung hat **Abbrechen** zuerst den Fokus.

## JSON-Export und -Import

Der Export schreibt alle Projekte, Abschnitte und Aufgaben mit ihrer Reihenfolge, ihrem Erledigt-Status und ihren Daten in eine JSON-Datei, die du ohne ARGVUS TODO lesen kannst:

```bash
argvus-todo export-json                 # in backups/json/
argvus-todo export-json ~/todo.json     # an einen Pfad deiner Wahl
```

Du kannst auch auf der Sicherungsseite des Fensters **JSON exportieren** wählen (x in der Terminal-Oberfläche).

```bash
argvus-todo import-json FILE            # fragt nach einer Bestätigung
argvus-todo import-json FILE --yes      # importiert ohne Nachfrage
```

Der Import **ersetzt alle Daten** durch den Inhalt der Datei. Die Datei wird vorher vollständig geprüft; ist sie ungültig, ändert sich nichts. Jeder Abschnitt hat ein Feld `"collapsed"` (`true` oder `false`). Die Formatversion bleibt 1: Eine Datei ohne dieses Feld wird mit allen ausgeklappten Abschnitten importiert, und ältere Versionen ignorieren das Feld. Ist sie gültig, werden die aktuellen Daten zuerst als Sicherung `argvus-todo-before-import-….db` in `backups/sqlite/` gespeichert.

Fenster und Terminal-Oberfläche können auch exportieren und importieren. Auf der Seite **Sicherungen und Export** speichert **Als JSON exportieren** die Datei im Standardordner, **Als JSON exportieren nach…** fragt nach dem Ziel (Dateidialog im Fenster, Pfad in der Terminal-Oberfläche), und **JSON importieren…** ersetzt nach einer Bestätigung alle Daten durch die gewählte Datei. **Abbrechen** hat in der Bestätigung zuerst den Fokus.

## Auf einen anderen Computer umziehen

Kopiere den Ordner `~/.config/argvus/todo/` an dieselbe Stelle auf dem anderen Computer, oder kopiere nur `backups/json/` bzw. eine Exportdatei und nutze dort `import-json`. Die Kopie funktioniert auf einer anderen Linux-Installation, und ein Dotfiles-Repository kann sie mit deinen übrigen Einstellungen mitnehmen.

## Beschädigte Datenbank

Ist `data/argvus-todo.db` beschädigt oder keine ARGVUS-TODO-Datenbank, zeigen die Oberflächen einen Hinweis. Zur Wiederherstellung führe aus:

```bash
argvus-todo restore FILE
```

Die beschädigte Datei wird nicht gelöscht. Sie wird neben der Datenbank in `argvus-todo.db.damaged.<time>` umbenannt, und die Sicherung wird in eine neue Datenbank wiederhergestellt.

## Befehlsübersicht

| Befehl | Zweck |
|---|---|
| `argvus-todo` | Öffnet die durch Parameter oder Einstellungen gewählte Oberfläche |
| `argvus-todo --gui`, `--tui` | Öffnet das Fenster oder die Terminal-Oberfläche |
| `argvus-todo quick-add` | Öffnet das Overlay zum schnellen Hinzufügen |
| `argvus-todo backup` | Erstellt eine SQLite-Sicherung |
| `argvus-todo backups [--json]` | Listet die Sicherungen |
| `argvus-todo verify FILE` | Prüft eine SQLite-Sicherung |
| `argvus-todo restore FILE [--yes]` | Ersetzt die Daten durch eine Sicherung |
| `argvus-todo export-json [PATH]` | Exportiert nach JSON |
| `argvus-todo import-json FILE [--yes]` | Ersetzt die Daten durch einen JSON-Export |
| `argvus-todo --help`, `--version` | Hilfe und Version |

`argvus todo` führt dieselben Befehle aus, wenn das Paket `argvus` installiert ist.
