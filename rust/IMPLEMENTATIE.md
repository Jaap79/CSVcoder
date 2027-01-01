# Implementatie — CSVcoder Rust-refactor

Gebouwd volgens `planning/PLAN.md`, `debug/DEBUG-RAPPORT.md` en
`ux/UX-ONTWERP.md`. Versie `2.0.0-alpha.2`. Niet gepusht, geen PR.

## Wat er staat

Cargo-workspace in `rust/` met twee crates:

- `crates/csvcoder-core` (~2.100 regels + 638 regels tests): parser met
  veld-spans en begrensde diagnostics, documentmodel (raw canoniek),
  encoding (UTF-8 ±BOM, UTF-16LE/BE BOM), splice-celbewerking,
  filter/zoek/vervang/highlight/kolomregel-logica, MD5+SHA-256,
  eigen PDF-writer, versieparser. Geen GUI, geen netwerk,
  `#![forbid(unsafe_code)]`, clippy `unwrap_used/expect_used/panic`
  als warn (schoon buiten tests).
- `crates/csvcoder-app` (~4.450 regels): eframe/egui 0.38.1 (glow),
  eigen gevirtualiseerde grid, raw-editor, bovenbalk/contextstrook/
  statusbalk volgens UX-ontwerp met exacte palet-hexwaarden, rfd-
  dialogen, achtergrondjobs met voortgang/annuleren, handmatige
  updatecheck achter feature `update-check` (default aan).

## Keuzes en afwijkingen van plan/UX, met reden

1. **Versies geverifieerd op crates.io**: egui/eframe 0.38.1 en rfd
   0.18.0 klopten met het plan; md-5 en sha2 zijn inmiddels 0.11
   (plan: 0.10), ureq 3.6.1. egui exact gepind (`=0.38.1`).
2. **Eigen grid in plaats van egui_extras TableBuilder** — de
   aanbeveling uit UX §11.2 (selectie, toetsenbord, dubbelklik-autofit,
   sticky rijnummer-gutter). `egui_extras` is daarom geen dependency.
3. **PDF: eigen writer, geen printpdf** (plan §3.5-spike beslist op
   criteria): DejaVu Sans ingebed als CIDFontType2/Identity-H met
   ToUnicode-CMap (tekst kopieerbaar, geverifieerd met pdftotext),
   Flate-compressie via flate2 (pure-Rust backend), A4 landscape,
   paginering over rijen én kolommen, kop herhaald, highlightvullingen.
   Font + licentie in `crates/csvcoder-core/assets/`
   (DejaVuSans.ttf 742 KB, Bitstream Vera/DejaVu-licentie; sinds de
   PR-voorbereiding als base64-tekst `DejaVuSans.ttf.b64`, zie onder).
   Beperking: glyphs buiten DejaVu-dekking (o.a. CJK, emoji) tonen als
   .notdef-box; Latijn/Grieks/Cyrillisch/€/accenten werken.
4. **Updatecheck via ureq + native-tls** in plaats van rustls/aws-lc:
   aws-lc-sys breekt `cargo check --target x86_64-pc-windows-gnu`
   zonder mingw én vraagt NASM/CMake op MSVC. native-tls gebruikt
   Schannel op Windows (geen extra buildtools) en OpenSSL op Linux.
   Alleen handmatig, 5 s timeout, 64 KB response-cap, geen identifiers.
   `--no-default-features` bouwt zonder netwerkcode en biedt dan een
   "open release page"-knop.
5. **Release-profiel: thin LTO + 4 codegen-units** in plaats van
   fat/1 (plan): fat-LTO-link duurde >10 min op de 1,5-CPU-VM;
   thin is vrijwel even klein en veel sneller te bouwen.
6. **Raw-editor trappenplan**: highlights in Raw tot 1 MB, banner
   boven 5 MB, read-only preview (eerste 500 KB) boven 8 MB in plaats
   van een bevroren TextEdit. Grid + opslaan gebruiken altijd alles.
   Eigen gevirtualiseerde raw-editor (trap 2) is uitgesteld.
7. **Word wrap alleen in Raw** (UX-terugvaloptie §5.12); gridcellen
   kappen af met … + tooltip. Grid-undo is wél geïmplementeerd
   (celbewerking + replace, Ctrl+Z/Y); typen in Raw gebruikt egui's
   eigen undo.
8. **Filter/kolomregel als venster** verankerd aan de kop resp.
   gecentreerd, in plaats van een echte popover (egui heeft geen
   focus-trap-popovers; gedrag en live tellers zijn gelijk).
