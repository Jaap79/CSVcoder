# Changelog

## 1.1.0 - 2026-08-19

- Klikken op iedere kolomkop opent een exact-waardefilter voor die kolom.
- De grid toont alleen overeenkomende rijen; de kolomkop en statusbalk maken het actieve filter zichtbaar.
- Filtervergelijking is niet hoofdlettergevoelig en één filter is tegelijk actief.
- Bestaande highlights blijven gekoppeld aan de oorspronkelijke records bij toepassen en verwijderen van een filter.
- Celbewerkingen en PDF-export gebruiken de juiste bronrijen wanneer een filter actief is.
- Dubbelklikken op een kolomscheiding past de breedte voortaan aan de langste waarde in de volledige kolom aan.
- Filterdialoog en gefilterde grid gecontroleerd in light en dark mode.

## 1.0 - 2026-07-27

- Eerste stabiele publieke release.
- `Remove highlight` (`Ctrl+0`) toegevoegd voor de geselecteerde Raw-tekst of huidige gridcel.
- `Remove all highlights` toegevoegd voor alle markeringen in de actieve weergave.
- Beide verwijderacties staan onder Tools en in het rechtermuisknopmenu en wijzigen nooit de CSV-data.
- Versie-informatie, updatechecker, documentatie en executable gesynchroniseerd op CSVcoder 1.0.

## 0.1 alpha - 2026-07-27

- Build 0.1.0.5: kolomgerichte highlightregel toegevoegd voor cellen die een opgegeven waarde niet bevatten, inclusief vier kleuren en contextmenu.
- De kolomvergelijking is niet hoofdlettergevoelig en werkt in light en dark mode.

## 0.1 alpha - 2026-07-17

- Build 0.1.0.4: dezelfde highlightkleur opnieuw kiezen verwijdert de kleur zonder gegevens te wijzigen.
- Highlight All toegevoegd voor alle overeenkomsten in Raw CSV en alle overeenkomende cellen in Decoded Grid.
- PDF-export van Decoded Grid toegevoegd, met highlightkleuren en automatische rij- en kolompaginering op A4.
- Build 0.1.0.3: highlight in Raw CSV en Decoded Grid, inclusief kleurkeuze onder Tools en de rechtermuisknop.
- Gescheiden zoekfuncties voor Raw CSV en Decoded Grid; grid-search markeert de gevonden cel.
- Dubbelklikken op een kolomscheiding past de breedte aan de kolomkop aan.
- Build 0.1.0.2: dark-mode voorgrondkleur blijft correct na openen en bij Raw CSV.
- Delimiterkeuze toegevoegd voor komma, puntkomma, tab en een vrij gekozen enkel teken.
- Horizontaal muiswiel en Shift+wheel toegevoegd voor raw editor en grid.
- Highlightkleuren hersteld en fonts uit ByteForge toegevoegd.
- Menu-accesskeys en zichtbare Ctrl-sneltoetsen uitgebreid.
- Build 0.1.0.1: updatechecker hersteld; de FASM JSON-keyvergelijking gebruikte de verkeerde bytevolgorde.
- Updatefallback verwijst nu naar de repository zolang er nog geen GitHub Release bestaat.
- Eerste zelfstandige CSVcoder-release.
- Raw editor en quote-aware decoded grid.
- Gridcelbewerking met round-trip naar geldige CSV.
- Dark mode, word wrap, find/replace en vier highlightkleuren.
- MD5/SHA-256 en handmatige updatecheck.
- UTF-8 en UTF-16 BOM-detectie en behoud bij opslaan.
