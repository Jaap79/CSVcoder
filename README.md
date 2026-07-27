# CSVcoder

CSVcoder is een compacte native Windows CSV-viewer/editor in pure FASM. De applicatie gebruikt alleen Win32-systeem-DLL's en levert één zelfstandige executable op.

> Huidige status: **0.1 alpha**. Bedoeld om vroeg te testen; maak een kopie van belangrijke CSV-bestanden voordat je ze overschrijft.

## Functies

- Raw CSV-editor en direct gedecodeerde tabelweergave.
- Selecteerbare delimiter: komma, puntkomma, tab of één vrij gekozen Unicode-teken.
- RFC 4180-achtige parser: quoted fields, escaped quotes, komma's en regeleinden binnen quoted fields.
- Bewerken van tabelcellen via dubbelklik; de raw CSV wordt direct opnieuw opgebouwd.
- New, Open, Save, Save As en Exit.
- Afzonderlijk zoeken in Raw CSV of Decoded Grid; grid-search wijst de gevonden cel aan.
- Replace in raw CSV en highlights in rood, oranje, geel en groen via Tools of rechtermuisknop; dezelfde kleur opnieuw kiezen verwijdert alleen de markering.
- Highlight All markeert of demarkeert alle overeenkomsten in Raw CSV of alle overeenkomende cellen in Decoded Grid.
- Kolomregel in Decoded Grid: markeer met een gekozen kleur alle cellen in de geselecteerde kolom die een opgegeven waarde niet bevatten.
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

## Gebruik

- `View -> Raw CSV` toont de teksteditor.
- `View -> Decoded Grid` parseert de actuele editorinhoud en toont kolommen en rijen.
- `View -> Delimiter` bepaalt welk teken bij parsen én opslaan wordt gebruikt.
- Dubbelklik een gridcel om deze te wijzigen; Enter commit, Escape annuleert.
- Dubbelklik een kolomscheiding om de breedte aan de kolomkop aan te passen.
- Horizontaal scrollen werkt met een horizontaal muiswiel of Shift+muiswiel.
- Selecteer of rechtsklik een gridcel en kies `Tools -> Highlight -> Column cells not containing...`; de vergelijking is niet hoofdlettergevoelig.
- `File -> Export Grid as PDF` is alleen beschikbaar in Decoded Grid en gebruikt de Windows-printer `Microsoft Print to PDF`.
- De eerste CSV-record wordt als kolomkop gebruikt. Ontbrekende of lege koppen krijgen een generieke naam.

CSVcoder is een apart project; er is geen runtime-afhankelijkheid op ByteForge.