9. **Zoeken case-insensitive met Aa-toggle** (UX-voorstel §5.5),
   grid-zoeken over zichtbare rijen bij actief filter.
10. **Instellingen via eframe-storage** (thema/font/wrap/delimiter/
    venstergrootte) in plaats van eigen key=value-bestand; geen
    documentdata, geen recente bestanden.
11. **Icoon** zelf gegenereerd (64×64, PNG-in-ICO), sinds de
    PR-voorbereiding als base64-tekst in
    `crates/csvcoder-app/assets/icon.ico.b64`; `build.rs` decodeert
    dat naar `OUT_DIR/icon.ico` en embedt icoon +
    versie-info op Windows en slaat netjes over als de resource
    compiler ontbreekt (cross-check zonder mingw).

## Debug-bevindingen → structurele fixes

- Replace All oneindige lus: één doorgang over het origineel, nooit
  herzoeken/wrappen, lege naald geweigerd; regressietests `,`→`, ` en
  `ab`→`a` op `abb` (bevinding 1).
- Alles synchroon per cel: span-model + gevirtualiseerde grid (alleen
  zichtbare cellen), filter als indexvector, parse >5 MB / checksum /
  PDF / update op achtergrondthread met annuleren; filter/zoeken/
  kolomregel synchroon maar gemeten snel (zie cijfers) (2, 3, 5, 6, 7).
- Heap-overflow serialisatie ragged rows: splice op veld-span,
  groeiende buffers, regressietest ragged + 300 kolommen (4, 9).
- Stille afkapping 256/4095: alleen weergavegrens met banner/tooltip,
  opslaan verliest nooit data; test met 300 kolommen + cel van
  10.000 tekens (9).
- Mislukte Open + Ctrl+S: pad/document pas committen na geslaagde
  load, annuleren verandert niets, atomisch opslaan (temp+fsync+
  rename), dirty alleen uit na geslaagde write; test dekt dit (11).
- UTF-16BE leeg: iterator-decode/encode, regressietest BOM-only (13).
- Update-JSON overloop: begrensde tolerante parser met tests (14).
- NUL/ongeldige UTF-8/stray quote: diagnostics + waarschuwing, geen
  truncatie of stil vervangen zonder melding (10).
- Delimiter gevalideerde `char` (niet `"`, CR/LF, NUL), multi-byte
  Unicode werkt (emoji-test) (10).

## Testresultaten (echt gedraaid, 2027-01-01, Linux-VM)

- `cargo test`: **36 geslaagd, 0 gefaald** — 32 core-integratietests
  (parser-randgevallen, encodings/BOM incl. leeg UTF-16BE, splice
  round-trip byte-identiek, replace-regressies, filter/highlight/
  kolomregel, checksum-vectoren, PDF-structuur, fuzz-achtig:
  10.000 willekeurige invoeren × 3 delimiters + willekeurige bytes
  zonder panic/hang, splice-isolatie property 500 gevallen, perf)
  + 4 headless UI-tests (echte egui-frames: lege staat, grid, raw,
  light/dark, alle dialogen, zoeken, filter→highlight→edit→undo/redo,
  100k-rijen grid).
- Perf (release, 100k × 20, 8,7 MB): **parse ~61–89 ms, filter
  ~2,2 ms, zoeken ~5,9 ms** (ASCII fast-path; eerste meting zonder
  was 101 ms). Ruim onder de plan-drempels (1 s / 200 ms).
- `cargo fmt --all --check`: schoon. `cargo clippy --all-targets`:
  **0 warnings** (twee gemotiveerde `allow(needless_range_loop)` waar
  de kolomindex meerdere arrays adresseert).
- `cargo build --release`: geslaagd; Linux-binary **17 MB** gestript
  (incl. X11+Wayland+AccessKit; Windows-build naar verwachting
  kleiner, ongetest). Volledige release-build duurde 12 min op de
  1,5-CPU-VM, vooral dependency-compilatie.
- `cargo check --target x86_64-pc-windows-gnu`: **geslaagd**
  (winresource-stap overgeslagen met warning: geen mingw/resource
  compiler in de VM; linken is hier niet mogelijk, MSVC-build is de
  release-route; de CI-workflow is bij de PR-voorbereiding verhuisd
  naar repo-root `.github/workflows/rust-ci.yml` met
  `working-directory: rust`).
