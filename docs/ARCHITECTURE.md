# Architecture

CSVcoder is een 32-bit native Win32 GUI-app in pure FASM zonder CRT. Alleen Windows-systeemcomponenten worden gebruikt: RichEdit, Common Controls, CryptoAPI, common dialogs en WinINet.

De RichEdit-buffer is de canonieke documentrepresentatie. Bij omschakelen naar de grid wordt die buffer quote-aware geparseerd. Een gridwijziging serialiseert alle cellen terug naar CSV, waarbij velden alleen worden gequote wanneer dat nodig is en quotes als `""` worden escaped.

De updatecheck is uitsluitend handmatig. Hij leest `version.json`, stuurt geen unieke identifier en voert niets uit.
