# Architecture — CSVcoder 1.1.0

CSVcoder is een 32-bit native Win32 GUI-app in pure FASM zonder CRT. Alleen Windows-systeemcomponenten worden gebruikt: RichEdit, Common Controls, CryptoAPI, common dialogs en WinINet.

De RichEdit-buffer is de canonieke documentrepresentatie. Bij omschakelen naar de grid wordt die buffer quote-aware geparseerd. Een verborgen volledige ListView bewaart alle records; de zichtbare ListView kan daardoor op één kolomwaarde worden gefilterd zonder verborgen rijen te verliezen. Zichtbare rijen bewaren hun oorspronkelijke rij-index in `lParam`, zodat highlights, celbewerkingen en PDF-export naar het juiste bronrecord blijven verwijzen. Een gridwijziging serialiseert alle cellen terug naar CSV, waarbij velden alleen worden gequote wanneer dat nodig is en quotes als `""` worden escaped.

De updatecheck is uitsluitend handmatig. Hij leest `version.json`, stuurt geen unieke identifier en voert niets uit.

Highlights in Raw CSV zijn RichEdit-achtergrondopmaak; highlights in Decoded Grid staan in een afzonderlijke kleurbuffer. Geen van beide wordt onderdeel van de CSV-data. `Remove highlight` wist alleen de actuele selectie/cel en `Remove all highlights` reset uitsluitend de actieve highlightbuffer.

PDF-export gebruikt de native Windows GDI-printer `Microsoft Print to PDF`. CSVcoder pagineert rijen en kolommen over A4 en tekent actieve grid-highlights mee.

Kolomfilters vergelijken de volledige celwaarde niet-hoofdlettergevoelig. Een klik op een kolomkop opent de filterdialoog; één filter is tegelijk actief. Dubbelklikken op een kolomscheiding meet de langste waarde in de volledige, ongefilterde kolom.