- `cargo check --no-default-features`: geslaagd, 0 warnings.
- PDF handmatig geverifieerd: `cargo run -p csvcoder-core --example
  pdf_demo` → 2 pagina's A4 landscape, highlight zichtbaar,
  `pdftotext` levert correcte Unicode-tekst (éè, €), render bekeken
  via pdftoppm.

## Niet geverifieerd / eerlijke beperkingen

- **GUI niet visueel gedraaid**: de VM mist `libxkbcommon-x11` en een
  Wayland-compositor, dus het venster start hier niet (panic in
  xkbcommon-dl bij opstarten onder Xvfb). Bewijs is: compileert,
  clippy-schoon, headless frames renderen alle schermen/dialogen.
  Eerste echte visuele controle moet op Windows (primair doel) of een
  Linux-desktop gebeuren: layout, glow-renderer, native dialogen,
  systeemfonts, drag-&-drop, sneltoetsen in de praktijk.
- Windows-MSVC-build en .exe-gedrag ongetest (geen Windows hier);
  windows-gnu check is het bewijs dat de code voor Windows compileert.
- Updatecheck niet tegen de echte GitHub-URL gedraaid (geen netwerk-
  actie zonder noodzaak); parser + vergelijking zijn unit-getest.
- Uitgesteld zoals afgesproken: recente bestanden, sorteren,
  multi-filter, legacy-codepages, grid-word-wrap, trap-2 raw-editor,
  sessieherstel. Zie README "Deferred".

## Fix-ronde na onafhankelijke QA (2027-01-01)

QA-rapport (`qa/QA-RAPPORT.md`): 154 PASS / 17 FAIL, 3 blockers.
Alle blockers en majors gefixt, minors grotendeels; per bevinding:

- **B1 undo na raw-bewerking** — gefixt, twee lagen: typen in Raw
  invalideert grid-undo/redo-stack (`note_raw_edited`, met melding);
  undo/redo verifieert dat de huidige tekst op de entry-range nog
  exact `new_text`/`old_text` is en weigert anders netjes (stacks
  gewist, waarschuwing, niets gewijzigd). Replace wist oudere
  undo-entries (alleen de replace zelf blijft undoable). Tests:
  QA-reproductie + handgeplante stale entry.
- **B2 async open/cancel** — gefixt: elke job heeft een generatie-id
  (`start_job`/`cancel_job`); `poll_jobs` installeert alleen als het
  id nog actief is, dus cancel/supersede maakt late completions
  onschadelijk voor open/parse/checksum/update/PDF. Workers checken
  de cancel-vlag vóór verzenden en vóór de PDF-write
  (`write_if_not_cancelled`). Async open installeert niet als het
  huidige document intussen dirty werd (waarschuwing, opnieuw openen
  om te wisselen). Synchrone open/New annuleert een lopende job.
  Tests: cancel-then-complete, supersede, dirty-guard, PDF-cancel.
- **B3 grid-zoeken tweede cel** — gefixt: staplogica herschreven
  (vers = startcel eerst, daarna stappen; na cel = eerst stappen,
  wrap bezoekt startcel als laatste). Test: naald in elke positie
  van 2×3, vers vooruit/achteruit, wrap, QA-reproductie.
- **M1 Raw Highlight All kwadratisch** — gefixt: lineaire merge in
  core (`RawHighlights::toggle_all`, twee-pointer). Gemeten release:
  200k voorkomens aan 5,0 ms / uit 3,2 ms via app-pad (was ~7,5 s
  check + minuten toggle-off). Layout blijft begrensd door de
  1 MB raw-highlightlimiet.
- **M2 highlights verschuiven na raw-edit** — eerlijke strategie,
  geen stille verschuiving: structurele raw-edit/replace/undo
  (delimiter/newline/quote in oud of nieuw) wist grid-highlights +
  selectie met melding; niet-structureel typen in een cel behoudt ze.
  Echte reconciliatie op recordinhoud is bewust niet gebouwd:
  wissen-met-melding is voorspelbaar en kan nooit verkeerd markeren.
- **M3 Ctrl+S vernietigt ongeldige bytes** — gefixt op app- én
  core-niveau: ongewijzigd document wordt nooit herschreven
  (no-op met melding; core `save_to` naar eigen pad is no-op),
  bewerkt lossy document vraagt bevestiging
  (`ConfirmLossySave`, core weigert zonder
  `save_to_lossy_confirmed`). Waarschuwingstekst verduidelijkt.
