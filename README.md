# SaarOSS Arbeitszeit

**Für Windows 10 und 11 · x64 · Version 1.1.1 · Deutsch**

Wie viele Stunden hast du in der Werkstatt gearbeitet, wie viele beim Kunden und wie weit bist du dafür gefahren? SaarOSS Arbeitszeit erfasst jeden Einsatz einzeln. Für deinen Nachweis wählst du den Zeitraum und die Firma aus und speicherst das Ergebnis als PDF.

**[Windows-Paket herunterladen](https://github.com/MichaelNicola68/SaarOSS-Arbeitszeit/releases/tag/v1.1.1)** · [Bebilderte Anleitung](SaarOSS-Arbeitszeit-1.1.1-Anleitung.pdf) · [PDF-Musternachweis](Muster-Arbeitszeitnachweis.pdf) · [Artikel mit Praxisbeispiel](Artikel.md)

![Zeiterfassung mit einem neuen Einsatz und der Verteilung der Monatsstunden](Zeiterfassung.png)

## In drei Schritten zum Nachweis

1. **Installieren und einrichten.** Lade unter [Releases](https://github.com/MichaelNicola68/SaarOSS-Arbeitszeit/releases/tag/v1.1.1) die Datei `SaarOSS-Arbeitszeit-1.1.1-Windows-x64.zip` herunter. Entpacke sie vollständig und öffne die enthaltene MSI-Datei. Der Installer ist nicht digital signiert. Beim ersten Start kannst du deinen Namen und deine Anschrift für die PDF eintragen.
2. **Einsätze eintragen.** Gib Firma oder Arbeitsplatz, Datum, Beginn, Ende und Pausenminuten ein. Die gefahrene Gesamtstrecke und eine Notiz sind optional. Mit **Strg+S** speicherst du. Bei einem Wechsel des Arbeitsorts legst du einen weiteren Eintrag an.
3. **Auswerten und drucken.** Wähle unter **Auswertung** Zeitraum und Arbeitsplatz. **PDF & Drucken** erstellt den A4-Nachweis. Im PDF-Programm druckst du ihn mit **Strg+P**. Für Tabellen gibt es einen CSV-Export mit Nettominuten und Dezimalstunden.

![Auswertung für drei Arbeitsplätze mit Stunden, Pausen und Kilometern](Auswertung.png)

## So rechnet die App

- 08:00 bis 16:30 Uhr mit 30 Minuten Pause ergeben **8 Stunden** Arbeitszeit. Überschneidungen werden auch zwischen verschiedenen Firmen erkannt.
- Für 12,4 km je Richtung trägst du **24,8 km** ein. Leer bedeutet „keine Angabe“, eine Null bedeutet „keine Fahrt“.
- Nachtschichten zählen zum Startdatum. Bei einem früheren Ende bestätigst du den Folgetag. Es gelten die eingegebenen Uhrzeiten ohne automatische Sommerzeitkorrektur.

<details>
<summary>Weitere Bilder zu Arbeitsplätzen, Profil und Sicherungen</summary>

![Arbeitsplätze verwalten](Arbeitsplaetze.png)

![Absender für den Nachweis eintragen](Profil.png)

![Sicherungen erstellen und wiederherstellen](Sicherungen.png)

</details>

Alle Abbildungen enthalten erfundene Beispieldaten.

## Daten, Update und Wiederherstellung

Die App speichert die Daten für eine Person je Windows-Konto unter `%LOCALAPPDATA%\SaarOSS\Arbeitszeit`. Profildaten, Zeiten und Sicherungen liegen unverschlüsselt auf dem PC. Prüfe vor dem Weitergeben einer PDF die Kontaktdaten und Notizen.

Vor dem Update unter **Sicherungen → Sichern** eine externe Kopie anlegen. Schließe die App und öffne die neue MSI im selben Windows-Konto. Die letzten 30 lokalen Stände ergänzen die externe Sicherung. **Wiederherstellen** ersetzt nach Bestätigung den gesamten Datenbestand einschließlich Profil. Der bisherige Stand wird zuvor gesichert.

Version 1.1.1 liest ältere Sicherungen. Für Daten mit Kilometerangaben brauchst du mindestens Version 1.1.0. Weitere Hinweise zur Rückkehr zu Version 1.0.0 findest du in der [Textanleitung](Anleitung.txt).

## Download prüfen

Führe in PowerShell im Downloadordner diesen Befehl aus und vergleiche den Wert mit der Prüfsummendatei aus dem Release.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath ".\SaarOSS-Arbeitszeit-1.1.1-Windows-x64.zip"
```

SHA-256 des Windows-Pakets für Version 1.1.1

```text
6ec9df6b34ade856ddcc495d8adf0f397535bd5374334c12b2bf876204b80bdc
```

## Selbst bauen

Die Benutzeroberfläche verwendet Rust, Win32 und GDI+. Für den Build unter Windows x64 wurden PowerShell 7, Rust GNU 1.101.0 mit dem Ziel `x86_64-pc-windows-gnu` und `rust-lld.exe`, WiX 7.0.1 sowie `WixToolset.UI.wixext` 7.0.1 verwendet. Stelle sicher, dass `rustc.exe` und `wix` im Suchpfad liegen.

Starte im Quellcodeordner in PowerShell 7 den folgenden Befehl.

```powershell
.\Bauen.ps1
```

Das Skript erzeugt einen neuen Build-Ordner, erstellt die Ressourcen, führt 20 Tests aus und baut die Anwendung und das MSI-Paket. Die Tests stehen in [tests.rs](tests.rs).

## Projekt

| | |
|---|---|
| Hersteller | [SaarOSS.de](https://www.saaross.de/) – Michael Nicola |
| Programmiert von | ChatGPT (OpenAI) |
| Lizenz | [GPL-3.0 Open Source](COPYING.txt) |
| Rust-Standardbibliothek | [Lizenzhinweise](COPYRIGHT-library.html) |

