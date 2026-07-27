# CSVcoder 1.0

CSVcoder 1.0 is de eerste stabiele publieke release van de compacte native Windows CSV-viewer/editor.

## Belangrijkste functies

- Raw CSV-editor en direct gedecodeerde gridweergave.
- Quote-aware CSV-parser en keuze uit komma, puntkomma, tab of een eigen delimiter.
- Bewerken van gridcellen met geldige round-trip naar CSV.
- Afzonderlijk zoeken in Raw en Grid, Replace in Raw en vier highlightkleuren.
- Highlight All en kolomregels voor cellen die een opgegeven waarde niet bevatten.
- `Remove highlight` en `Remove all highlights`, zonder CSV-data te wijzigen.
- Dark mode, Word Wrap, fontkeuze en horizontaal scrollen.
- PDF-export van de Grid inclusief highlights en A4-paginering.
- MD5- en SHA-256-checksums.
- UTF-8 en UTF-16 BOM-detectie en behoud bij opslaan.
- Handmatige updatecheck zonder telemetry.

## Download

Download `CSVcoder.exe` bij de assets van de GitHub Release. De applicatie is portable en heeft geen installer of externe runtime nodig.

## Integriteitscontrole

`CSVcoder.exe`

```text
SHA-256: F3790B757286573C06AFFB6A69FDF08F17390867C811F6F31B93E9BBD1B07589
Size:    87040 bytes
```

## Vereisten

- Windows 10 of Windows 11.
- `Microsoft Print to PDF` voor PDF-export.

Highlights zijn visuele metadata en worden niet in het CSV-bestand opgeslagen.