- **M4 256-grens lekt** — gefixt: zoeken/tellen/Highlight All/PDF
  over álle kolommen (PDF pagineert al over kolommen; dialoog meldt
  het bij >256). Gevonden cel voorbij 256 geeft een melding.
  256 blijft puur weergavegrens in de Grid.
- **M5 stale raw-preview** — gefixt: preview bewaart de
  documentgeneratie en ververst bij documentwissel én elke edit
  (`ensure_raw_preview`); reset wist hem.
- **M6 atomic save** — gefixt: korte onvoorspelbare tempnaam +
  `create_new` (O_EXCL, geen voorspelbaar symlink volgen),
  permissies van bestaand bestand overgenomen (Unix-mode vanaf
  creatie, read-only-vlag na schrijven), symlink-doel gevolgd en
  link behouden, dangling symlink = nette fout, 254-tekens naam
  werkt, directory-fsync op Unix. Niet opgelost/gedocumenteerd:
  Windows-ACL's voorbij read-only en hardlinks worden niet behouden
  (rename-semantiek; ACL-kopie vraagt security-descriptor-API's).
- **M7 geheugenversterking** — gemitigeerd met bevestiging:
  `estimate_parse_load` schat velden/records/tabelbytes vóór parse;
  bevestiging (`ConfirmLargeOpen`, huidig document onaangeroerd bij
  cancel) bij >5M geschatte velden én <4 bytes/veld (10 MB komma's
  vraagt; 500k×20 normaal groot vraagt niet) of >1 GB geschatte
  tabellen. Banner boven 100 MB. Geen harde veld-cap: wie bevestigt,
  kan nog steeds OOM'en op een extreem bestand; de schatting telt
  delimiters in quotes mee (bovengrens, kan onterecht vragen).
  Raw-paste die pas ná openen extreme dichtheid maakt, vraagt niet
  opnieuw (parse is dan wel annuleerbaar).
- **M8 updatecheck prerelease** — gefixt: volledige semver-
  precedentie (alpha.2 > alpha.1, alpha.10 > alpha.9, build-metadata
  genegeerd incl. hyphen erin). Tests toegevoegd.
- **Minors gefixt**: m1 serialize trailing leeg record (QA-fuzz
  serialize-mismatches 169 → 0); m2 core-API bounds (splice-kolomcap
  65.535, stale tabel → None zonder mutatie, 0-kolommen zoeken geen
  panic); m3 `set_all` herstelt invariant; m4 case-folding consistent
  (contextuele eind-sigma + İ-expansie in `find_all`, ß≠ss bewust
  gedocumenteerd + tests); m5 PDF cellen buiten headers met generieke
  kop, titel afgekapt op paginabreedte, kolombreedte-steekproef over
  alle rijen, compress-fallback zonder FlateDecode-leugen,
  rij-major kolompaginering, CJK-waarschuwing in exportdialoog;
  m6 UTF-32LE/BE-BOM correct gedecodeerd, onafgesloten versie-string
  geweigerd; m7 rechtsklikmenu in Raw, cel-editor selecteert tekst,
  statusbalk "Not saved yet", info+waarschuwing tegelijk zichtbaar,
  checksum-tekst klopt voor beide bronnen; perf-notities: filter-/
  kolomregel-tellers en puntkomma-scan gecached, grid-zoekcache-
  sleutel bevat het filter.
- **Bewust laten liggen, met reden**: PDF "Open folder"/"Try again"
  (m7, ongetest padconstructie per OS; succes-/foutmelding bestaat);
  kopcellen alleen via Raw bewerken (m7, UX-keuze, geen datarisico);
  custom delimiter één `char`, geen grapheme (m7, parser-model);
  UTF-16 zonder BOM raden (m6, misdetectierisico; NUL-waarschuwing
  blijft); PDF font-subsetting / 420 KB minimum en binary-grootte
  17 MB (m5/m8, release-hygiëne, geen correctheidsrisico);
  icoonresoluties, `cargo audit` in CI, Windows-tests in CI (m8,
  buiten deze codefix; CI-workflow ongewijzigd); echte
  highlight-reconciliatie (zie M2); Windows-ACL/hardlink (zie M6).

Testcijfers na fix-ronde: `cargo test` **60 geslaagd** (45 core +
15 headless UI; was 36), clippy `--all-targets --all-features
-D warnings` schoon, fmt schoon. QA-harnas opnieuw: **169 PASS /
2 FAIL / 22 INFO** (was 154/17/22) — beide resterende FAILs zijn
checks die het oude gedrag als verwachting vastlegden:
`version.parse_unterminated` verwacht nog `Some("2.0")` (nu bewust
`None`, m6) en `save.invalid_utf8_noedit_unchanged` vergelijkt
`bytes_to_save()` met de originele bytes (de guard zit op
save-niveau: ongewijzigd saven schrijft niets, zie M3; originele
bytes bewaren in het document zou het geheugen van grote bestanden
verdubbelen). QA-fuzz 60k: geen panic/hang, serialize-mismatches 0.
QA-perf onveranderd (parse 37–39 ms claim-replica).
Versienummer bewust niet verhoogd; klaar voor alpha.2-bump door
coördinator (updatecheck ziet die nu ook echt).

## PR-voorbereiding: assets als base64-tekst + workflows (2027-01-01)

De GitHub-snapshot-push accepteert alleen UTF-8-tekstbestanden, dus
de twee binaries zijn nu base64-tekst (76 tekens per regel) en de
hele `rust/`-boom is plain UTF-8:

- `crates/csvcoder-core/assets/DejaVuSans.ttf.b64` — `pdf.rs` leest
  hem met `include_str!` en decodeert éénmalig (OnceLock) met de
  eigen decoder in `crates/csvcoder-core/src/base64.rs` (RFC 4648,
  whitespace genegeerd, foute padding/tekens = nette fout, geen
  panic). Geen nieuwe dependency. `Ttf` houdt nu een `&[u8]`-referentie
  naar de gedecodeerde bytes; PDF-gedrag verder identiek.
- `crates/csvcoder-app/assets/icon.ico.b64` — `build.rs` decodeert
  (kopie van dezelfde decoder; build scripts kunnen core niet
  gebruiken) naar `OUT_DIR/icon.ico` en geeft dat pad aan
  winresource. Net zo tolerant als voorheen: ontbrekende resource
  compiler of asset breekt `cargo check` niet, alleen een warning.
- Regenereren na vervangen van een asset:
  `base64 -w 76 DejaVuSans.ttf > crates/csvcoder-core/assets/DejaVuSans.ttf.b64`
  resp. `base64 -w 76 icon.ico > crates/csvcoder-app/assets/icon.ico.b64`
  (macOS: `base64 -b 76 -i <bestand> -o <bestand>.b64`).
- Byte-identiek bewezen (sha256 origineel = gedecodeerd):
  DejaVuSans.ttf (759.720 bytes)
  `ae7b7855e115a5966d8b1b3f80f254ccc117ec86f9965e202ee2940453837280`,
  icon.ico (299 bytes)
  `542731ea139c5257d1993ec82d45e792304770eb04487b962084792d9ecc62c9`.
  Een unit test pint font-lengte, TTF-magic en sha256; de
  windows-gnu-check liet `build.rs` het icoon echt decoderen en de
  `OUT_DIR/icon.ico` had dezelfde sha256 als het origineel.

Workflows verhuisd naar repo-root (de oude
`rust/.github/workflows/ci.yml` is weg):

- `.github/workflows/rust-ci.yml` — linux (fmt/clippy/test/
  windows-gnu-check) + windows-build met
  `RUSTFLAGS=-C target-feature=+crt-static` (statische CRT, dus geen
  VC++ Redistributable; Schannel/Win32 zijn systeem-DLL's) en
  `CSVcoder.exe` als `CSVcoder-windows`-artifact
  (`rust/target/release/CSVcoder.exe`, `if-no-files-found: error`).
  Alleen bij wijzigingen in `rust/**` of de workflows zelf, plus
  handmatig via workflow_dispatch.
- `.github/workflows/rust-release.yml` — bij tag `v2.*` (bv.
  `v2.0.0-alpha.2`): `cargo test --release` + build met statische
  CRT op windows-latest, daarna hangt `gh` (voorgeïnstalleerd, geen
  third-party action) `CSVcoder.exe` aan de GitHub Release;
  `permissions: contents: write`, tags met streepje worden
  pre-release, herdraaien vervangt de asset (`--clobber`).
  Downloaden en dubbelklikken, geen installer. SmartScreen kan
  waarschuwen omdat de exe ongetekend is; dat staat in de
  release-notes die de workflow meestuurt.

Teststand na deze wijziging: `cargo test` **64/64** (was 60; +3
base64-decoder, +1 font-round-trip), `cargo fmt --check` schoon,
`cargo clippy --all-targets --all-features -- -D warnings` schoon,
`cargo check --target x86_64-pc-windows-gnu` geslaagd (alleen de
verwachte winresource-warning, geen mingw in de VM).
