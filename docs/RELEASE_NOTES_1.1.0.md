# CSVcoder 1.1.0

CSVcoder 1.1.0 breidt de Decoded Grid uit met kolomfilters en verbeterde automatische kolombreedte.

## Nieuw

- Klik op een kolomkop en vul een waarde in om alleen rijen met die exacte celwaarde te tonen.
- De vergelijking is niet hoofdlettergevoelig.
- Eén filter is tegelijk actief; `Clear filter` herstelt alle rijen.
- De actieve kolom krijgt `[filter]` in de kop en de statusbalk toont waarde en rijtelling.
- Bestaande highlights blijven zichtbaar op de juiste bronrecords.
- PDF-export gebruikt de zichtbare, gefilterde rijen en behoudt hun highlights.
- Dubbelklik op een kolomscheiding om de breedte op de langste waarde in de volledige kolom af te stemmen.

## Vereisten

- Windows 10 of Windows 11.
- Geen installer, externe runtime of externe library nodig.
- `Microsoft Print to PDF` voor PDF-export.

## Integriteitscontrole

`CSVcoder.exe`

```text
SHA-256: 626C18B0A4F2BF5B1F59312CFDDC024BC1E0AD34F787DA41070C8485B383A58F
Size:    90112 bytes
```

Highlights en filters zijn visuele metadata en worden niet in het CSV-bestand opgeslagen.
