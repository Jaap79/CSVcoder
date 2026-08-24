# CSVcoder

CSVcoder is een compacte native Windows CSV-viewer/editor in pure FASM. De applicatie gebruikt alleen Win32-systeem-DLL's en levert één zelfstandige executable op.

> Huidige versie: **CSVcoder 1.1.0**.

Download de portable executable via [GitHub Releases](https://github.com/Jaap79/CSVcoder/releases/latest). Installatie is niet nodig.

## Functies

- Raw CSV-editor en direct gedecodeerde tabelweergave.
- Selecteerbare delimiter: komma, puntkomma, tab of één vrij gekozen Unicode-teken.
- RFC 4180-achtige parser: quoted fields, escaped quotes, komma's en regeleinden binnen quoted fields.
- Bewerken van tabelcellen via dubbelklik; de raw CSV wordt direct opnieuw opgebouwd.
- Exact, niet-hoofdlettergevoelig filteren op iedere kolom door op de kolomkop te klikken; bestaande highlights blijven aan de oorspronkelijke records gekoppeld.
- Dubbelklikken op een kolomscheiding past de breedte aan de langste waarde in de volledige kolom aan.
- New, Open, Save, Save As en Exit.
- Afzonderlijk zoeken in Raw CSV of Decoded Grid; grid-search wijst de gevonden cel aan.
- Replace in raw CSV en highlights in rood, oranje, geel en groen via Tools of rechtermuisknop; dezelfde kleur opnieuw kiezen verwijdert alleen de markering.
- Highlight All markeert of demarkeert alle overeenkomsten in Raw CSV of alle overeenkomende cellen in Decoded Grid.
- Kolomregel in Decoded Grid: markeer met een gekozen kleur alle cellen in de geselecteerde kolom die een opgegeven waarde niet bevatten.
- Verwijder de markering van de huidige selectie/cel of verwijder alle markeringen, zonder CSV-data te wijzigen.
- PDF-export van Decoded Grid met Unicode-tekst, highlightkleuren en automatische paginering over A4-pagina's.
- Dark mode en Word Wrap.
- Fontkeuze: Courier New, Segoe UI, Georgia en Consolas.
- MD5- en SHA-256-checksums van het bestand of de actuele, nog niet opgeslagen editorbuffer.
- Handmatige updatecheck; geen startup-request en geen telemetry.
- UTF-8 (met/zonder BOM) en UTF-16LE/BE BOM bij openen; opslaan behoudt het gedetecteerde formaat.

## Build

```powershell
.\scripts\build.ps1
```

Standaard wordt `C:\LOOT\FASM\FASM.EXE` gebruikt. Een ander pad kan met `-FasmPath` worden opgegeven.

## Systeemvereisten

- Windows 10 of Windows 11.
- Geen runtime, installer of externe library nodig.
- Voor PDF-export moet de Windows-printer `Microsoft Print to PDF` beschikbaar zijn.

## Gebruik

- `View -> Raw CSV` toont de teksteditor.
- `View -> Decoded Grid` parseert de actuele editorinhoud en toont kolommen en rijen.
- `View -> Delimiter` bepaalt welk teken bij parsen én opslaan wordt gebruikt.
- Dubbelklik een gridcel om deze te wijzigen; Enter commit, Escape annuleert.
- Klik een kolomkop om één actief exact-waardefilter in te stellen of te verwijderen. De statusbalk toont de filterwaarde en het aantal zichtbare rijen.
- Dubbelklik een kolomscheiding om de breedte aan de langste waarde in de volledige kolom aan te passen, ook wanneer een filter actief is.
- Horizontaal scrollen werkt met een horizontaal muiswiel of Shift+muiswiel.
- Selecteer of rechtsklik een gridcel en kies `Tools -> Highlight -> Column cells not containing...`; de vergelijking is niet hoofdlettergevoelig.
- `Ctrl+0` verwijdert de markering van de geselecteerde Raw-tekst of huidige gridcel.
- `Tools -> Highlight -> Remove all highlights` verwijdert alle markeringen uit de actieve weergave.
- `File -> Export Grid as PDF` is alleen beschikbaar in Decoded Grid en gebruikt de Windows-printer `Microsoft Print to PDF`.
- De eerste CSV-record wordt als kolomkop gebruikt. Ontbrekende of lege koppen krijgen een generieke naam.

## Belangrijke sneltoetsen

| Actie | Sneltoets |
|---|---|
| New / Open / Save / Save As | `Ctrl+N` / `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` |
| Find Raw / Find Grid / Replace | `Ctrl+F` / `Ctrl+Shift+F` / `Ctrl+H` |
| Raw CSV / Decoded Grid | `Ctrl+R` / `Ctrl+G` |
| Highlight rood/oranje/geel/groen | `Ctrl+1` / `Ctrl+2` / `Ctrl+3` / `Ctrl+4` |
| Remove highlight | `Ctrl+0` |
| Dark Mode / Word Wrap | `Ctrl+D` / `Ctrl+W` |
| Checksum / Updatecheck | `Ctrl+K` / `Ctrl+U` |

## Grenzen en gedrag

- De gridweergave ondersteunt maximaal 256 kolommen.
- Een weergegeven gridcel is begrensd op 4095 UTF-16-tekens.
- Highlights zijn visuele metadata: ze wijzigen het CSV-bestand niet en worden niet in CSV opgeslagen.
- Maak bij belangrijke bestanden zoals altijd eerst een reservekopie.

## Privacy en beveiliging

CSVcoder bevat geen telemetry en maakt alleen bij een handmatige updatecheck verbinding met GitHub. Zie [SECURITY.md](SECURITY.md) voor het melden van kwetsbaarheden.

CSVcoder is een apart project; er is geen runtime-afhankelijkheid op ByteForge.
