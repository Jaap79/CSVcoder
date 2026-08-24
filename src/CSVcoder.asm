; CSVcoder 1.1.0 - pure FASM / Win32 Unicode CSV editor
format PE GUI 4.0
entry start

include 'api\win32wx.inc'

IDI_APP=1
ID_EDIT=100
ID_GRID=101
ID_STATUS=102
ID_CELL=103
ID_DELIM_EDIT=104
ID_DELIM_OK=1
ID_DELIM_CANCEL=2
IDM_NEW=201
IDM_OPEN=202
IDM_SAVE=203
IDM_SAVEAS=204
IDM_EXIT=205
IDM_FIND_RAW=206
IDM_REPLACE=207
IDM_HRED=208
IDM_HORANGE=209
IDM_HYELLOW=210
IDM_HGREEN=211
IDM_RAW=212
IDM_GRID=213
IDM_DARK=214
IDM_WRAP=215
IDM_CHECKSUM=216
IDM_UPDATE=217
IDM_ABOUT=218
IDM_DELIM_COMMA=219
IDM_DELIM_SEMICOLON=220
IDM_DELIM_TAB=221
IDM_DELIM_CUSTOM=222
IDM_FONT_DEFAULT=223
IDM_FONT_SEGOE=224
IDM_FONT_GEORGIA=225
IDM_FONT_CONSOLAS=226
IDM_FIND_GRID=227
IDM_HALL_RED=228
IDM_HALL_ORANGE=229
IDM_HALL_YELLOW=230
IDM_HALL_GREEN=231
IDM_EXPORT_PDF=232
IDM_HCOL_RED=233
IDM_HCOL_ORANGE=234
IDM_HCOL_YELLOW=235
IDM_HCOL_GREEN=236
IDM_HREMOVE=237
IDM_HREMOVE_ALL=238
ID_COLUMN_RULE_EDIT=105
ID_COLUMN_RULE_OK=1
ID_COLUMN_RULE_CANCEL=2
ID_FILTER_EDIT=106
ID_FILTER_OK=1
ID_FILTER_CLEAR=3
ID_FILTER_CANCEL=2

ENC_UTF8=1
ENC_UTF16LE=2
ENC_UTF16BE=3
EM_SETBKGNDCOLOR=1091
EM_EXLIMITTEXT=1077
EM_FINDTEXTEXW=1148
EM_SETCHARFORMAT=1092
EM_GETCHARFORMAT=1082
SCF_DEFAULT=0
SCF_SELECTION=1
SCF_ALL=4
CFM_COLOR=40000000h
CFM_FACE=20000000h
CFM_BACKCOLOR=04000000h
CFE_AUTOBACKCOLOR=04000000h
CHARFORMAT2W_SIZE=116
EM_SETTARGETDEVICE=1096
ENM_CHANGE=1
EM_SETEVENTMASK=1093
WM_NOTIFY=004Eh
WM_CONTEXTMENU=007Bh
WM_LBUTTONDBLCLK=0203h
WM_LBUTTONUP=0202h
WM_SETREDRAW=11
WM_MOUSEWHEEL=020Ah
WM_MOUSEHWHEEL=020Eh
WM_HSCROLL=0114h
MK_SHIFT=0004h
SB_LINELEFT=0
SB_LINERIGHT=1
GWLP_WNDPROC=-4
NM_DBLCLK=-3
NM_CLICK=-2
NM_RCLICK=-5
NM_CUSTOMDRAW=-12
HDN_ITEMCLICKW=-322

CDDS_PREPAINT=1
CDDS_ITEMPREPAINT=10001h
CDDS_SUBITEM=20000h
CDRF_NEWFONT=2
CDRF_NOTIFYITEMDRAW=20h
CDRF_NOTIFYSUBITEMDRAW=20h

LVM_FIRST=1000h
LVM_GETITEMCOUNT=LVM_FIRST+4
LVM_DELETEALLITEMS=LVM_FIRST+9
LVM_DELETECOLUMN=LVM_FIRST+28
LVM_INSERTITEMW=LVM_FIRST+77
LVM_GETITEMW=LVM_FIRST+75
LVM_SETITEMW=LVM_FIRST+76
LVM_INSERTCOLUMNW=LVM_FIRST+97
LVM_SETCOLUMNW=LVM_FIRST+96
LVM_GETITEMTEXTW=LVM_FIRST+115
LVM_SETITEMTEXTW=LVM_FIRST+116
LVM_SETEXTENDEDLISTVIEWSTYLE=LVM_FIRST+54
LVM_GETSUBITEMRECT=LVM_FIRST+56
LVM_GETCOLUMNW=LVM_FIRST+95
LVM_SETBKCOLOR=LVM_FIRST+1
LVM_SETTEXTCOLOR=LVM_FIRST+36
LVM_SETTEXTBKCOLOR=LVM_FIRST+38
LVM_SCROLL=LVM_FIRST+20
LVM_ENSUREVISIBLE=LVM_FIRST+19
LVM_GETHEADER=LVM_FIRST+31
LVM_SETCOLUMNWIDTH=LVM_FIRST+30
LVM_GETCOLUMNWIDTH=LVM_FIRST+29
LVM_SETITEMSTATE=LVM_FIRST+43
LVSCW_AUTOSIZE=-1
LVIS_SELECTED=2
HDM_FIRST=1200h
HDM_HITTEST=HDM_FIRST+6
HHT_ONDIVIDER=4
HHT_ONDIVOPEN=8
LVIF_TEXT=1
LVIF_PARAM=4
LVCF_FMT=1
LVCF_WIDTH=2
LVCF_TEXT=4
LVCF_SUBITEM=8
LVS_REPORT=1
LVS_SHOWSELALWAYS=8
LVS_SINGLESEL=4
LVS_EX_GRIDLINES=1
LVS_EX_FULLROWSELECT=20h
LVS_EX_DOUBLEBUFFER=10000h
LVIR_BOUNDS=0

PROV_RSA_AES=24
CRYPT_VERIFYCONTEXT=0F0000000h
CALG_MD5=00008003h
CALG_SHA_256=0000800Ch
HP_HASHVAL=2
INTERNET_OPEN_TYPE_PRECONFIG=0
INTERNET_FLAG_RELOAD=80000000h
INTERNET_FLAG_NO_CACHE_WRITE=04000000h
UPDATE_BUF_SIZE=4096
LOCAL_VER_MAJOR=1
LOCAL_VER_MINOR=1
LOCAL_VER_PATCH=0
LOCAL_VER_BUILD=0
FONT_DEFAULT=0
FONT_SEGOE=1
FONT_GEORGIA=2
FONT_CONSOLAS=3
DELIM_COMMA=0
DELIM_SEMICOLON=1
DELIM_TAB=2
DELIM_CUSTOM=3

section '.data' data readable writeable

APP_CLASS du 'CSVcoder110Class',0
APP_TITLE du 'CSVcoder 1.1.0',0
VERSION_W du 'CSVcoder 1.1.0',0
EDIT_CLASS du 'RICHEDIT50W',0
GRID_CLASS du 'SysListView32',0
WINEDIT_CLASS du 'EDIT',0
STATIC_W du 'STATIC',0
EMPTY_W du 0
BUTTON_W du 'BUTTON',0
DELIMITER_CLASS du 'CSVcoderDelimiterClass',0
COLUMN_RULE_CLASS du 'CSVcoderColumnRuleClass',0
FILTER_CLASS du 'CSVcoderFilterClass',0
MSFTEDIT_DLL du 'Msftedit.dll',0
findMsgString du 'commdlg_FindReplace',0

hInst dd 0
hwndMain dd 0
hwndEdit dd 0
hwndGrid dd 0
hwndData dd 0
hwndStatus dd 0
hwndCell dd 0
hwndDelimiter dd 0
hwndDelimiterEdit dd 0
hwndColumnRule dd 0
hwndColumnRuleEdit dd 0
hwndFilter dd 0
hwndFilterEdit dd 0
hMenuMain dd 0
hMenuFile dd 0
hMenuView dd 0
hMenuDelimiter dd 0
hMenuFont dd 0
hDarkBrush dd 0
hLightBrush dd 0
hFont dd 0
hRichEdit dd 0
hAccel dd 0
hFindDlg dd 0
oldCellProc dd 0
oldEditProc dd 0
oldGridProc dd 0
oldHeaderProc dd 0
hwndHeader dd 0
findMsg dd 0
loading dd 0
modified dd 0
darkmode dd 1
textColor dd 0E8E8E8h
wordwrap dd 0
viewMode dd 0
findTarget dd 0
highlightAllMode dd 0
editorFontChoice dd FONT_DEFAULT
delimiterMode dd DELIM_COMMA
delimiterChar dw ','
align 4
encoding dd ENC_UTF8
hadBom dd 0
cellRow dd -1
cellCol dd -1
cellCancel dd 0
csvCols dd 0
csvRows dd 0
gridHighlightPtr dd 0
gridFindRow dd -1
gridFindCol dd -1
highlightColor dd 0
columnRuleColumn dd -1
filterColumn dd -1
filterDialogColumn dd -1
sourceRowTemp dd -1
textNeedlePtr dd 0
savedSelStart dd 0
savedSelEnd dd 0
csvPtr dd 0
csvEnd dd 0
csvDelim dd 0
rawPtr dd 0
textPtr dd 0
convPtr dd 0
tmpLen dd 0
tmpSize dd 0
bytesIO dd 0
hFile dd 0
hashRead dd 0
hProv dd 0
hMd5 dd 0
hSha dd 0
hHashFile dd 0
hashLen dd 0
hInternet dd 0
hUpdate dd 0
updateRead dd 0
pdfDC dd 0
pdfFont dd 0
pdfOldFont dd 0
pdfHeaderBrush dd 0
pdfHighlightBrush dd 0
pdfPageWidth dd 0
pdfPageHeight dd 0
pdfDpiX dd 0
pdfDpiY dd 0
pdfMarginX dd 0
pdfMarginY dd 0
pdfRowHeight dd 0
pdfColsPerPage dd 0
pdfRowsPerPage dd 0
pdfCellWidth dd 0
pdfColStart dd 0
pdfRowStart dd 0
pdfCurRow dd 0
pdfCurCol dd 0
pdfLocalCol dd 0
pdfY dd 0
pdfBgColor dd 0
pdfTotalRows dd 0

wc WNDCLASS
msg MSG
ofn OPENFILENAME
fr FINDREPLACE
ft_chrg_min dd 0
ft_chrg_max dd 0
ft_text dd 0
ft_res_min dd 0
ft_res_max dd 0
lvitem rb 60
lvcolumn rb 44
cellRect rb 16
charFmt rb CHARFORMAT2W_SIZE
headerHit rb 16
pdfRect rb 16
pdfDocInfo rb 20

filePath rw 260
pdfPath rw 260
titleBuf rw 640
statusBuf rw 512
findBuf rw 256
replaceBuf rw 256
fieldBuf rw 4096
headerBuf rw 256
numBuf rw 16
md5Hex rw 33
shaHex rw 65
hashBuf rb 32768
md5Bin rb 16
shaBin rb 32
updateBuf rb UPDATE_BUF_SIZE
remoteVersion rw 32
delimiterBuf rw 4
columnRuleBuf rw 256
filterBuf rw 256

FONT_DEFAULT_FACE du 'Courier New',0
FONT_SEGOE_FACE du 'Segoe UI',0
FONT_GEORGIA_FACE du 'Georgia',0
FONT_CONSOLAS_FACE du 'Consolas',0

menuFile du '&File',0
menuEdit du '&Search',0
menuView du '&View',0
menuTools du '&Tools',0
menuHelp du '&About',0
mNew du '&New File',9,'Ctrl+N',0
mOpen du '&Open File...',9,'Ctrl+O',0
mSave du '&Save',9,'Ctrl+S',0
mSaveAs du 'Save &As...',9,'Ctrl+Shift+S',0
mExportPdf du 'Export Grid as &PDF...',0
mExit du 'E&xit',9,'Ctrl+Q',0
mFindRaw du 'Find in &raw file...',9,'Ctrl+F',0
mFindGrid du 'Find in &grid view...',9,'Ctrl+Shift+F',0
mReplace du '&Replace in raw file...',9,'Ctrl+H',0
mHighlight du '&Highlight',0
mHighlightAll du 'Highlight all occurrences...',0
mHighlightColumn du 'Column cells not containing...',0
mAllRed du '&Red...',0
mAllOrange du '&Orange...',0
mAllYellow du '&Yellow...',0
mAllGreen du '&Green...',0
mColumnRed du '&Red...',0
mColumnOrange du '&Orange...',0
mColumnYellow du '&Yellow...',0
mColumnGreen du '&Green...',0
mRemoveHighlight du '&Remove highlight',9,'Ctrl+0',0
mRemoveAllHighlights du 'Remove &all highlights',0
mRed du '&Red',9,'Ctrl+1',0
mOrange du '&Orange',9,'Ctrl+2',0
mYellow du '&Yellow',9,'Ctrl+3',0
mGreen du '&Green',9,'Ctrl+4',0
mRaw du '&Raw CSV',9,'Ctrl+R',0
mGrid du '&Decoded Grid',9,'Ctrl+G',0
mDark du 'Dark &Mode',9,'Ctrl+D',0
mWrap du '&Word Wrap',9,'Ctrl+W',0
mDelimiter du 'D&elimiter',0
mDelimComma du '&Comma (,)',0
mDelimSemicolon du '&Semicolon (;)',0
mDelimTab du '&Tab',0
mDelimCustom du '&Custom character...',0
mFont du '&Font',0
mFontDefault du '&Default (Courier New)',0
mFontSegoe du '&Segoe UI',0
mFontGeorgia du '&Georgia',0
mFontConsolas du '&Consolas',0
mChecksum du '&Checksum...',9,'Ctrl+K',0
mUpdate du '&Check for Updates...',9,'Ctrl+U',0
mAbout du '&About CSVcoder',0

filterCsv du 'CSV files (*.csv)',0,'*.csv',0,'All files (*.*)',0,'*.*',0,0
filterPdf du 'PDF files (*.pdf)',0,'*.pdf',0,0
defaultExt du 'csv',0
pdfExt du 'pdf',0
pdfDriver du 'WINSPOOL',0
pdfPrinter du 'Microsoft Print to PDF',0
pdfDocName du 'CSVcoder Grid Export',0
pdfFail du 'Could not export the grid to PDF. Verify that Microsoft Print to PDF is installed.',0
pdfTitle du 'Export Grid as PDF',0
untitled du 'Untitled.csv',0
savePrompt du 'Save changes before continuing?',0
saveTitle du 'CSVcoder',0
openFail du 'Could not open the selected file.',0
saveFail du 'Could not save the file.',0
parseEmpty du 'The document contains no CSV records.',0
gridFail du 'Could not create the decoded CSV grid.',0
statusRaw du 'Raw CSV',0
statusGrid du 'Decoded Grid',0
statusCols du ' columns, ',0
statusRows du ' rows',0
aboutText du 'CSVcoder 1.1.0',13,10,'Compact native CSV viewer/editor.',13,10,'Pure FASM, Win32, no CRT or bundled libraries.',13,10,13,10,'Security issues and bugs: jaapengel79@proton.me',0
checksumTitle du 'Checksum',0
md5Label du 'MD5: ',0
shaLabel du 13,10,'SHA-256: ',0
sourceFile du 13,10,13,10,'Source: file on disk',0
sourceBuffer du 13,10,13,10,'Source: current unsaved editor buffer as UTF-8',0
updateTitle du 'Check for Updates',0
updateAgent du 'CSVcoder update check',0
updateUrl du 'https://raw.githubusercontent.com/Jaap79/CSVcoder/main/version.json',0
updateCurrent du 'CSVcoder 1.1.0',0
updateLatest du 'CSVcoder is up to date.',13,10,13,10,'Current: 1.1.0',0
updateAvailable du 'A newer CSVcoder version is available.',13,10,13,10,'Current: 1.1.0',13,10,'Latest: ',0
updateDownload du 13,10,13,10,'Download: https://github.com/Jaap79/CSVcoder',0
updateFail du 'Could not check for updates.',13,10,'https://github.com/Jaap79/CSVcoder',0
columnTxt du 'Column ',0
delimiterTitle du 'Custom delimiter',0
delimiterPrompt du 'Enter one delimiter character:',0
delimiterInvalid du 'Enter exactly one character.',0
columnRuleTitle du 'Highlight column cells',0
columnRuleSelected du 'Selected column: ',0
columnRulePrompt du 'Highlight cells that do not contain:',0
columnRuleInvalid du 'Enter a value to compare against.',0
columnRuleGridOnly du 'Select a cell in Decoded Grid first.',0
filterTitle du 'Filter column',0
filterSelected du 'Selected column: ',0
filterPrompt du 'Show only rows where this column equals:',0
filterInvalid du 'Enter a value to filter on.',0
filterClear du '&Clear filter',0
filterActive du ' | Filter: ',0
filterEquals du ' = ',0
filterRowsOf du ' of ',0
filterMarker du ' [filter]',0
buttonOk du '&OK',0
buttonCancel du '&Cancel',0

accels:
 db FVIRTKEY or FCONTROL,0
 dw 'N',IDM_NEW
 db FVIRTKEY or FCONTROL,0
 dw 'O',IDM_OPEN
 db FVIRTKEY or FCONTROL,0
 dw 'S',IDM_SAVE
 db FVIRTKEY or FCONTROL,0
 dw 'F',IDM_FIND_RAW
 db FVIRTKEY or FCONTROL,0
 dw 'H',IDM_REPLACE
 db FVIRTKEY or FCONTROL,0
 dw 'G',IDM_GRID
 db FVIRTKEY or FCONTROL or FSHIFT,0
 dw 'S',IDM_SAVEAS
 db FVIRTKEY or FCONTROL,0
 dw 'Q',IDM_EXIT
 db FVIRTKEY or FCONTROL,0
 dw 'R',IDM_RAW
 db FVIRTKEY or FCONTROL,0
 dw 'D',IDM_DARK
 db FVIRTKEY or FCONTROL,0
 dw 'W',IDM_WRAP
 db FVIRTKEY or FCONTROL,0
 dw 'K',IDM_CHECKSUM
 db FVIRTKEY or FCONTROL,0
 dw 'U',IDM_UPDATE
 db FVIRTKEY or FCONTROL,0
 dw '1',IDM_HRED
 db FVIRTKEY or FCONTROL,0
 dw '2',IDM_HORANGE
 db FVIRTKEY or FCONTROL,0
 dw '3',IDM_HYELLOW
 db FVIRTKEY or FCONTROL,0
 dw '4',IDM_HGREEN
 db FVIRTKEY or FCONTROL,0
 dw '0',IDM_HREMOVE
 db FVIRTKEY or FCONTROL or FSHIFT,0
 dw 'F',IDM_FIND_GRID
ACCEL_COUNT=19

section '.code' code readable executable

start:
 invoke GetModuleHandle,0
 mov [hInst],eax
 invoke LoadLibrary,MSFTEDIT_DLL
 mov [hRichEdit],eax
 invoke InitCommonControls
 invoke RegisterWindowMessage,findMsgString
 mov [findMsg],eax
 invoke CreateSolidBrush,202020h
 mov [hDarkBrush],eax
 invoke CreateSolidBrush,0FFFFFFh
 mov [hLightBrush],eax
 invoke CreateFont,-16,0,0,0,FW_NORMAL,0,0,0,DEFAULT_CHARSET,OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,5,FIXED_PITCH or FF_MODERN,0
 mov [hFont],eax
 invoke LoadCursor,0,IDC_ARROW
 mov [wc.hCursor],eax
 mov [wc.style],CS_HREDRAW or CS_VREDRAW
 mov [wc.lpfnWndProc],WndProc
 mov eax,[hInst]
 mov [wc.hInstance],eax
 invoke LoadIcon,[hInst],IDI_APP
 mov [wc.hIcon],eax
 mov [wc.hbrBackground],COLOR_WINDOW+1
 mov [wc.lpszClassName],APP_CLASS
 invoke RegisterClass,wc
 call RegisterDelimiterClass
 call RegisterColumnRuleClass
 call RegisterFilterClass
 call MakeMenu
 invoke CreateAcceleratorTable,accels,ACCEL_COUNT
 mov [hAccel],eax
 invoke CreateWindowEx,0,APP_CLASS,APP_TITLE,WS_OVERLAPPEDWINDOW or WS_VISIBLE or WS_CLIPCHILDREN,CW_USEDEFAULT,CW_USEDEFAULT,980,650,0,[hMenuMain],[hInst],0
 mov [hwndMain],eax
 call OpenCommandLineFile
.loop:
 invoke GetMessage,msg,0,0,0
 test eax,eax
 jz .done
 cmp [hFindDlg],0
 je .accel
 invoke IsDialogMessage,[hFindDlg],msg
 test eax,eax
 jnz .loop
.accel:
 cmp [hwndDelimiter],0
 je .column_rule
 invoke IsDialogMessage,[hwndDelimiter],msg
 test eax,eax
 jnz .loop
.column_rule:
 cmp [hwndColumnRule],0
 je .filter_dialog
 invoke IsDialogMessage,[hwndColumnRule],msg
 test eax,eax
 jnz .loop
.filter_dialog:
 cmp [hwndFilter],0
 je .main_accel
 invoke IsDialogMessage,[hwndFilter],msg
 test eax,eax
 jnz .loop
.main_accel:
 invoke TranslateAccelerator,[hwndMain],[hAccel],msg
 test eax,eax
 jnz .loop
 invoke TranslateMessage,msg
 invoke DispatchMessage,msg
 jmp .loop
.done:
 invoke DeleteObject,[hDarkBrush]
 invoke DeleteObject,[hLightBrush]
 invoke DeleteObject,[hFont]
 cmp [hRichEdit],0
 je @f
 invoke FreeLibrary,[hRichEdit]
@@:
 invoke ExitProcess,[msg.wParam]

proc WndProc uses ebx esi edi,hwnd,wmsg,wparam,lparam
 mov eax,[wmsg]
 cmp eax,WM_CREATE
 je .create
 cmp eax,WM_SIZE
 je .size
 cmp eax,WM_COMMAND
 je .command
 cmp eax,WM_NOTIFY
 je .notify
 cmp eax,WM_CTLCOLOREDIT
 je .color
 cmp eax,WM_CTLCOLORSTATIC
 je .color
 cmp eax,WM_DROPFILES
 je .drop
 cmp eax,WM_CLOSE
 je .close
 cmp eax,WM_DESTROY
 je .destroy
 mov ecx,[findMsg]
 cmp eax,ecx
 je .findmsg
 invoke DefWindowProc,[hwnd],[wmsg],[wparam],[lparam]
 ret
.create:
 mov eax,[hwnd]
 mov [hwndMain],eax
 invoke CreateWindowEx,WS_EX_CLIENTEDGE,EDIT_CLASS,0,WS_CHILD or WS_VISIBLE or WS_VSCROLL or WS_HSCROLL or ES_MULTILINE or ES_AUTOVSCROLL or ES_AUTOHSCROLL or ES_NOHIDESEL,0,0,0,0,[hwnd],ID_EDIT,[hInst],0
 mov [hwndEdit],eax
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SetWindowLong,[hwndEdit],GWLP_WNDPROC,EditProc
 mov [oldEditProc],eax
 invoke SendMessage,[hwndEdit],EM_EXLIMITTEXT,0,07FFFFFFFh
 invoke SendMessage,[hwndEdit],EM_SETEVENTMASK,0,ENM_CHANGE
 invoke CreateWindowEx,WS_EX_CLIENTEDGE,GRID_CLASS,0,WS_CHILD or LVS_REPORT or LVS_SINGLESEL or LVS_SHOWSELALWAYS,0,0,0,0,[hwnd],ID_GRID,[hInst],0
 mov [hwndGrid],eax
 test eax,eax
 jnz @f
 invoke MessageBox,[hwnd],gridFail,APP_TITLE,MB_OK or MB_ICONERROR
 @@:
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SetWindowLong,[hwndGrid],GWLP_WNDPROC,GridProc
 mov [oldGridProc],eax
 invoke SendMessage,[hwndGrid],LVM_SETEXTENDEDLISTVIEWSTYLE,0,LVS_EX_GRIDLINES or LVS_EX_FULLROWSELECT or LVS_EX_DOUBLEBUFFER
 invoke CreateWindowEx,0,GRID_CLASS,0,WS_CHILD or LVS_REPORT,0,0,0,0,[hwnd],0,[hInst],0
 mov [hwndData],eax
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SendMessage,[hwndGrid],LVM_GETHEADER,0,0
 mov [hwndHeader],eax
 invoke SetWindowLong,eax,GWLP_WNDPROC,HeaderProc
 mov [oldHeaderProc],eax
 invoke CreateWindowEx,0,STATIC_W,statusRaw,WS_CHILD or WS_VISIBLE or SS_LEFT,0,0,0,0,[hwnd],ID_STATUS,[hInst],0
 mov [hwndStatus],eax
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke DragAcceptFiles,[hwnd],TRUE
 call ApplyTheme
 call UpdateTitle
 xor eax,eax
 ret
.size:
 call Layout
 xor eax,eax
 ret
.color:
 cmp [darkmode],0
 je .lightcolor
 invoke SetTextColor,[wparam],0E8E8E8h
 invoke SetBkColor,[wparam],202020h
 mov eax,[hDarkBrush]
 ret
.lightcolor:
 invoke SetTextColor,[wparam],0
 invoke SetBkColor,[wparam],0FFFFFFh
 mov eax,[hLightBrush]
 ret
.command:
 mov eax,[wparam]
 mov edx,eax
 and eax,0FFFFh
 shr edx,16
 cmp eax,ID_EDIT
 jne .cellcmd
 cmp edx,EN_CHANGE
 jne .retzero
 cmp [loading],0
 jne .retzero
 mov [modified],1
 call UpdateTitle
 cmp [viewMode],0
 je .retzero
 call ShowGrid
 jmp .retzero
.cellcmd:
 cmp eax,ID_CELL
 jne .menucommand
 cmp edx,EN_KILLFOCUS
 jne .retzero
 call CommitCellEdit
 jmp .retzero
.menucommand:
 cmp eax,IDM_NEW
 je .new
 cmp eax,IDM_OPEN
 je .open
 cmp eax,IDM_SAVE
 je .save
 cmp eax,IDM_SAVEAS
 je .saveas
 cmp eax,IDM_EXPORT_PDF
 je .exportpdf
 cmp eax,IDM_EXIT
 je .close
 cmp eax,IDM_FIND_RAW
 je .findraw
 cmp eax,IDM_FIND_GRID
 je .findgrid
 cmp eax,IDM_REPLACE
 je .replace
 cmp eax,IDM_HRED
 je .hred
 cmp eax,IDM_HORANGE
 je .horange
 cmp eax,IDM_HYELLOW
 je .hyellow
 cmp eax,IDM_HGREEN
 je .hgreen
 cmp eax,IDM_HALL_RED
 je .hallred
 cmp eax,IDM_HALL_ORANGE
 je .hallorange
 cmp eax,IDM_HALL_YELLOW
 je .hallyellow
 cmp eax,IDM_HALL_GREEN
 je .hallgreen
 cmp eax,IDM_HCOL_RED
 je .hcolred
 cmp eax,IDM_HCOL_ORANGE
 je .hcolorange
 cmp eax,IDM_HCOL_YELLOW
 je .hcolyellow
 cmp eax,IDM_HCOL_GREEN
 je .hcolgreen
 cmp eax,IDM_HREMOVE
 je .hremove
 cmp eax,IDM_HREMOVE_ALL
 je .hremoveall
 cmp eax,IDM_RAW
 je .raw
 cmp eax,IDM_GRID
 je .grid
 cmp eax,IDM_DARK
 je .dark
 cmp eax,IDM_WRAP
 je .wrap
 cmp eax,IDM_CHECKSUM
 je .checksum
 cmp eax,IDM_UPDATE
 je .update
 cmp eax,IDM_ABOUT
 je .about
 cmp eax,IDM_DELIM_COMMA
 je .delim_comma
 cmp eax,IDM_DELIM_SEMICOLON
 je .delim_semicolon
 cmp eax,IDM_DELIM_TAB
 je .delim_tab
 cmp eax,IDM_DELIM_CUSTOM
 je .delim_custom
 cmp eax,IDM_FONT_DEFAULT
 je .font_default
 cmp eax,IDM_FONT_SEGOE
 je .font_segoe
 cmp eax,IDM_FONT_GEORGIA
 je .font_georgia
 cmp eax,IDM_FONT_CONSOLAS
 je .font_consolas
 jmp .retzero
.new:
 call ConfirmDiscard
 test eax,eax
 jz .retzero
 call NewDocument
 jmp .retzero
.open:
 call ConfirmDiscard
 test eax,eax
 jz .retzero
 call ChooseOpen
 jmp .retzero
.save:
 call SaveDocument
 jmp .retzero
.saveas:
 call ChooseSave
 jmp .retzero
.exportpdf:
 call ChooseExportPDF
 jmp .retzero
.findraw:
 mov [findTarget],0
 call ShowFind
 jmp .retzero
.findgrid:
 mov [findTarget],1
 call ShowFind
 jmp .retzero
.replace:
 call ShowReplace
 jmp .retzero
.hred:
 mov eax,0000FFh
 call ApplyHighlight
 jmp .retzero
.horange:
 mov eax,0080FFh
 call ApplyHighlight
 jmp .retzero
.hyellow:
 mov eax,00FFFFh
 call ApplyHighlight
 jmp .retzero
.hgreen:
 mov eax,0080FF80h
 call ApplyHighlight
 jmp .retzero
.hallred:
 mov eax,0000FFh
 call BeginHighlightAll
 jmp .retzero
.hallorange:
 mov eax,0080FFh
 call BeginHighlightAll
 jmp .retzero
.hallyellow:
 mov eax,00FFFFh
 call BeginHighlightAll
 jmp .retzero
.hallgreen:
 mov eax,0080FF80h
 call BeginHighlightAll
 jmp .retzero
.hcolred:
 mov eax,0000FFh
 call ShowColumnRuleWindow
 jmp .retzero
.hcolorange:
 mov eax,0080FFh
 call ShowColumnRuleWindow
 jmp .retzero
.hcolyellow:
 mov eax,00FFFFh
 call ShowColumnRuleWindow
 jmp .retzero
.hcolgreen:
 mov eax,0080FF80h
 call ShowColumnRuleWindow
 jmp .retzero
.hremove:
 call RemoveHighlight
 jmp .retzero
.hremoveall:
 call RemoveAllHighlights
 jmp .retzero
.raw:
 call ShowRaw
 jmp .retzero
.grid:
 call ShowGrid
 jmp .retzero
.dark:
 xor [darkmode],1
 call ApplyTheme
 jmp .retzero
.wrap:
 xor [wordwrap],1
 call RecreateEditor
 jmp .retzero
.checksum:
 call ShowChecksums
 jmp .retzero
.update:
 call CheckForUpdates
 jmp .retzero
.about:
 invoke MessageBox,[hwnd],aboutText,APP_TITLE,MB_OK or MB_ICONINFORMATION
 jmp .retzero
.delim_comma:
 mov [delimiterMode],DELIM_COMMA
 mov word [delimiterChar],','
 call ApplyDelimiterChoice
 jmp .retzero
.delim_semicolon:
 mov [delimiterMode],DELIM_SEMICOLON
 mov word [delimiterChar],';'
 call ApplyDelimiterChoice
 jmp .retzero
.delim_tab:
 mov [delimiterMode],DELIM_TAB
 mov word [delimiterChar],9
 call ApplyDelimiterChoice
 jmp .retzero
.delim_custom:
 call ShowDelimiterWindow
 jmp .retzero
.font_default:
 mov [editorFontChoice],FONT_DEFAULT
 call ApplyFontChoice
 jmp .retzero
.font_segoe:
 mov [editorFontChoice],FONT_SEGOE
 call ApplyFontChoice
 jmp .retzero
.font_georgia:
 mov [editorFontChoice],FONT_GEORGIA
 call ApplyFontChoice
 jmp .retzero
.font_consolas:
 mov [editorFontChoice],FONT_CONSOLAS
 call ApplyFontChoice
 jmp .retzero
.notify:
 mov esi,[lparam]
 mov eax,[hwndHeader]
 cmp dword [esi],eax
 jne .notify_grid
 cmp dword [esi+8],HDN_ITEMCLICKW
 jne .retzero
 mov eax,[esi+12]
 call ShowFilterWindow
 jmp .retzero
.notify_grid:
 cmp dword [esi+4],ID_GRID
 jne .retzero
 cmp dword [esi+8],NM_CUSTOMDRAW
 je .customdraw
 cmp dword [esi+8],NM_CLICK
 je .remembercell
 cmp dword [esi+8],NM_RCLICK
 je .remembercell
 cmp dword [esi+8],NM_DBLCLK
 jne .retzero
.remembercell:
 mov eax,[esi+12]
 mov [cellRow],eax
 mov eax,[esi+16]
 mov [cellCol],eax
 cmp dword [esi+8],NM_DBLCLK
 jne .retzero
 cmp [cellRow],0
 jl .retzero
 cmp [cellCol],0
 jl .retzero
 call BeginCellEdit
 jmp .retzero
.customdraw:
 mov eax,[esi+12]
 cmp eax,CDDS_PREPAINT
 je .draw_prepaint
 cmp eax,CDDS_ITEMPREPAINT
 je .draw_item
 cmp eax,CDDS_ITEMPREPAINT or CDDS_SUBITEM
 jne .retzero
 mov eax,[esi+36]
 mov edx,[esi+56]
 cmp eax,[gridFindRow]
 jne .draw_highlight
 cmp edx,[gridFindCol]
 jne .draw_highlight
 mov dword [esi+48],000000h
 mov dword [esi+52],00FFD080h
 mov eax,CDRF_NEWFONT
 ret
.draw_highlight:
 cmp [gridHighlightPtr],0
 je .draw_normal
 mov [tmpSize],edx
 call GetVisibleSourceRow
 cmp eax,0
 jl .draw_normal
 cmp eax,[csvRows]
 jae .draw_normal
 mov edx,[tmpSize]
 cmp edx,[csvCols]
 jae .draw_normal
 imul eax,[csvCols]
 add eax,edx
 shl eax,2
 add eax,[gridHighlightPtr]
 mov eax,[eax]
 test eax,eax
 jz .draw_normal
 mov dword [esi+48],000000h
 mov [esi+52],eax
 mov eax,CDRF_NEWFONT
 ret
.draw_normal:
 cmp [darkmode],0
 je .draw_normal_light
 mov dword [esi+48],0E8E8E8h
 mov dword [esi+52],202020h
 mov eax,CDRF_NEWFONT
 ret
.draw_normal_light:
 mov dword [esi+48],000000h
 mov dword [esi+52],0FFFFFFh
 mov eax,CDRF_NEWFONT
 ret
.draw_prepaint:
 mov eax,CDRF_NOTIFYITEMDRAW
 ret
.draw_item:
 mov eax,CDRF_NOTIFYSUBITEMDRAW
 ret
.drop:
 call ConfirmDiscard
 test eax,eax
 jz .dropdone
 invoke DragQueryFile,[wparam],0,filePath,260
 call OpenFileDocument
.dropdone:
 invoke DragFinish,[wparam]
 jmp .retzero
.findmsg:
 call HandleFindMessage
 jmp .retzero
.close:
 call ConfirmDiscard
 test eax,eax
 jz .retzero
 invoke DestroyWindow,[hwnd]
 jmp .retzero
.destroy:
 invoke PostQuitMessage,0
.retzero:
 xor eax,eax
 ret
endp

RegisterDelimiterClass:
 mov [wc.lpfnWndProc],DelimiterWndProc
 mov [wc.lpszClassName],DELIMITER_CLASS
 mov [wc.hbrBackground],COLOR_BTNFACE+1
 invoke RegisterClass,wc
 ret

RegisterColumnRuleClass:
 mov [wc.lpfnWndProc],ColumnRuleWndProc
 mov [wc.lpszClassName],COLUMN_RULE_CLASS
 mov [wc.hbrBackground],COLOR_BTNFACE+1
 invoke RegisterClass,wc
 ret

RegisterFilterClass:
 mov [wc.lpfnWndProc],FilterWndProc
 mov [wc.lpszClassName],FILTER_CLASS
 mov [wc.hbrBackground],COLOR_BTNFACE+1
 invoke RegisterClass,wc
 ret

proc EditProc uses ebx esi edi,hwnd,wmsg,wparam,lparam
 cmp [wmsg],WM_CONTEXTMENU
 je .context
 cmp [wmsg],WM_MOUSEHWHEEL
 je .hwheel
 cmp [wmsg],WM_MOUSEWHEEL
 jne .default
 mov eax,[wparam]
 test eax,MK_SHIFT
 jz .default
 sar eax,16
 test eax,eax
 js .right
 jmp .left
.hwheel:
 mov eax,[wparam]
 sar eax,16
 test eax,eax
 js .left
.right:
 invoke SendMessage,[hwnd],WM_HSCROLL,SB_LINERIGHT,0
 invoke SendMessage,[hwnd],WM_HSCROLL,SB_LINERIGHT,0
 invoke SendMessage,[hwnd],WM_HSCROLL,SB_LINERIGHT,0
 xor eax,eax
 ret
.left:
 invoke SendMessage,[hwnd],WM_HSCROLL,SB_LINELEFT,0
 invoke SendMessage,[hwnd],WM_HSCROLL,SB_LINELEFT,0
 invoke SendMessage,[hwnd],WM_HSCROLL,SB_LINELEFT,0
 xor eax,eax
 ret
.context:
 mov eax,[lparam]
 call ShowHighlightContextMenu
 xor eax,eax
 ret
.default:
 invoke CallWindowProc,[oldEditProc],[hwnd],[wmsg],[wparam],[lparam]
 ret
endp

proc GridProc uses ebx esi edi,hwnd,wmsg,wparam,lparam
 cmp [wmsg],WM_CONTEXTMENU
 je .context
 cmp [wmsg],WM_MOUSEHWHEEL
 je .hwheel
 cmp [wmsg],WM_MOUSEWHEEL
 jne .default
 mov eax,[wparam]
 test eax,MK_SHIFT
 jz .default
 sar eax,16
 test eax,eax
 js .right
 jmp .left
.hwheel:
 mov eax,[wparam]
 sar eax,16
 test eax,eax
 js .left
.right:
 invoke SendMessage,[hwnd],LVM_SCROLL,64,0
 xor eax,eax
 ret
.left:
 invoke SendMessage,[hwnd],LVM_SCROLL,-64,0
 xor eax,eax
 ret
.context:
 mov eax,[lparam]
 call ShowHighlightContextMenu
 xor eax,eax
 ret
.default:
 invoke CallWindowProc,[oldGridProc],[hwnd],[wmsg],[wparam],[lparam]
 ret
endp

proc HeaderProc uses ebx esi edi,hwnd,wmsg,wparam,lparam
 cmp [wmsg],WM_LBUTTONDBLCLK
 jne .default
 mov eax,[lparam]
 movsx edx,ax
 mov dword [headerHit],edx
 sar eax,16
 mov dword [headerHit+4],eax
 invoke SendMessage,[hwnd],HDM_HITTEST,0,headerHit
 test eax,eax
 js .default
 mov edx,dword [headerHit+8]
 test edx,HHT_ONDIVIDER or HHT_ONDIVOPEN
 jz .default
 mov edi,dword [headerHit+12]
 invoke SendMessage,[hwndData],LVM_SETCOLUMNWIDTH,edi,LVSCW_AUTOSIZE
 invoke SendMessage,[hwndData],LVM_GETCOLUMNWIDTH,edi,0
 cmp eax,28
 jae @f
 mov eax,28
@@:
 invoke SendMessage,[hwndGrid],LVM_SETCOLUMNWIDTH,edi,eax
 xor eax,eax
 ret
.default:
 invoke CallWindowProc,[oldHeaderProc],[hwnd],[wmsg],[wparam],[lparam]
 ret
endp

proc DelimiterWndProc uses ebx esi edi,hwnd,wmsg,wparam,lparam
 cmp [wmsg],WM_CREATE
 je .create
 cmp [wmsg],WM_COMMAND
 je .command
 cmp [wmsg],WM_CLOSE
 je .close
 cmp [wmsg],WM_DESTROY
 je .destroy
 invoke DefWindowProc,[hwnd],[wmsg],[wparam],[lparam]
 ret
.create:
 invoke CreateWindowEx,0,STATIC_W,delimiterPrompt,WS_CHILD or WS_VISIBLE,18,16,310,22,[hwnd],0,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,WS_EX_CLIENTEDGE,WINEDIT_CLASS,delimiterBuf,WS_CHILD or WS_VISIBLE or ES_AUTOHSCROLL,18,43,310,25,[hwnd],ID_DELIM_EDIT,[hInst],0
 mov [hwndDelimiterEdit],eax
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SendMessage,eax,EM_LIMITTEXT,1,0
 invoke CreateWindowEx,0,BUTTON_W,buttonOk,WS_CHILD or WS_VISIBLE or BS_DEFPUSHBUTTON,168,80,76,26,[hwnd],ID_DELIM_OK,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,0,BUTTON_W,buttonCancel,WS_CHILD or WS_VISIBLE,252,80,76,26,[hwnd],ID_DELIM_CANCEL,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SetFocus,[hwndDelimiterEdit]
 invoke SendMessage,[hwndDelimiterEdit],EM_SETSEL,0,-1
 xor eax,eax
 ret
.command:
 mov eax,[wparam]
 and eax,0FFFFh
 cmp eax,ID_DELIM_OK
 je .ok
 cmp eax,ID_DELIM_CANCEL
 je .close
 xor eax,eax
 ret
.ok:
 invoke GetWindowText,[hwndDelimiterEdit],delimiterBuf,3
 cmp word [delimiterBuf],0
 je .invalid
 cmp word [delimiterBuf+2],0
 jne .invalid
 mov ax,[delimiterBuf]
 mov [delimiterChar],ax
 mov [delimiterMode],DELIM_CUSTOM
 call ApplyDelimiterChoice
 jmp .close
.invalid:
 invoke MessageBox,[hwnd],delimiterInvalid,delimiterTitle,MB_OK or MB_ICONWARNING
 xor eax,eax
 ret
.close:
 invoke DestroyWindow,[hwnd]
 xor eax,eax
 ret
.destroy:
 mov [hwndDelimiter],0
 mov [hwndDelimiterEdit],0
 invoke EnableWindow,[hwndMain],TRUE
 invoke SetForegroundWindow,[hwndMain]
 xor eax,eax
 ret
endp

proc ColumnRuleWndProc uses ebx esi edi,hwnd,wmsg,wparam,lparam
 cmp [wmsg],WM_CREATE
 je .create
 cmp [wmsg],WM_COMMAND
 je .command
 cmp [wmsg],WM_CTLCOLOREDIT
 je .color
 cmp [wmsg],WM_CTLCOLORSTATIC
 je .color
 cmp [wmsg],WM_ERASEBKGND
 je .erase
 cmp [wmsg],WM_CLOSE
 je .close
 cmp [wmsg],WM_DESTROY
 je .destroy
 invoke DefWindowProc,[hwnd],[wmsg],[wparam],[lparam]
 ret
.create:
 invoke CreateWindowEx,0,STATIC_W,statusBuf,WS_CHILD or WS_VISIBLE,18,16,350,22,[hwnd],0,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,0,STATIC_W,columnRulePrompt,WS_CHILD or WS_VISIBLE,18,45,350,22,[hwnd],0,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,WS_EX_CLIENTEDGE,WINEDIT_CLASS,columnRuleBuf,WS_CHILD or WS_VISIBLE or ES_AUTOHSCROLL,18,70,350,25,[hwnd],ID_COLUMN_RULE_EDIT,[hInst],0
 mov [hwndColumnRuleEdit],eax
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SendMessage,eax,EM_LIMITTEXT,255,0
 invoke CreateWindowEx,0,BUTTON_W,buttonOk,WS_CHILD or WS_VISIBLE or BS_DEFPUSHBUTTON,208,110,76,26,[hwnd],ID_COLUMN_RULE_OK,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,0,BUTTON_W,buttonCancel,WS_CHILD or WS_VISIBLE,292,110,76,26,[hwnd],ID_COLUMN_RULE_CANCEL,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SetFocus,[hwndColumnRuleEdit]
 invoke SendMessage,[hwndColumnRuleEdit],EM_SETSEL,0,-1
 xor eax,eax
 ret
.command:
 mov eax,[wparam]
 and eax,0FFFFh
 cmp eax,ID_COLUMN_RULE_OK
 je .ok
 cmp eax,ID_COLUMN_RULE_CANCEL
 je .close
 xor eax,eax
 ret
.ok:
 invoke GetWindowText,[hwndColumnRuleEdit],columnRuleBuf,256
 cmp word [columnRuleBuf],0
 je .invalid
 call ApplyColumnRuleHighlight
 jmp .close
.invalid:
 invoke MessageBox,[hwnd],columnRuleInvalid,columnRuleTitle,MB_OK or MB_ICONWARNING
 xor eax,eax
 ret
.color:
 cmp [darkmode],0
 je .lightcolor
 invoke SetTextColor,[wparam],0E8E8E8h
 invoke SetBkColor,[wparam],202020h
 mov eax,[hDarkBrush]
 ret
.lightcolor:
 invoke SetTextColor,[wparam],0
 invoke SetBkColor,[wparam],0FFFFFFh
 mov eax,[hLightBrush]
 ret
.erase:
 invoke GetClientRect,[hwnd],cellRect
 cmp [darkmode],0
 je @f
 mov eax,[hDarkBrush]
 jmp .fillerase
@@:
 mov eax,[hLightBrush]
.fillerase:
 invoke FillRect,[wparam],cellRect,eax
 mov eax,1
 ret
.close:
 invoke DestroyWindow,[hwnd]
 xor eax,eax
 ret
.destroy:
 mov [hwndColumnRule],0
 mov [hwndColumnRuleEdit],0
 invoke EnableWindow,[hwndMain],TRUE
 invoke SetForegroundWindow,[hwndMain]
 xor eax,eax
 ret
endp

proc FilterWndProc uses ebx esi edi,hwnd,wmsg,wparam,lparam
 cmp [wmsg],WM_CREATE
 je .create
 cmp [wmsg],WM_COMMAND
 je .command
 cmp [wmsg],WM_CTLCOLOREDIT
 je .color
 cmp [wmsg],WM_CTLCOLORSTATIC
 je .color
 cmp [wmsg],WM_ERASEBKGND
 je .erase
 cmp [wmsg],WM_CLOSE
 je .close
 cmp [wmsg],WM_DESTROY
 je .destroy
 invoke DefWindowProc,[hwnd],[wmsg],[wparam],[lparam]
 ret
.create:
 invoke CreateWindowEx,0,STATIC_W,statusBuf,WS_CHILD or WS_VISIBLE,18,16,390,22,[hwnd],0,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,0,STATIC_W,filterPrompt,WS_CHILD or WS_VISIBLE,18,45,390,22,[hwnd],0,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,WS_EX_CLIENTEDGE,WINEDIT_CLASS,filterBuf,WS_CHILD or WS_VISIBLE or ES_AUTOHSCROLL,18,70,390,25,[hwnd],ID_FILTER_EDIT,[hInst],0
 mov [hwndFilterEdit],eax
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SendMessage,eax,EM_LIMITTEXT,255,0
 invoke CreateWindowEx,0,BUTTON_W,filterClear,WS_CHILD or WS_VISIBLE,124,110,112,26,[hwnd],ID_FILTER_CLEAR,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,0,BUTTON_W,buttonOk,WS_CHILD or WS_VISIBLE or BS_DEFPUSHBUTTON,244,110,76,26,[hwnd],ID_FILTER_OK,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke CreateWindowEx,0,BUTTON_W,buttonCancel,WS_CHILD or WS_VISIBLE,328,110,76,26,[hwnd],ID_FILTER_CANCEL,[hInst],0
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SetFocus,[hwndFilterEdit]
 invoke SendMessage,[hwndFilterEdit],EM_SETSEL,0,-1
 xor eax,eax
 ret
.command:
 mov eax,[wparam]
 and eax,0FFFFh
 cmp eax,ID_FILTER_OK
 je .ok
 cmp eax,ID_FILTER_CLEAR
 je .clear
 cmp eax,ID_FILTER_CANCEL
 je .close
 xor eax,eax
 ret
.ok:
 invoke GetWindowText,[hwndFilterEdit],filterBuf,256
 cmp word [filterBuf],0
 je .invalid
 mov eax,[filterDialogColumn]
 mov [filterColumn],eax
 call ApplyGridFilter
 jmp .close
.clear:
 mov [filterColumn],-1
 mov word [filterBuf],0
 call RebuildVisibleGrid
 jmp .close
.invalid:
 invoke MessageBox,[hwnd],filterInvalid,filterTitle,MB_OK or MB_ICONWARNING
 xor eax,eax
 ret
.color:
 cmp [darkmode],0
 je .lightcolor
 invoke SetTextColor,[wparam],0E8E8E8h
 invoke SetBkColor,[wparam],202020h
 mov eax,[hDarkBrush]
 ret
.lightcolor:
 invoke SetTextColor,[wparam],0
 invoke SetBkColor,[wparam],0FFFFFFh
 mov eax,[hLightBrush]
 ret
.erase:
 invoke GetClientRect,[hwnd],cellRect
 cmp [darkmode],0
 je @f
 mov eax,[hDarkBrush]
 jmp .fillerase
@@:
 mov eax,[hLightBrush]
.fillerase:
 invoke FillRect,[wparam],cellRect,eax
 mov eax,1
 ret
.close:
 invoke DestroyWindow,[hwnd]
 xor eax,eax
 ret
.destroy:
 mov [hwndFilter],0
 mov [hwndFilterEdit],0
 invoke EnableWindow,[hwndMain],TRUE
 invoke SetForegroundWindow,[hwndMain]
 xor eax,eax
 ret
endp

proc CellProc uses ebx esi edi,hwnd,wmsg,wparam,lparam
 cmp [wmsg],WM_KEYDOWN
 jne .default
 cmp [wparam],VK_RETURN
 je .commit
 cmp [wparam],VK_ESCAPE
 je .cancel
.default:
 invoke CallWindowProc,[oldCellProc],[hwnd],[wmsg],[wparam],[lparam]
 ret
.commit:
 mov [cellCancel],0
 invoke SetFocus,[hwndGrid]
 xor eax,eax
 ret
.cancel:
 mov [cellCancel],1
 invoke SetFocus,[hwndGrid]
 xor eax,eax
 ret
endp

MakeMenu:
 invoke CreateMenu
 mov [hMenuMain],eax
 invoke CreatePopupMenu
 mov ebx,eax
 mov [hMenuFile],eax
 invoke AppendMenu,ebx,MF_STRING,IDM_NEW,mNew
 invoke AppendMenu,ebx,MF_STRING,IDM_OPEN,mOpen
 invoke AppendMenu,ebx,MF_STRING,IDM_SAVE,mSave
 invoke AppendMenu,ebx,MF_STRING,IDM_SAVEAS,mSaveAs
 invoke AppendMenu,ebx,MF_STRING or MF_GRAYED,IDM_EXPORT_PDF,mExportPdf
 invoke AppendMenu,ebx,MF_SEPARATOR,0,0
 invoke AppendMenu,ebx,MF_STRING,IDM_EXIT,mExit
 invoke AppendMenu,[hMenuMain],MF_POPUP,ebx,menuFile
 invoke CreatePopupMenu
 mov ebx,eax
 invoke AppendMenu,ebx,MF_STRING,IDM_FIND_RAW,mFindRaw
 invoke AppendMenu,ebx,MF_STRING,IDM_FIND_GRID,mFindGrid
 invoke AppendMenu,ebx,MF_STRING,IDM_REPLACE,mReplace
 invoke AppendMenu,[hMenuMain],MF_POPUP,ebx,menuEdit
 invoke CreatePopupMenu
 mov eax,eax
 mov [hMenuView],eax
 invoke AppendMenu,eax,MF_STRING,IDM_RAW,mRaw
 invoke AppendMenu,[hMenuView],MF_STRING,IDM_GRID,mGrid
 invoke AppendMenu,[hMenuView],MF_SEPARATOR,0,0
 invoke AppendMenu,[hMenuView],MF_STRING,IDM_DARK,mDark
 invoke AppendMenu,[hMenuView],MF_STRING,IDM_WRAP,mWrap
 invoke AppendMenu,[hMenuView],MF_SEPARATOR,0,0
 invoke CreatePopupMenu
 mov [hMenuDelimiter],eax
 invoke AppendMenu,eax,MF_STRING or MF_CHECKED,IDM_DELIM_COMMA,mDelimComma
 invoke AppendMenu,[hMenuDelimiter],MF_STRING,IDM_DELIM_SEMICOLON,mDelimSemicolon
 invoke AppendMenu,[hMenuDelimiter],MF_STRING,IDM_DELIM_TAB,mDelimTab
 invoke AppendMenu,[hMenuDelimiter],MF_STRING,IDM_DELIM_CUSTOM,mDelimCustom
 invoke AppendMenu,[hMenuView],MF_POPUP,[hMenuDelimiter],mDelimiter
 invoke CreatePopupMenu
 mov [hMenuFont],eax
 invoke AppendMenu,eax,MF_STRING or MF_CHECKED,IDM_FONT_DEFAULT,mFontDefault
 invoke AppendMenu,[hMenuFont],MF_STRING,IDM_FONT_SEGOE,mFontSegoe
 invoke AppendMenu,[hMenuFont],MF_STRING,IDM_FONT_GEORGIA,mFontGeorgia
 invoke AppendMenu,[hMenuFont],MF_STRING,IDM_FONT_CONSOLAS,mFontConsolas
 invoke AppendMenu,[hMenuView],MF_POPUP,[hMenuFont],mFont
 invoke AppendMenu,[hMenuMain],MF_POPUP,[hMenuView],menuView
 invoke CreatePopupMenu
 mov ebx,eax
 invoke CreatePopupMenu
 mov esi,eax
 invoke AppendMenu,esi,MF_STRING,IDM_HRED,mRed
 invoke AppendMenu,esi,MF_STRING,IDM_HORANGE,mOrange
 invoke AppendMenu,esi,MF_STRING,IDM_HYELLOW,mYellow
 invoke AppendMenu,esi,MF_STRING,IDM_HGREEN,mGreen
 invoke CreatePopupMenu
 mov edi,eax
 invoke AppendMenu,edi,MF_STRING,IDM_HALL_RED,mAllRed
 invoke AppendMenu,edi,MF_STRING,IDM_HALL_ORANGE,mAllOrange
 invoke AppendMenu,edi,MF_STRING,IDM_HALL_YELLOW,mAllYellow
 invoke AppendMenu,edi,MF_STRING,IDM_HALL_GREEN,mAllGreen
 invoke AppendMenu,esi,MF_SEPARATOR,0,0
 invoke AppendMenu,esi,MF_POPUP,edi,mHighlightAll
 invoke CreatePopupMenu
 mov [tmpSize],eax
 invoke AppendMenu,eax,MF_STRING or MF_GRAYED,IDM_HCOL_RED,mColumnRed
 invoke AppendMenu,[tmpSize],MF_STRING or MF_GRAYED,IDM_HCOL_ORANGE,mColumnOrange
 invoke AppendMenu,[tmpSize],MF_STRING or MF_GRAYED,IDM_HCOL_YELLOW,mColumnYellow
 invoke AppendMenu,[tmpSize],MF_STRING or MF_GRAYED,IDM_HCOL_GREEN,mColumnGreen
 invoke AppendMenu,esi,MF_POPUP,[tmpSize],mHighlightColumn
 invoke AppendMenu,esi,MF_SEPARATOR,0,0
 invoke AppendMenu,esi,MF_STRING,IDM_HREMOVE,mRemoveHighlight
 invoke AppendMenu,esi,MF_STRING,IDM_HREMOVE_ALL,mRemoveAllHighlights
 invoke AppendMenu,ebx,MF_POPUP,esi,mHighlight
 invoke AppendMenu,ebx,MF_SEPARATOR,0,0
 invoke AppendMenu,ebx,MF_STRING,IDM_CHECKSUM,mChecksum
 invoke AppendMenu,[hMenuMain],MF_POPUP,ebx,menuTools
 invoke CreatePopupMenu
 mov ebx,eax
 invoke AppendMenu,ebx,MF_STRING,IDM_UPDATE,mUpdate
 invoke AppendMenu,ebx,MF_STRING,IDM_ABOUT,mAbout
 invoke AppendMenu,[hMenuMain],MF_POPUP,ebx,menuHelp
 ret

ShowDelimiterWindow:
 cmp [hwndDelimiter],0
 jne .focus
 mov ax,[delimiterChar]
 mov [delimiterBuf],ax
 mov word [delimiterBuf+2],0
 invoke EnableWindow,[hwndMain],FALSE
 invoke CreateWindowEx,WS_EX_DLGMODALFRAME,DELIMITER_CLASS,delimiterTitle,WS_POPUP or WS_CAPTION or WS_SYSMENU or WS_VISIBLE,CW_USEDEFAULT,CW_USEDEFAULT,360,150,[hwndMain],0,[hInst],0
 mov [hwndDelimiter],eax
.focus:
 invoke SetForegroundWindow,[hwndDelimiter]
 ret

ShowColumnRuleWindow:
 mov [highlightColor],eax
 cmp [viewMode],1
 jne .invalid
 mov eax,[cellCol]
 cmp eax,0
 jl .invalid
 cmp eax,[csvCols]
 jae .invalid
 mov [columnRuleColumn],eax
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_TEXT
 mov dword [lvcolumn+12],headerBuf
 mov dword [lvcolumn+16],256
 invoke SendMessage,[hwndData],LVM_GETCOLUMNW,[columnRuleColumn],lvcolumn
 mov edi,statusBuf
 mov esi,columnRuleSelected
 call StrCopyW
 mov esi,headerBuf
 call StrCatW
 cmp [hwndColumnRule],0
 jne .focus
 invoke EnableWindow,[hwndMain],FALSE
 invoke CreateWindowEx,WS_EX_DLGMODALFRAME,COLUMN_RULE_CLASS,columnRuleTitle,WS_POPUP or WS_CAPTION or WS_SYSMENU or WS_VISIBLE,CW_USEDEFAULT,CW_USEDEFAULT,400,185,[hwndMain],0,[hInst],0
 mov [hwndColumnRule],eax
.focus:
 invoke SetForegroundWindow,[hwndColumnRule]
 ret
.invalid:
 invoke MessageBox,[hwndMain],columnRuleGridOnly,columnRuleTitle,MB_OK or MB_ICONWARNING
 ret

ShowFilterWindow:
 cmp [viewMode],1
 jne .ret
 cmp eax,0
 jl .ret
 cmp eax,[csvCols]
 jae .ret
 mov [filterDialogColumn],eax
 cmp eax,[filterColumn]
 je .keepvalue
 mov word [filterBuf],0
.keepvalue:
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_TEXT
 mov dword [lvcolumn+12],headerBuf
 mov dword [lvcolumn+16],256
 invoke SendMessage,[hwndData],LVM_GETCOLUMNW,[filterDialogColumn],lvcolumn
 mov edi,statusBuf
 mov esi,filterSelected
 call StrCopyW
 mov esi,headerBuf
 call StrCatW
 cmp [hwndFilter],0
 jne .focus
 invoke EnableWindow,[hwndMain],FALSE
 invoke CreateWindowEx,WS_EX_DLGMODALFRAME,FILTER_CLASS,filterTitle,WS_POPUP or WS_CAPTION or WS_SYSMENU or WS_VISIBLE,CW_USEDEFAULT,CW_USEDEFAULT,440,185,[hwndMain],0,[hInst],0
 mov [hwndFilter],eax
.focus:
 invoke SetForegroundWindow,[hwndFilter]
.ret:
 ret

ApplyDelimiterChoice:
 invoke CheckMenuItem,[hMenuMain],IDM_DELIM_COMMA,MF_BYCOMMAND or MF_UNCHECKED
 invoke CheckMenuItem,[hMenuMain],IDM_DELIM_SEMICOLON,MF_BYCOMMAND or MF_UNCHECKED
 invoke CheckMenuItem,[hMenuMain],IDM_DELIM_TAB,MF_BYCOMMAND or MF_UNCHECKED
 invoke CheckMenuItem,[hMenuMain],IDM_DELIM_CUSTOM,MF_BYCOMMAND or MF_UNCHECKED
 cmp [delimiterMode],DELIM_SEMICOLON
 je .semicolon
 cmp [delimiterMode],DELIM_TAB
 je .tab
 cmp [delimiterMode],DELIM_CUSTOM
 je .custom
 invoke CheckMenuItem,[hMenuMain],IDM_DELIM_COMMA,MF_BYCOMMAND or MF_CHECKED
 jmp .refresh
.semicolon:
 invoke CheckMenuItem,[hMenuMain],IDM_DELIM_SEMICOLON,MF_BYCOMMAND or MF_CHECKED
 jmp .refresh
.tab:
 invoke CheckMenuItem,[hMenuMain],IDM_DELIM_TAB,MF_BYCOMMAND or MF_CHECKED
 jmp .refresh
.custom:
 invoke CheckMenuItem,[hMenuMain],IDM_DELIM_CUSTOM,MF_BYCOMMAND or MF_CHECKED
.refresh:
 cmp [viewMode],0
 je .ret
 call ShowGrid
.ret:
 ret

CreateSelectedFont:
 cmp [editorFontChoice],FONT_SEGOE
 je .segoe
 cmp [editorFontChoice],FONT_GEORGIA
 je .georgia
 cmp [editorFontChoice],FONT_CONSOLAS
 je .consolas
 invoke CreateFont,-16,0,0,0,FW_NORMAL,0,0,0,DEFAULT_CHARSET,OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,5,FIXED_PITCH or FF_MODERN,FONT_DEFAULT_FACE
 ret
.segoe:
 invoke CreateFont,-16,0,0,0,FW_NORMAL,0,0,0,DEFAULT_CHARSET,OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,5,DEFAULT_PITCH or FF_DONTCARE,FONT_SEGOE_FACE
 ret
.georgia:
 invoke CreateFont,-16,0,0,0,FW_NORMAL,0,0,0,DEFAULT_CHARSET,OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,5,DEFAULT_PITCH or FF_ROMAN,FONT_GEORGIA_FACE
 ret
.consolas:
 invoke CreateFont,-16,0,0,0,FW_NORMAL,0,0,0,DEFAULT_CHARSET,OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,5,FIXED_PITCH or FF_MODERN,FONT_CONSOLAS_FACE
 ret

ApplyFontChoice:
 cmp [hFont],0
 je .create
 invoke DeleteObject,[hFont]
.create:
 call CreateSelectedFont
 mov [hFont],eax
 invoke SendMessage,[hwndEdit],WM_SETFONT,[hFont],TRUE
 invoke SendMessage,[hwndGrid],WM_SETFONT,[hFont],TRUE
 invoke SendMessage,[hwndStatus],WM_SETFONT,[hFont],TRUE
 call ApplyRichEditFont
 call ApplyTheme
 invoke CheckMenuItem,[hMenuMain],IDM_FONT_DEFAULT,MF_BYCOMMAND or MF_UNCHECKED
 invoke CheckMenuItem,[hMenuMain],IDM_FONT_SEGOE,MF_BYCOMMAND or MF_UNCHECKED
 invoke CheckMenuItem,[hMenuMain],IDM_FONT_GEORGIA,MF_BYCOMMAND or MF_UNCHECKED
 invoke CheckMenuItem,[hMenuMain],IDM_FONT_CONSOLAS,MF_BYCOMMAND or MF_UNCHECKED
 cmp [editorFontChoice],FONT_SEGOE
 je .check_segoe
 cmp [editorFontChoice],FONT_GEORGIA
 je .check_georgia
 cmp [editorFontChoice],FONT_CONSOLAS
 je .check_consolas
 invoke CheckMenuItem,[hMenuMain],IDM_FONT_DEFAULT,MF_BYCOMMAND or MF_CHECKED
 ret
.check_segoe:
 invoke CheckMenuItem,[hMenuMain],IDM_FONT_SEGOE,MF_BYCOMMAND or MF_CHECKED
 ret
.check_georgia:
 invoke CheckMenuItem,[hMenuMain],IDM_FONT_GEORGIA,MF_BYCOMMAND or MF_CHECKED
 ret
.check_consolas:
 invoke CheckMenuItem,[hMenuMain],IDM_FONT_CONSOLAS,MF_BYCOMMAND or MF_CHECKED
 ret

ApplyRichEditFont:
 push dword [loading]
 mov [loading],1
 invoke RtlZeroMemory,charFmt,CHARFORMAT2W_SIZE
 mov dword [charFmt],CHARFORMAT2W_SIZE
 mov dword [charFmt+4],CFM_FACE
 cmp [editorFontChoice],FONT_SEGOE
 je .segoe
 cmp [editorFontChoice],FONT_GEORGIA
 je .georgia
 cmp [editorFontChoice],FONT_CONSOLAS
 je .consolas
 mov esi,FONT_DEFAULT_FACE
 jmp .copy
.segoe:
 mov esi,FONT_SEGOE_FACE
 jmp .copy
.georgia:
 mov esi,FONT_GEORGIA_FACE
 jmp .copy
.consolas:
 mov esi,FONT_CONSOLAS_FACE
.copy:
 mov edi,charFmt+26
 call StrCopyW
 invoke SendMessage,[hwndEdit],EM_SETCHARFORMAT,SCF_DEFAULT,charFmt
 invoke SendMessage,[hwndEdit],EM_SETCHARFORMAT,SCF_ALL,charFmt
 pop dword [loading]
 ret

Layout:
 invoke GetClientRect,[hwndMain],cellRect
 mov ebx,dword [cellRect+8]
 mov esi,dword [cellRect+12]
 sub esi,24
 invoke MoveWindow,[hwndEdit],0,0,ebx,esi,TRUE
 invoke MoveWindow,[hwndGrid],0,0,ebx,esi,TRUE
 invoke MoveWindow,[hwndStatus],6,esi,ebx,24,TRUE
 ret

ApplyTheme:
 push dword [loading]
 mov [loading],1
 cmp [darkmode],0
 je .light
 invoke CheckMenuItem,[hMenuMain],IDM_DARK,MF_BYCOMMAND or MF_CHECKED
 invoke SendMessage,[hwndEdit],EM_SETBKGNDCOLOR,0,202020h
 invoke SetWindowTheme,[hwndGrid],EMPTY_W,EMPTY_W
 invoke SendMessage,[hwndGrid],LVM_SETTEXTCOLOR,0,0E8E8E8h
 invoke SendMessage,[hwndGrid],LVM_SETBKCOLOR,0,202020h
 invoke SendMessage,[hwndGrid],LVM_SETTEXTBKCOLOR,0,202020h
 mov [textColor],0E8E8E8h
 call ApplyRichEditTextColor
 jmp .refresh
.light:
 invoke CheckMenuItem,[hMenuMain],IDM_DARK,MF_BYCOMMAND or MF_UNCHECKED
 invoke SetWindowTheme,[hwndGrid],EMPTY_W,EMPTY_W
 invoke SendMessage,[hwndEdit],EM_SETBKGNDCOLOR,1,0
 invoke SendMessage,[hwndGrid],LVM_SETTEXTCOLOR,0,0
 invoke SendMessage,[hwndGrid],LVM_SETBKCOLOR,0,0FFFFFFh
 invoke SendMessage,[hwndGrid],LVM_SETTEXTBKCOLOR,0,0FFFFFFh
 mov [textColor],000000h
 call ApplyRichEditTextColor
.refresh:
 pop dword [loading]
 cmp [viewMode],1
 jne @f
 invoke ShowWindow,[hwndGrid],SW_HIDE
 invoke ShowWindow,[hwndGrid],SW_SHOW
@@:
 invoke InvalidateRect,[hwndMain],0,TRUE
 ret

ApplyRichEditTextColor:
 invoke RtlZeroMemory,charFmt,CHARFORMAT2W_SIZE
 mov dword [charFmt],CHARFORMAT2W_SIZE
 mov dword [charFmt+4],CFM_COLOR
 mov dword [charFmt+8],0
 mov eax,[textColor]
 mov dword [charFmt+20],eax
 invoke SendMessage,[hwndEdit],EM_SETCHARFORMAT,SCF_DEFAULT,charFmt
 invoke SendMessage,[hwndEdit],EM_SETCHARFORMAT,SCF_ALL,charFmt
 ret

FormatGridStatus:
 mov edi,statusBuf
 mov esi,statusGrid
 call StrCopyW
 mov ax,' '
 stosw
 mov word [edi],0
 mov eax,[csvCols]
 call AppendUIntW
 mov esi,statusCols
 call StrCatW
 invoke SendMessage,[hwndGrid],LVM_GETITEMCOUNT,0,0
 call AppendUIntW
 mov esi,statusRows
 call StrCatW
 cmp [filterColumn],0
 jl .ret
 mov esi,filterActive
 call StrCatW
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_TEXT
 mov dword [lvcolumn+12],headerBuf
 mov dword [lvcolumn+16],256
 invoke SendMessage,[hwndData],LVM_GETCOLUMNW,[filterColumn],lvcolumn
 mov esi,headerBuf
 call StrCatW
 mov esi,filterEquals
 call StrCatW
 mov esi,filterBuf
 call StrCatW
 mov esi,filterRowsOf
 call StrCatW
 mov eax,[csvRows]
 call AppendUIntW
.ret:
 ret

ShowRaw:
 mov [viewMode],0
 invoke ShowWindow,[hwndGrid],SW_HIDE
 invoke ShowWindow,[hwndEdit],SW_SHOW
 invoke SetWindowText,[hwndStatus],statusRaw
 invoke CheckMenuItem,[hMenuMain],IDM_RAW,MF_BYCOMMAND or MF_CHECKED
 invoke CheckMenuItem,[hMenuMain],IDM_GRID,MF_BYCOMMAND or MF_UNCHECKED
 invoke EnableMenuItem,[hMenuMain],IDM_EXPORT_PDF,MF_BYCOMMAND or MF_GRAYED
 invoke EnableMenuItem,[hMenuMain],IDM_HCOL_RED,MF_BYCOMMAND or MF_GRAYED
 invoke EnableMenuItem,[hMenuMain],IDM_HCOL_ORANGE,MF_BYCOMMAND or MF_GRAYED
 invoke EnableMenuItem,[hMenuMain],IDM_HCOL_YELLOW,MF_BYCOMMAND or MF_GRAYED
 invoke EnableMenuItem,[hMenuMain],IDM_HCOL_GREEN,MF_BYCOMMAND or MF_GRAYED
 call ApplyRichEditFont
 call ApplyTheme
 invoke SetFocus,[hwndEdit]
 ret

ShowGrid:
 call CommitCellEdit
 call ParseCSVToGrid
 test eax,eax
 jz .ret
 mov [viewMode],1
 invoke ShowWindow,[hwndEdit],SW_HIDE
 invoke ShowWindow,[hwndGrid],SW_SHOW
 call FormatGridStatus
 invoke SetWindowText,[hwndStatus],statusBuf
 invoke CheckMenuItem,[hMenuMain],IDM_RAW,MF_BYCOMMAND or MF_UNCHECKED
 invoke CheckMenuItem,[hMenuMain],IDM_GRID,MF_BYCOMMAND or MF_CHECKED
 invoke EnableMenuItem,[hMenuMain],IDM_EXPORT_PDF,MF_BYCOMMAND or MF_ENABLED
 invoke EnableMenuItem,[hMenuMain],IDM_HCOL_RED,MF_BYCOMMAND or MF_ENABLED
 invoke EnableMenuItem,[hMenuMain],IDM_HCOL_ORANGE,MF_BYCOMMAND or MF_ENABLED
 invoke EnableMenuItem,[hMenuMain],IDM_HCOL_YELLOW,MF_BYCOMMAND or MF_ENABLED
 invoke EnableMenuItem,[hMenuMain],IDM_HCOL_GREEN,MF_BYCOMMAND or MF_ENABLED
 invoke SetFocus,[hwndGrid]
.ret:
 ret

RecreateEditor:
 ; Toggle RichEdit horizontal scrolling without replacing the document window.
 cmp [wordwrap],0
 je .off
 invoke CheckMenuItem,[hMenuMain],IDM_WRAP,MF_BYCOMMAND or MF_CHECKED
 invoke SendMessage,[hwndEdit],EM_SETTARGETDEVICE,0,0
 ret
.off:
 invoke CheckMenuItem,[hMenuMain],IDM_WRAP,MF_BYCOMMAND or MF_UNCHECKED
 invoke SendMessage,[hwndEdit],EM_SETTARGETDEVICE,0,1
 ret

UpdateTitle:
 mov edi,titleBuf
 mov esi,APP_TITLE
 call StrCopyW
 mov ax,' '
 stosw
 mov ax,'-'
 stosw
 mov ax,' '
 stosw
 cmp [modified],0
 je @f
 mov ax,'*'
 stosw
 mov ax,' '
 stosw
@@:
 cmp word [filePath],0
 jne .path
 mov esi,untitled
 jmp .copy
.path:
 mov esi,filePath
.copy:
 call StrCopyW
 invoke SetWindowText,[hwndMain],titleBuf
 ret

NewDocument:
 mov [filterColumn],-1
 mov word [filterBuf],0
 mov [loading],1
 invoke SetWindowText,[hwndEdit],0
 mov [loading],0
 mov word [filePath],0
 mov [modified],0
 mov [encoding],ENC_UTF8
 mov [hadBom],1
 call ClearGrid
 call ShowRaw
 call UpdateTitle
 ret

ConfirmDiscard:
 cmp [modified],0
 jne .ask
 mov eax,1
 ret
.ask:
 invoke MessageBox,[hwndMain],savePrompt,saveTitle,MB_YESNOCANCEL or MB_ICONQUESTION
 cmp eax,IDCANCEL
 je .no
 cmp eax,IDNO
 je .yes
 call SaveDocument
 test eax,eax
 jz .no
.yes:
 mov eax,1
 ret
.no:
 xor eax,eax
 ret

ChooseOpen:
 invoke RtlZeroMemory,ofn,sizeof.OPENFILENAME
 mov [ofn.lStructSize],sizeof.OPENFILENAME
 mov eax,[hwndMain]
 mov [ofn.hwndOwner],eax
 mov [ofn.lpstrFilter],filterCsv
 mov [ofn.lpstrFile],filePath
 mov [ofn.nMaxFile],260
 mov [ofn.Flags],OFN_FILEMUSTEXIST or OFN_PATHMUSTEXIST or OFN_HIDEREADONLY
 mov [ofn.lpstrDefExt],defaultExt
 mov word [filePath],0
 invoke GetOpenFileName,ofn
 test eax,eax
 jz .ret
 call OpenFileDocument
.ret:
 ret

ChooseSave:
 invoke RtlZeroMemory,ofn,sizeof.OPENFILENAME
 mov [ofn.lStructSize],sizeof.OPENFILENAME
 mov eax,[hwndMain]
 mov [ofn.hwndOwner],eax
 mov [ofn.lpstrFilter],filterCsv
 mov [ofn.lpstrFile],filePath
 mov [ofn.nMaxFile],260
 mov [ofn.Flags],OFN_PATHMUSTEXIST or OFN_OVERWRITEPROMPT
 mov [ofn.lpstrDefExt],defaultExt
 invoke GetSaveFileName,ofn
 test eax,eax
 jz .fail
 call WriteFileDocument
 ret
.fail:
 xor eax,eax
 ret

ChooseExportPDF:
 cmp [viewMode],1
 jne .fail
 invoke RtlZeroMemory,ofn,sizeof.OPENFILENAME
 mov [ofn.lStructSize],sizeof.OPENFILENAME
 mov eax,[hwndMain]
 mov [ofn.hwndOwner],eax
 mov [ofn.lpstrFilter],filterPdf
 mov [ofn.lpstrFile],pdfPath
 mov [ofn.nMaxFile],260
 mov [ofn.Flags],OFN_PATHMUSTEXIST or OFN_OVERWRITEPROMPT
 mov [ofn.lpstrDefExt],pdfExt
 mov word [pdfPath],0
 invoke GetSaveFileName,ofn
 test eax,eax
 jz .fail
 call ExportGridPDF
 ret
.fail:
 xor eax,eax
 ret

ExportGridPDF:
 cmp [viewMode],1
 jne .fail
 call CommitCellEdit
 invoke SendMessage,[hwndGrid],LVM_GETITEMCOUNT,0,0
 mov [pdfTotalRows],eax
 invoke CreateDC,pdfDriver,pdfPrinter,0,0
 test eax,eax
 jz .fail
 mov [pdfDC],eax
 invoke GetDeviceCaps,eax,8
 mov [pdfPageWidth],eax
 invoke GetDeviceCaps,[pdfDC],10
 mov [pdfPageHeight],eax
 invoke GetDeviceCaps,[pdfDC],88
 mov [pdfDpiX],eax
 invoke GetDeviceCaps,[pdfDC],90
 mov [pdfDpiY],eax
 mov eax,[pdfDpiX]
 shr eax,1
 mov [pdfMarginX],eax
 mov eax,[pdfDpiY]
 shr eax,1
 mov [pdfMarginY],eax
 invoke MulDiv,9,[pdfDpiY],72
 neg eax
 invoke CreateFont,eax,0,0,0,FW_NORMAL,0,0,0,DEFAULT_CHARSET,OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,5,DEFAULT_PITCH or FF_SWISS,FONT_SEGOE_FACE
 mov [pdfFont],eax
 invoke SelectObject,[pdfDC],eax
 mov [pdfOldFont],eax
 invoke CreateSolidBrush,0E8E8E8h
 mov [pdfHeaderBrush],eax
 invoke SetBkMode,[pdfDC],1
 invoke SetTextColor,[pdfDC],000000h
 invoke MulDiv,18,[pdfDpiY],72
 mov [pdfRowHeight],eax
 mov eax,[pdfPageWidth]
 mov edx,[pdfMarginX]
 shl edx,1
 sub eax,edx
 mov [tmpSize],eax
 invoke MulDiv,100,[pdfDpiX],72
 mov ebx,eax
 mov eax,[tmpSize]
 xor edx,edx
 div ebx
 test eax,eax
 jnz @f
 mov eax,1
@@:
 cmp eax,[csvCols]
 jbe @f
 mov eax,[csvCols]
 @@:
 mov [pdfColsPerPage],eax
 mov eax,[tmpSize]
 xor edx,edx
 div [pdfColsPerPage]
 mov [pdfCellWidth],eax
 mov eax,[pdfPageHeight]
 mov edx,[pdfMarginY]
 shl edx,1
 sub eax,edx
 xor edx,edx
 div [pdfRowHeight]
 dec eax
 cmp eax,1
 jae @f
 mov eax,1
 @@:
 mov [pdfRowsPerPage],eax
 invoke RtlZeroMemory,pdfDocInfo,20
 mov dword [pdfDocInfo],20
 mov dword [pdfDocInfo+4],pdfDocName
 mov eax,pdfPath
 mov dword [pdfDocInfo+8],eax
 invoke StartDoc,[pdfDC],pdfDocInfo
 test eax,eax
 jle .cleanup_fail
 mov [pdfColStart],0
.colpage:
 mov [pdfRowStart],0
.rowpage:
 invoke StartPage,[pdfDC]
 test eax,eax
 jle .abort
 mov [pdfLocalCol],0
.header:
 mov eax,[pdfColStart]
 add eax,[pdfLocalCol]
 cmp eax,[csvCols]
 jae .rows
 mov [pdfCurCol],eax
 mov [pdfCurRow],-1
 mov eax,[pdfMarginY]
 mov [pdfY],eax
 call DrawPdfCell
 inc [pdfLocalCol]
 mov eax,[pdfLocalCol]
 cmp eax,[pdfColsPerPage]
 jb .header
.rows:
 xor edi,edi
.row:
 cmp edi,[pdfRowsPerPage]
 jae .endpage
 mov eax,[pdfRowStart]
 add eax,edi
 cmp eax,[pdfTotalRows]
 jae .endpage
 mov [pdfCurRow],eax
 mov eax,edi
 inc eax
 imul eax,[pdfRowHeight]
 add eax,[pdfMarginY]
 mov [pdfY],eax
 mov [pdfLocalCol],0
.cell:
 mov eax,[pdfColStart]
 add eax,[pdfLocalCol]
 cmp eax,[csvCols]
 jae .nextrow
 mov [pdfCurCol],eax
 call DrawPdfCell
 inc [pdfLocalCol]
 mov eax,[pdfLocalCol]
 cmp eax,[pdfColsPerPage]
 jb .cell
.nextrow:
 inc edi
 jmp .row
.endpage:
 invoke EndPage,[pdfDC]
 cmp [pdfTotalRows],0
 je .nextcolpage
 mov eax,[pdfRowsPerPage]
 add [pdfRowStart],eax
 mov eax,[pdfRowStart]
 cmp eax,[pdfTotalRows]
 jb .rowpage
.nextcolpage:
 mov eax,[pdfColsPerPage]
 add [pdfColStart],eax
 mov eax,[pdfColStart]
 cmp eax,[csvCols]
 jb .colpage
 invoke EndDoc,[pdfDC]
 call CleanupPdfObjects
 mov eax,1
 ret
.abort:
 invoke AbortDoc,[pdfDC]
.cleanup_fail:
 call CleanupPdfObjects
.fail:
 invoke MessageBox,[hwndMain],pdfFail,pdfTitle,MB_OK or MB_ICONERROR
 xor eax,eax
 ret

CleanupPdfObjects:
 cmp [pdfOldFont],0
 je @f
 invoke SelectObject,[pdfDC],[pdfOldFont]
@@:
 cmp [pdfFont],0
 je @f
 invoke DeleteObject,[pdfFont]
 mov [pdfFont],0
@@:
 cmp [pdfHeaderBrush],0
 je @f
 invoke DeleteObject,[pdfHeaderBrush]
 mov [pdfHeaderBrush],0
@@:
 cmp [pdfDC],0
 je @f
 invoke DeleteDC,[pdfDC]
 mov [pdfDC],0
 @@:
 mov [pdfOldFont],0
 ret

proc DrawPdfCell uses ebx esi edi
 mov eax,[pdfLocalCol]
 imul eax,[pdfCellWidth]
 add eax,[pdfMarginX]
 mov dword [pdfRect],eax
 mov edx,[pdfY]
 mov dword [pdfRect+4],edx
 add eax,[pdfCellWidth]
 mov dword [pdfRect+8],eax
 add edx,[pdfRowHeight]
 mov dword [pdfRect+12],edx
 cmp [pdfCurRow],-1
 jne .datarow
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_TEXT
 mov dword [lvcolumn+12],fieldBuf
 mov dword [lvcolumn+16],4096
 invoke SendMessage,[hwndGrid],LVM_GETCOLUMNW,[pdfCurCol],lvcolumn
 invoke FillRect,[pdfDC],pdfRect,[pdfHeaderBrush]
 jmp .frame
.datarow:
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov eax,[pdfCurRow]
 mov dword [lvitem+4],eax
 mov eax,[pdfCurCol]
 mov dword [lvitem+8],eax
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 invoke SendMessage,[hwndGrid],LVM_GETITEMTEXTW,[pdfCurRow],lvitem
 cmp [gridHighlightPtr],0
 je .frame
 mov eax,[pdfCurRow]
 call GetVisibleSourceRow
 cmp eax,0
 jl .frame
 imul eax,[csvCols]
 add eax,[pdfCurCol]
 shl eax,2
 add eax,[gridHighlightPtr]
 mov eax,[eax]
 test eax,eax
 jz .frame
 invoke CreateSolidBrush,eax
 mov [pdfHighlightBrush],eax
 invoke FillRect,[pdfDC],pdfRect,eax
 invoke DeleteObject,[pdfHighlightBrush]
 mov [pdfHighlightBrush],0
.frame:
 invoke GetStockObject,4
 invoke FrameRect,[pdfDC],pdfRect,eax
 mov eax,[pdfDpiX]
 mov ecx,48
 xor edx,edx
 div ecx
 add dword [pdfRect],eax
 sub dword [pdfRect+8],eax
 invoke DrawText,[pdfDC],fieldBuf,-1,pdfRect,08824h
 ret
endp

SaveDocument:
 cmp word [filePath],0
 je ChooseSave
 call WriteFileDocument
 ret

OpenFileDocument:
 invoke CreateFile,filePath,GENERIC_READ,FILE_SHARE_READ,0,OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,0
 cmp eax,INVALID_HANDLE_VALUE
 je .fail
 mov [hFile],eax
 invoke GetFileSize,eax,0
 mov [tmpSize],eax
 inc eax
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 test eax,eax
 jz .closefail
 mov [rawPtr],eax
 invoke ReadFile,[hFile],[rawPtr],[tmpSize],bytesIO,0
 invoke CloseHandle,[hFile]
 mov [hFile],0
 mov esi,[rawPtr]
 mov eax,[tmpSize]
 mov [encoding],ENC_UTF8
 mov [hadBom],0
 cmp eax,2
 jb .utf8
 cmp word [esi],0FEFFh
 je .utf16le
 cmp word [esi],0FFFEh
 je .utf16be
 cmp eax,3
 jb .utf8
 cmp byte [esi],0EFh
 jne .utf8
 cmp byte [esi+1],0BBh
 jne .utf8
 cmp byte [esi+2],0BFh
 jne .utf8
 add esi,3
 sub eax,3
 mov [hadBom],1
.utf8:
 mov [tmpLen],eax
 invoke MultiByteToWideChar,CP_UTF8,0,esi,eax,0,0
 inc eax
 shl eax,1
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [textPtr],eax
 invoke MultiByteToWideChar,CP_UTF8,0,esi,[tmpLen],[textPtr],eax
 jmp .set
.utf16le:
 mov [encoding],ENC_UTF16LE
 mov [hadBom],1
 add esi,2
 sub eax,2
 add eax,2
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [textPtr],eax
 mov edi,eax
 mov ecx,[tmpSize]
 sub ecx,2
 shr ecx,1
 rep movsw
 jmp .set
.utf16be:
 mov [encoding],ENC_UTF16BE
 mov [hadBom],1
 add esi,2
 sub eax,2
 add eax,2
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [textPtr],eax
 mov edi,eax
 mov ecx,[tmpSize]
 sub ecx,2
 shr ecx,1
.swap:
 lodsw
 xchg al,ah
 stosw
 loop .swap
.set:
 mov [loading],1
 invoke SetWindowText,[hwndEdit],[textPtr]
 mov [loading],0
 invoke GlobalFree,[textPtr]
 invoke GlobalFree,[rawPtr]
 mov [textPtr],0
 mov [rawPtr],0
 mov [modified],0
 mov [filterColumn],-1
 mov word [filterBuf],0
 call ShowGrid
 call UpdateTitle
 mov eax,1
 ret
.closefail:
 invoke CloseHandle,[hFile]
.fail:
 invoke MessageBox,[hwndMain],openFail,APP_TITLE,MB_OK or MB_ICONERROR
 xor eax,eax
 ret

WriteFileDocument:
 call CommitCellEdit
 invoke SendMessage,[hwndEdit],WM_GETTEXTLENGTH,0,0
 mov [tmpLen],eax
 inc eax
 shl eax,1
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [textPtr],eax
 mov eax,[tmpLen]
 inc eax
 invoke SendMessage,[hwndEdit],WM_GETTEXT,eax,[textPtr]
 invoke CreateFile,filePath,GENERIC_WRITE,0,0,CREATE_ALWAYS,FILE_ATTRIBUTE_NORMAL,0
 cmp eax,INVALID_HANDLE_VALUE
 je .failfree
 mov [hFile],eax
 cmp [encoding],ENC_UTF16LE
 je .save16le
 cmp [encoding],ENC_UTF16BE
 je .save16be
 cmp [hadBom],0
 je .utf8body
 mov dword [statusBuf],0BFBBEFh
 invoke WriteFile,[hFile],statusBuf,3,bytesIO,0
.utf8body:
 invoke WideCharToMultiByte,CP_UTF8,0,[textPtr],[tmpLen],0,0,0,0
 mov [tmpSize],eax
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [convPtr],eax
 invoke WideCharToMultiByte,CP_UTF8,0,[textPtr],[tmpLen],[convPtr],[tmpSize],0,0
 invoke WriteFile,[hFile],[convPtr],[tmpSize],bytesIO,0
 invoke GlobalFree,[convPtr]
 jmp .saved
.save16le:
 mov word [statusBuf],0FEFFh
 invoke WriteFile,[hFile],statusBuf,2,bytesIO,0
 mov eax,[tmpLen]
 shl eax,1
 invoke WriteFile,[hFile],[textPtr],eax,bytesIO,0
 jmp .saved
.save16be:
 mov word [statusBuf],0FFFEh
 invoke WriteFile,[hFile],statusBuf,2,bytesIO,0
 mov eax,[tmpLen]
 shl eax,1
 invoke GlobalAlloc,GMEM_FIXED,eax
 mov [convPtr],eax
 mov esi,[textPtr]
 mov edi,eax
 mov ecx,[tmpLen]
.beswap:
 lodsw
 xchg al,ah
 stosw
 loop .beswap
 mov eax,[tmpLen]
 shl eax,1
 invoke WriteFile,[hFile],[convPtr],eax,bytesIO,0
 invoke GlobalFree,[convPtr]
.saved:
 invoke CloseHandle,[hFile]
 invoke GlobalFree,[textPtr]
 mov [modified],0
 call UpdateTitle
 mov eax,1
 ret
.failfree:
 invoke GlobalFree,[textPtr]
 invoke MessageBox,[hwndMain],saveFail,APP_TITLE,MB_OK or MB_ICONERROR
 xor eax,eax
 ret

ClearGrid:
 cmp [gridHighlightPtr],0
 je @f
 invoke GlobalFree,[gridHighlightPtr]
 mov [gridHighlightPtr],0
@@:
 mov [gridFindRow],-1
 mov [gridFindCol],-1
 invoke SendMessage,[hwndGrid],LVM_DELETEALLITEMS,0,0
 invoke SendMessage,[hwndData],LVM_DELETEALLITEMS,0,0
.cols:
 invoke SendMessage,[hwndGrid],LVM_DELETECOLUMN,0,0
 test eax,eax
 jnz .cols
.datacols:
 invoke SendMessage,[hwndData],LVM_DELETECOLUMN,0,0
 test eax,eax
 jnz .datacols
 mov [csvCols],0
 mov [csvRows],0
 ret

CloneGridToData:
 xor edi,edi
.column:
 cmp edi,[csvCols]
 jae .rows
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_FMT or LVCF_WIDTH or LVCF_TEXT or LVCF_SUBITEM
 mov dword [lvcolumn+8],140
 mov dword [lvcolumn+12],headerBuf
 mov dword [lvcolumn+16],256
 mov dword [lvcolumn+20],edi
 invoke SendMessage,[hwndGrid],LVM_GETCOLUMNW,edi,lvcolumn
 invoke SendMessage,[hwndData],LVM_INSERTCOLUMNW,edi,lvcolumn
 inc edi
 jmp .column
.rows:
 xor ebx,ebx
.row:
 cmp ebx,[csvRows]
 jae .done
 xor edi,edi
.cell:
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov dword [lvitem+4],ebx
 mov dword [lvitem+8],edi
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 invoke SendMessage,[hwndGrid],LVM_GETITEMTEXTW,ebx,lvitem
 test edi,edi
 jnz .subitem
 or dword [lvitem],LVIF_PARAM
 mov dword [lvitem+32],ebx
 invoke SendMessage,[hwndData],LVM_INSERTITEMW,0,lvitem
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_PARAM
 mov dword [lvitem+4],ebx
 mov dword [lvitem+32],ebx
 invoke SendMessage,[hwndGrid],LVM_SETITEMW,0,lvitem
 jmp .nextcell
.subitem:
 invoke SendMessage,[hwndData],LVM_SETITEMTEXTW,ebx,lvitem
.nextcell:
 inc edi
 cmp edi,[csvCols]
 jb .cell
 inc ebx
 jmp .row
.done:
 ret

GetVisibleSourceRow:
 push edx
 mov [sourceRowTemp],eax
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_PARAM
 mov eax,[sourceRowTemp]
 mov dword [lvitem+4],eax
 invoke SendMessage,[hwndGrid],LVM_GETITEMW,0,lvitem
 test eax,eax
 jz .invalid
 mov eax,dword [lvitem+32]
 pop edx
 ret
.invalid:
 mov eax,-1
 pop edx
 ret

UpdateFilterHeaders:
 xor edi,edi
.loop:
 cmp edi,[csvCols]
 jae .done
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_TEXT
 mov dword [lvcolumn+12],headerBuf
 mov dword [lvcolumn+16],256
 invoke SendMessage,[hwndData],LVM_GETCOLUMNW,edi,lvcolumn
 cmp edi,[filterColumn]
 jne .set
 mov edi,headerBuf
 mov esi,filterMarker
 call StrCatW
 mov edi,[filterColumn]
.set:
 invoke SendMessage,[hwndGrid],LVM_SETCOLUMNW,edi,lvcolumn
 inc edi
 jmp .loop
.done:
 ret

ApplyGridFilter:
 mov eax,[filterColumn]
 cmp eax,0
 jl RebuildVisibleGrid
 cmp eax,[csvCols]
 jb RebuildVisibleGrid
 mov [filterColumn],-1
 mov word [filterBuf],0

RebuildVisibleGrid:
 invoke SendMessage,[hwndGrid],LVM_DELETEALLITEMS,0,0
 xor ebx,ebx
 xor edi,edi
.source_row:
 cmp ebx,[csvRows]
 jae .done_rows
 cmp [filterColumn],0
 jl .copy_row
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov dword [lvitem+4],ebx
 mov eax,[filterColumn]
 mov dword [lvitem+8],eax
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 invoke SendMessage,[hwndData],LVM_GETITEMTEXTW,ebx,lvitem
 call EqualsFilterTextI
 test eax,eax
 jz .next_source
.copy_row:
 xor esi,esi
.copy_cell:
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov dword [lvitem+4],ebx
 mov dword [lvitem+8],esi
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 invoke SendMessage,[hwndData],LVM_GETITEMTEXTW,ebx,lvitem
 mov dword [lvitem+4],edi
 test esi,esi
 jnz .copy_subitem
 or dword [lvitem],LVIF_PARAM
 mov dword [lvitem+32],ebx
 invoke SendMessage,[hwndGrid],LVM_INSERTITEMW,0,lvitem
 jmp .next_cell
.copy_subitem:
 invoke SendMessage,[hwndGrid],LVM_SETITEMTEXTW,edi,lvitem
.next_cell:
 inc esi
 cmp esi,[csvCols]
 jb .copy_cell
 inc edi
.next_source:
 inc ebx
 jmp .source_row
.done_rows:
 mov [cellRow],-1
 mov [cellCol],-1
 mov [gridFindRow],-1
 mov [gridFindCol],-1
 call UpdateFilterHeaders
 call FormatGridStatus
 invoke SetWindowText,[hwndStatus],statusBuf
 invoke InvalidateRect,[hwndGrid],0,TRUE
 ret

EqualsFilterTextI:
 push esi
 push edi
 mov esi,fieldBuf
 mov edi,filterBuf
.compare:
 mov ax,[esi]
 mov dx,[edi]
 cmp ax,'A'
 jb @f
 cmp ax,'Z'
 ja @f
 add ax,32
@@:
 cmp dx,'A'
 jb @f
 cmp dx,'Z'
 ja @f
 add dx,32
@@:
 cmp ax,dx
 jne .no
 test ax,ax
 jz .yes
 add esi,2
 add edi,2
 jmp .compare
.yes:
 mov eax,1
 jmp .ret
.no:
 xor eax,eax
.ret:
 pop edi
 pop esi
 ret

GetEditorText:
 invoke SendMessage,[hwndEdit],WM_GETTEXTLENGTH,0,0
 mov [tmpLen],eax
 inc eax
 shl eax,1
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [textPtr],eax
 mov eax,[tmpLen]
 inc eax
 invoke SendMessage,[hwndEdit],WM_GETTEXT,eax,[textPtr]
 mov eax,[textPtr]
 mov [csvPtr],eax
 mov ecx,[tmpLen]
 lea eax,[eax+ecx*2]
 mov [csvEnd],eax
 ret

ParseCSVToGrid:
 call GetEditorText
 call ClearGrid
 cmp [tmpLen],0
 jne .scan
 invoke GlobalFree,[textPtr]
 xor eax,eax
 ret
.scan:
 mov ebx,0
 mov edx,0
.scanfield:
 call CsvNextField
 inc edx
 cmp edx,256
 jbe @f
 mov edx,256
@@:
 cmp [csvDelim],1
 je .scanfield
 cmp edx,ebx
 jbe @f
 mov ebx,edx
 @@:
 xor edx,edx
 cmp [csvDelim],3
 jne .scanfield
 test ebx,ebx
 jnz .columns
 invoke GlobalFree,[textPtr]
 xor eax,eax
 ret
.columns:
 mov [csvCols],ebx
 mov eax,[textPtr]
 mov [csvPtr],eax
 xor edi,edi
.header:
 call CsvNextField
 cmp word [fieldBuf],0
 jne .havehead
 call MakeColumnName
 mov esi,headerBuf
 jmp .inscol
.havehead:
 mov esi,fieldBuf
.inscol:
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_FMT or LVCF_WIDTH or LVCF_TEXT or LVCF_SUBITEM
 mov dword [lvcolumn+8],140
 mov dword [lvcolumn+12],esi
 mov dword [lvcolumn+20],edi
 invoke SendMessage,[hwndGrid],LVM_INSERTCOLUMNW,edi,lvcolumn
 inc edi
 cmp [csvDelim],1
 jne .fillheads
 cmp edi,[csvCols]
 jb .header
.fillheads:
 cmp edi,[csvCols]
 jae .rows
 call MakeColumnName
 mov esi,headerBuf
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_FMT or LVCF_WIDTH or LVCF_TEXT or LVCF_SUBITEM
 mov dword [lvcolumn+8],140
 mov dword [lvcolumn+12],esi
 mov dword [lvcolumn+20],edi
 invoke SendMessage,[hwndGrid],LVM_INSERTCOLUMNW,edi,lvcolumn
 inc edi
 jmp .fillheads
.rows:
 xor ebx,ebx
 ; If header parsing stopped on comma only because of the 256-column cap,
 ; consume the remainder of that record before adding data rows.
 cmp [csvDelim],2
 je .rowstart
 cmp [csvDelim],3
 je .done
.skiphead:
 call CsvNextField
 cmp [csvDelim],1
 je .skiphead
.rowstart:
 mov eax,[csvPtr]
 cmp eax,[csvEnd]
 jae .done
 xor edi,edi
.field:
 call CsvNextField
 cmp edi,[csvCols]
 jae .afterfield
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov dword [lvitem+4],ebx
 mov dword [lvitem+8],edi
 mov dword [lvitem+20],fieldBuf
 test edi,edi
 jnz .subitem
 invoke SendMessage,[hwndGrid],LVM_INSERTITEMW,0,lvitem
 jmp .afterfield
.subitem:
 invoke SendMessage,[hwndGrid],LVM_SETITEMTEXTW,ebx,lvitem
.afterfield:
 inc edi
 cmp [csvDelim],1
 je .field
 inc ebx
 cmp [csvDelim],3
 jne .rowstart
.done:
 mov [csvRows],ebx
 mov eax,[csvCols]
 mul ebx
 jc .nohighlights
 shl eax,2
 jc .nohighlights
 test eax,eax
 jz .nohighlights
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [gridHighlightPtr],eax
.nohighlights:
 call CloneGridToData
 cmp [filterColumn],0
 jl @f
 call ApplyGridFilter
@@:
 invoke GlobalFree,[textPtr]
 mov [textPtr],0
 mov eax,1
 ret

CsvNextField:
 ; Output fieldBuf and csvDelim: 1 comma, 2 record end, 3 EOF.
 push ebx
 push esi
 push edi
 mov esi,[csvPtr]
 mov edi,fieldBuf
 xor ebx,ebx
 mov [csvDelim],3
 cmp esi,[csvEnd]
 jae .finish
 cmp word [esi],'"'
 jne .plain
 add esi,2
.quoted:
 cmp esi,[csvEnd]
 jae .finish
 mov ax,[esi]
 add esi,2
 cmp ax,'"'
 jne .putq
 cmp esi,[csvEnd]
 jae .afterquote
 cmp word [esi],'"'
 jne .afterquote
 add esi,2
 mov ax,'"'
.putq:
 cmp ebx,4095
 jae .quoted
 stosw
 inc ebx
 jmp .quoted
.afterquote:
 cmp esi,[csvEnd]
 jae .finish
 mov ax,[delimiterChar]
 cmp word [esi],ax
 je .comma
 cmp word [esi],13
 je .cr
 cmp word [esi],10
 je .lf
 ; Be liberal with trailing whitespace/invalid data after a closing quote.
 mov ax,[esi]
 add esi,2
 cmp ebx,4095
 jae .afterquote
 stosw
 inc ebx
 jmp .afterquote
.plain:
 cmp esi,[csvEnd]
 jae .finish
 mov ax,[esi]
 cmp ax,[delimiterChar]
 je .comma
 cmp ax,13
 je .cr
 cmp ax,10
 je .lf
 add esi,2
 cmp ebx,4095
 jae .plain
 stosw
 inc ebx
 jmp .plain
.comma:
 add esi,2
 mov [csvDelim],1
 jmp .finish
.cr:
 add esi,2
 cmp esi,[csvEnd]
 jae @f
 cmp word [esi],10
 jne @f
 add esi,2
@@:
 mov [csvDelim],2
 jmp .finish
.lf:
 add esi,2
 mov [csvDelim],2
.finish:
 mov word [edi],0
 mov [csvPtr],esi
 pop edi
 pop esi
 pop ebx
 ret

MakeColumnName:
 push ecx
 push edi
 mov ecx,edi
 mov edi,headerBuf
 mov esi,columnTxt
 call StrCopyW
 mov eax,ecx
 inc eax
 call AppendUIntW
 pop edi
 pop ecx
 ret

BeginCellEdit:
 cmp [hwndCell],0
 jne .ret
 mov dword [cellRect],LVIR_BOUNDS
 mov eax,[cellCol]
 mov dword [cellRect+4],eax
 invoke SendMessage,[hwndGrid],LVM_GETSUBITEMRECT,[cellRow],cellRect
 test eax,eax
 jz .ret
 invoke MapWindowPoints,[hwndGrid],[hwndMain],cellRect,2
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov eax,[cellRow]
 mov dword [lvitem+4],eax
 mov eax,[cellCol]
 mov dword [lvitem+8],eax
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 invoke SendMessage,[hwndGrid],LVM_GETITEMTEXTW,[cellRow],lvitem
 mov eax,dword [cellRect+8]
 sub eax,dword [cellRect]
 mov edx,dword [cellRect+12]
 sub edx,dword [cellRect+4]
 invoke CreateWindowEx,WS_EX_CLIENTEDGE,WINEDIT_CLASS,fieldBuf,WS_CHILD or WS_VISIBLE or ES_AUTOHSCROLL,dword [cellRect],dword [cellRect+4],eax,edx,[hwndMain],ID_CELL,[hInst],0
 mov [hwndCell],eax
 invoke SendMessage,eax,WM_SETFONT,[hFont],TRUE
 invoke SetWindowLong,[hwndCell],GWLP_WNDPROC,CellProc
 mov [oldCellProc],eax
 mov [cellCancel],0
 invoke SetFocus,[hwndCell]
 invoke SendMessage,[hwndCell],EM_SETSEL,0,-1
.ret:
 ret

CommitCellEdit:
 cmp [hwndCell],0
 je .ret
 cmp [cellCancel],0
 jne .destroy
 invoke GetWindowText,[hwndCell],fieldBuf,4096
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov eax,[cellCol]
 mov dword [lvitem+8],eax
 mov dword [lvitem+20],fieldBuf
 invoke SendMessage,[hwndGrid],LVM_SETITEMTEXTW,[cellRow],lvitem
 mov eax,[cellRow]
 call GetVisibleSourceRow
 cmp eax,0
 jl .destroy
 mov ebx,eax
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov dword [lvitem+4],eax
 mov eax,[cellCol]
 mov dword [lvitem+8],eax
 mov dword [lvitem+20],fieldBuf
 invoke SendMessage,[hwndData],LVM_SETITEMTEXTW,ebx,lvitem
.destroy:
 invoke DestroyWindow,[hwndCell]
 mov [hwndCell],0
 cmp [cellCancel],0
 jne .ret
 call SerializeGrid
.ret:
 ret

SerializeGrid:
 invoke SendMessage,[hwndEdit],WM_GETTEXTLENGTH,0,0
 add eax,16384
 shl eax,1
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [textPtr],eax
 mov edi,eax
 mov ebx,-1
.row:
 xor esi,esi
.cell:
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov dword [lvitem+8],esi
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 cmp ebx,-1
 jne .datarow
 ; Header text is stored in the ListView column; retrieve through LVM_GETCOLUMNW.
 invoke RtlZeroMemory,lvcolumn,44
 mov dword [lvcolumn],LVCF_TEXT
 mov dword [lvcolumn+12],fieldBuf
 mov dword [lvcolumn+16],4096
 invoke SendMessage,[hwndData],LVM_GETCOLUMNW,esi,lvcolumn
 jmp .append
.datarow:
 mov dword [lvitem+4],ebx
 invoke SendMessage,[hwndData],LVM_GETITEMTEXTW,ebx,lvitem
.append:
 call AppendCsvField
 inc esi
 cmp esi,[csvCols]
 jae .newline
 mov ax,[delimiterChar]
 stosw
 jmp .cell
.newline:
 mov ax,13
 stosw
 mov ax,10
 stosw
 inc ebx
 cmp ebx,[csvRows]
 jb .row
 mov word [edi],0
 mov [loading],1
 invoke SetWindowText,[hwndEdit],[textPtr]
 mov [loading],0
 invoke GlobalFree,[textPtr]
 mov [textPtr],0
 mov [modified],1
 call UpdateTitle
 cmp [filterColumn],0
 jl @f
 call RebuildVisibleGrid
@@:
 ret

AppendCsvField:
 push esi
 push ebx
 mov esi,fieldBuf
 xor ebx,ebx
.needs:
 mov ax,[esi]
 test ax,ax
 jz .start
 cmp ax,[delimiterChar]
 je .quote
 cmp ax,'"'
 je .quote
 cmp ax,13
 je .quote
 cmp ax,10
 je .quote
 add esi,2
 jmp .needs
.quote:
 mov ebx,1
.start:
 mov esi,fieldBuf
 test ebx,ebx
 jz .copy
 mov ax,'"'
 stosw
.copy:
 lodsw
 test ax,ax
 jz .fieldend
 cmp ax,'"'
 jne .one
 test ebx,ebx
 jz .one
 stosw
 mov ax,'"'
.one:
 stosw
 jmp .copy
.fieldend:
 test ebx,ebx
 jz @f
 mov ax,'"'
 stosw
@@:
 pop ebx
 pop esi
 ret

ShowFind:
 cmp [findTarget],0
 jne .grid
 cmp [viewMode],0
 je .dialog
 call ShowRaw
 jmp .dialog
.grid:
 cmp [viewMode],1
 je .dialog
 call ShowGrid
.dialog:
 cmp [hFindDlg],0
 jne .focus
 invoke RtlZeroMemory,fr,sizeof.FINDREPLACE
 mov [fr.lStructSize],sizeof.FINDREPLACE
 mov eax,[hwndMain]
 mov [fr.hwndOwner],eax
 mov [fr.lpstrFindWhat],findBuf
 mov [fr.wFindWhatLen],256
 mov [fr.Flags],FR_DOWN
 invoke FindText,fr
 mov [hFindDlg],eax
.focus:
 invoke SetForegroundWindow,[hFindDlg]
 ret

ShowReplace:
 mov [findTarget],0
 call ShowRaw
 cmp [hFindDlg],0
 jne .focus
 invoke RtlZeroMemory,fr,sizeof.FINDREPLACE
 mov [fr.lStructSize],sizeof.FINDREPLACE
 mov eax,[hwndMain]
 mov [fr.hwndOwner],eax
 mov [fr.lpstrFindWhat],findBuf
 mov [fr.lpstrReplaceWith],replaceBuf
 mov [fr.wFindWhatLen],256
 mov [fr.wReplaceWithLen],256
 mov [fr.Flags],FR_DOWN
 invoke ReplaceText,fr
 mov [hFindDlg],eax
.focus:
 invoke SetForegroundWindow,[hFindDlg]
 ret

HandleFindMessage:
 mov eax,[fr.Flags]
 test eax,FR_DIALOGTERM
 jz .active
 mov [hFindDlg],0
 mov [highlightAllMode],0
 ret
.active:
 mov ebx,eax
 cmp [highlightAllMode],0
 je .normal
 test ebx,FR_FINDNEXT
 jz .allret
 call HighlightAllOccurrences
.allret:
 ret
.normal:
 cmp [findTarget],0
 je .raw
 test ebx,FR_FINDNEXT
 jz .gridret
 call FindNextGrid
.gridret:
 ret
.raw:
 call ShowRaw
 test ebx,FR_REPLACEALL
 jnz .replaceall
 test ebx,FR_REPLACE
 jnz .replaceone
 test ebx,FR_FINDNEXT
 jnz FindNext
 ret
.replaceone:
 invoke SendMessage,[hwndEdit],EM_REPLACESEL,TRUE,replaceBuf
 call FindNext
 ret
.replaceall:
 invoke SendMessage,[hwndEdit],EM_SETSEL,0,0
.rloop:
 call FindNext
 test eax,eax
 jz .rdone
 invoke SendMessage,[hwndEdit],EM_REPLACESEL,TRUE,replaceBuf
 jmp .rloop
.rdone:
 ret

FindNext:
 invoke SendMessage,[hwndEdit],EM_GETSEL,ft_chrg_min,ft_chrg_max
 mov eax,[ft_chrg_max]
 mov [ft_chrg_min],eax
 mov dword [ft_chrg_max],-1
 mov dword [ft_text],findBuf
 invoke SendMessage,[hwndEdit],EM_FINDTEXTEXW,FR_DOWN,ft_chrg_min
 cmp eax,-1
 jne .found
 mov dword [ft_chrg_min],0
 mov dword [ft_chrg_max],-1
 invoke SendMessage,[hwndEdit],EM_FINDTEXTEXW,FR_DOWN,ft_chrg_min
 cmp eax,-1
 jne .found
 invoke MessageBeep,MB_ICONASTERISK
 xor eax,eax
 ret
.found:
 invoke SendMessage,[hwndEdit],EM_SETSEL,[ft_res_min],[ft_res_max]
 invoke SendMessage,[hwndEdit],EM_SCROLLCARET,0,0
 mov eax,1
 ret

BeginHighlightAll:
 mov [highlightColor],eax
 mov [highlightAllMode],1
 mov eax,[viewMode]
 mov [findTarget],eax
 call ShowFind
 ret

HighlightAllOccurrences:
 cmp word [findBuf],0
 je .ret
 cmp [findTarget],0
 jne HighlightAllGrid
 call HighlightAllRaw
.ret:
 ret

HighlightAllRaw:
 invoke SendMessage,[hwndEdit],EM_GETSEL,savedSelStart,savedSelEnd
 mov dword [ft_chrg_min],0
 mov dword [ft_chrg_max],-1
 mov dword [ft_text],findBuf
.loop:
 invoke SendMessage,[hwndEdit],EM_FINDTEXTEXW,FR_DOWN,ft_chrg_min
 cmp eax,-1
 je .done
 invoke SendMessage,[hwndEdit],EM_SETSEL,[ft_res_min],[ft_res_max]
 call ToggleRawSelectionColor
 mov eax,[ft_res_max]
 mov [ft_chrg_min],eax
 mov dword [ft_chrg_max],-1
 jmp .loop
.done:
 invoke SendMessage,[hwndEdit],EM_SETSEL,[savedSelStart],[savedSelEnd]
 invoke InvalidateRect,[hwndEdit],0,TRUE
 ret

HighlightAllGrid:
 cmp [gridHighlightPtr],0
 je .ret
 invoke SendMessage,[hwndGrid],LVM_GETITEMCOUNT,0,0
 mov esi,eax
 imul esi,[csvCols]
 xor ebx,ebx
.loop:
 cmp ebx,esi
 jae .done
 mov eax,ebx
 xor edx,edx
 div [csvCols]
 mov [tmpSize],eax
 mov [tmpLen],edx
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov eax,[tmpSize]
 mov dword [lvitem+4],eax
 mov eax,[tmpLen]
 mov dword [lvitem+8],eax
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 invoke SendMessage,[hwndGrid],LVM_GETITEMTEXTW,[tmpSize],lvitem
 call ContainsTextI
 test eax,eax
 jz .next
 mov eax,[tmpSize]
 call GetVisibleSourceRow
 cmp eax,0
 jl .next
 imul eax,[csvCols]
 add eax,[tmpLen]
 shl eax,2
 add eax,[gridHighlightPtr]
 mov edx,[highlightColor]
 cmp [eax],edx
 jne @f
 xor edx,edx
@@:
 mov [eax],edx
.next:
 inc ebx
 jmp .loop
.done:
 invoke InvalidateRect,[hwndGrid],0,TRUE
.ret:
 ret

ApplyColumnRuleHighlight:
 cmp [gridHighlightPtr],0
 je .ret
 mov eax,[columnRuleColumn]
 cmp eax,0
 jl .ret
 cmp eax,[csvCols]
 jae .ret
 invoke SendMessage,[hwndGrid],LVM_GETITEMCOUNT,0,0
 mov esi,eax
 xor ebx,ebx
.loop:
 cmp ebx,esi
 jae .done
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov dword [lvitem+4],ebx
 mov eax,[columnRuleColumn]
 mov dword [lvitem+8],eax
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 invoke SendMessage,[hwndGrid],LVM_GETITEMTEXTW,ebx,lvitem
 mov dword [textNeedlePtr],columnRuleBuf
 call ContainsConfiguredTextI
 mov [tmpLen],eax
 mov eax,ebx
 call GetVisibleSourceRow
 cmp eax,0
 jl .next
 imul eax,[csvCols]
 add eax,[columnRuleColumn]
 shl eax,2
 add eax,[gridHighlightPtr]
 mov edx,[tmpLen]
 test edx,edx
 jz .mark
 mov edx,[highlightColor]
 cmp [eax],edx
 jne .next
 mov dword [eax],0
 jmp .next
.mark:
 mov edx,[highlightColor]
 mov [eax],edx
.next:
 inc ebx
 jmp .loop
.done:
 invoke InvalidateRect,[hwndGrid],0,TRUE
.ret:
 ret

ApplyHighlight:
 mov [highlightColor],eax
 cmp [viewMode],0
 jne ApplyGridHighlight
 call HasRawSelection
 test eax,eax
 jz .ret
 call ToggleRawSelectionColor
.ret:
 ret

RemoveHighlight:
 cmp [viewMode],0
 jne .grid
 call HasRawSelection
 test eax,eax
 jz .ret
 mov [loading],1
 invoke RtlZeroMemory,charFmt,CHARFORMAT2W_SIZE
 mov dword [charFmt],CHARFORMAT2W_SIZE
 mov dword [charFmt+4],CFM_BACKCOLOR
 mov dword [charFmt+8],CFE_AUTOBACKCOLOR
 invoke SendMessage,[hwndEdit],EM_SETCHARFORMAT,SCF_SELECTION,charFmt
 mov [loading],0
 invoke InvalidateRect,[hwndEdit],0,TRUE
 ret
.grid:
 cmp [gridHighlightPtr],0
 je .ret
 mov eax,[cellRow]
 cmp eax,0
 jl .ret
 call GetVisibleSourceRow
 cmp eax,0
 jl .ret
 mov edx,[cellCol]
 cmp edx,0
 jl .ret
 cmp edx,[csvCols]
 jae .ret
 imul eax,[csvCols]
 add eax,edx
 shl eax,2
 add eax,[gridHighlightPtr]
 mov dword [eax],0
 invoke InvalidateRect,[hwndGrid],0,TRUE
.ret:
 ret

RemoveAllHighlights:
 cmp [viewMode],0
 jne .grid
 invoke SendMessage,[hwndEdit],EM_GETSEL,savedSelStart,savedSelEnd
 mov [loading],1
 invoke SendMessage,[hwndEdit],EM_SETSEL,0,-1
 invoke RtlZeroMemory,charFmt,CHARFORMAT2W_SIZE
 mov dword [charFmt],CHARFORMAT2W_SIZE
 mov dword [charFmt+4],CFM_BACKCOLOR
 mov dword [charFmt+8],CFE_AUTOBACKCOLOR
 invoke SendMessage,[hwndEdit],EM_SETCHARFORMAT,SCF_SELECTION,charFmt
 mov [loading],0
 invoke SendMessage,[hwndEdit],EM_SETSEL,[savedSelStart],[savedSelEnd]
 invoke InvalidateRect,[hwndEdit],0,TRUE
 ret
.grid:
 cmp [gridHighlightPtr],0
 je .ret
 mov eax,[csvRows]
 mul [csvCols]
 test edx,edx
 jnz .ret
 shl eax,2
 jc .ret
 invoke RtlZeroMemory,[gridHighlightPtr],eax
 mov [gridFindRow],-1
 mov [gridFindCol],-1
 invoke InvalidateRect,[hwndGrid],0,TRUE
.ret:
 ret

ToggleRawSelectionColor:
 mov [loading],1
 invoke RtlZeroMemory,charFmt,CHARFORMAT2W_SIZE
 mov dword [charFmt],CHARFORMAT2W_SIZE
 invoke SendMessage,[hwndEdit],EM_GETCHARFORMAT,SCF_SELECTION,charFmt
 mov eax,dword [charFmt+4]
 test eax,CFM_BACKCOLOR
 jz .apply
 mov eax,dword [charFmt+8]
 test eax,CFE_AUTOBACKCOLOR
 jnz .apply
 mov eax,dword [charFmt+96]
 cmp eax,[highlightColor]
 jne .apply
 invoke RtlZeroMemory,charFmt,CHARFORMAT2W_SIZE
 mov dword [charFmt],CHARFORMAT2W_SIZE
 mov dword [charFmt+4],CFM_BACKCOLOR
 mov dword [charFmt+8],CFE_AUTOBACKCOLOR
 invoke SendMessage,[hwndEdit],EM_SETCHARFORMAT,SCF_SELECTION,charFmt
 mov [loading],0
 ret
.apply:
 invoke RtlZeroMemory,charFmt,CHARFORMAT2W_SIZE
 mov dword [charFmt],CHARFORMAT2W_SIZE
 mov dword [charFmt+4],CFM_BACKCOLOR
 mov eax,[highlightColor]
 mov dword [charFmt+96],eax
 invoke SendMessage,[hwndEdit],EM_SETCHARFORMAT,SCF_SELECTION,charFmt
 mov [loading],0
 ret

HasRawSelection:
 invoke SendMessage,[hwndEdit],EM_GETSEL,ft_chrg_min,ft_chrg_max
 mov eax,[ft_chrg_max]
 cmp eax,[ft_chrg_min]
 jle .no
 mov eax,1
 ret
.no:
 xor eax,eax
 ret

ApplyGridHighlight:
 cmp [gridHighlightPtr],0
 je .ret
 mov eax,[cellRow]
 cmp eax,0
 jl .ret
 call GetVisibleSourceRow
 cmp eax,0
 jl .ret
 mov edx,[cellCol]
 cmp edx,0
 jl .ret
 cmp edx,[csvCols]
 jae .ret
 imul eax,[csvCols]
 add eax,edx
 shl eax,2
 add eax,[gridHighlightPtr]
 mov edx,[highlightColor]
 cmp [eax],edx
 jne @f
 xor edx,edx
@@:
 mov [eax],edx
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem+16],LVIS_SELECTED
 invoke SendMessage,[hwndGrid],LVM_SETITEMSTATE,[cellRow],lvitem
 invoke InvalidateRect,[hwndGrid],0,TRUE
.ret:
 ret

ShowHighlightContextMenu:
 push eax
 cmp [viewMode],0
 jne .grid
 call HasRawSelection
 test eax,eax
 jz .cancel
 jmp .coords
.grid:
 cmp [cellRow],0
 jl .cancel
 cmp [cellCol],0
 jl .cancel
.coords:
 pop eax
 cmp eax,-1
 jne .frommsg
 invoke GetCursorPos,headerHit
 jmp .build
.frommsg:
 movsx edx,ax
 mov dword [headerHit],edx
 sar eax,16
 mov dword [headerHit+4],eax
.build:
 invoke CreatePopupMenu
 mov ebx,eax
 invoke CreatePopupMenu
 mov edi,eax
 invoke AppendMenu,edi,MF_STRING,IDM_HRED,mRed
 invoke AppendMenu,edi,MF_STRING,IDM_HORANGE,mOrange
 invoke AppendMenu,edi,MF_STRING,IDM_HYELLOW,mYellow
 invoke AppendMenu,edi,MF_STRING,IDM_HGREEN,mGreen
 invoke CreatePopupMenu
 mov [tmpSize],eax
 invoke AppendMenu,eax,MF_STRING,IDM_HALL_RED,mAllRed
 invoke AppendMenu,[tmpSize],MF_STRING,IDM_HALL_ORANGE,mAllOrange
 invoke AppendMenu,[tmpSize],MF_STRING,IDM_HALL_YELLOW,mAllYellow
 invoke AppendMenu,[tmpSize],MF_STRING,IDM_HALL_GREEN,mAllGreen
 invoke AppendMenu,edi,MF_SEPARATOR,0,0
 invoke AppendMenu,edi,MF_POPUP,[tmpSize],mHighlightAll
 cmp [viewMode],1
 jne .track
 invoke CreatePopupMenu
 mov [tmpSize],eax
 invoke AppendMenu,eax,MF_STRING,IDM_HCOL_RED,mColumnRed
 invoke AppendMenu,[tmpSize],MF_STRING,IDM_HCOL_ORANGE,mColumnOrange
 invoke AppendMenu,[tmpSize],MF_STRING,IDM_HCOL_YELLOW,mColumnYellow
 invoke AppendMenu,[tmpSize],MF_STRING,IDM_HCOL_GREEN,mColumnGreen
 invoke AppendMenu,edi,MF_POPUP,[tmpSize],mHighlightColumn
.track:
 invoke AppendMenu,edi,MF_SEPARATOR,0,0
 invoke AppendMenu,edi,MF_STRING,IDM_HREMOVE,mRemoveHighlight
 invoke AppendMenu,edi,MF_STRING,IDM_HREMOVE_ALL,mRemoveAllHighlights
 invoke AppendMenu,ebx,MF_POPUP,edi,mHighlight
 invoke TrackPopupMenu,ebx,TPM_RETURNCMD or TPM_RIGHTBUTTON,dword [headerHit],dword [headerHit+4],0,[hwndMain],0
 mov esi,eax
 invoke DestroyMenu,ebx
 test esi,esi
 jz .ret
 invoke SendMessage,[hwndMain],WM_COMMAND,esi,0
.ret:
 ret
.cancel:
 pop eax
 ret

FindNextGrid:
 cmp word [findBuf],0
 je .notfound
 invoke SendMessage,[hwndGrid],LVM_GETITEMCOUNT,0,0
 mov esi,eax
 imul esi,[csvCols]
 test esi,esi
 jz .notfound
 xor ebx,ebx
 cmp [gridFindRow],0
 jl .start
 mov ebx,[gridFindRow]
 imul ebx,[csvCols]
 add ebx,[gridFindCol]
 inc ebx
 cmp ebx,esi
 jb .start
 xor ebx,ebx
.start:
 mov edi,esi
.loop:
 mov eax,ebx
 xor edx,edx
 div [csvCols]
 mov [tmpSize],eax
 mov [tmpLen],edx
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem],LVIF_TEXT
 mov eax,[tmpSize]
 mov dword [lvitem+4],eax
 mov eax,[tmpLen]
 mov dword [lvitem+8],eax
 mov dword [lvitem+20],fieldBuf
 mov dword [lvitem+24],4096
 invoke SendMessage,[hwndGrid],LVM_GETITEMTEXTW,[tmpSize],lvitem
 call ContainsTextI
 test eax,eax
 jnz .found
 inc ebx
 cmp ebx,esi
 jb @f
 xor ebx,ebx
@@:
 dec edi
 jnz .loop
.notfound:
 invoke MessageBeep,MB_ICONASTERISK
 xor eax,eax
 ret
.found:
 mov eax,[tmpSize]
 mov [gridFindRow],eax
 mov [cellRow],eax
 mov eax,[tmpLen]
 mov [gridFindCol],eax
 mov [cellCol],eax
 invoke SendMessage,[hwndGrid],LVM_ENSUREVISIBLE,[gridFindRow],FALSE
 mov dword [cellRect],LVIR_BOUNDS
 mov eax,[gridFindCol]
 mov dword [cellRect+4],eax
 invoke SendMessage,[hwndGrid],LVM_GETSUBITEMRECT,[gridFindRow],cellRect
 invoke GetClientRect,[hwndGrid],headerHit
 mov eax,dword [cellRect]
 test eax,eax
 js .scrollleft
 mov eax,dword [cellRect+8]
 cmp eax,dword [headerHit+8]
 jle .visible
 sub eax,dword [headerHit+8]
 add eax,12
 invoke SendMessage,[hwndGrid],LVM_SCROLL,eax,0
 jmp .visible
.scrollleft:
 invoke SendMessage,[hwndGrid],LVM_SCROLL,eax,0
.visible:
 invoke RtlZeroMemory,lvitem,60
 mov dword [lvitem+16],LVIS_SELECTED
 invoke SendMessage,[hwndGrid],LVM_SETITEMSTATE,-1,lvitem
 invoke SetFocus,[hwndGrid]
 invoke InvalidateRect,[hwndGrid],0,TRUE
 mov eax,1
 ret

ContainsTextI:
 mov dword [textNeedlePtr],findBuf
ContainsConfiguredTextI:
 push ebx
 push esi
 push edi
 mov ebx,[textNeedlePtr]
 cmp word [ebx],0
 je .no
 mov esi,fieldBuf
.outer:
 cmp word [esi],0
 je .no
 mov edi,esi
 mov ebx,[textNeedlePtr]
.inner:
 mov ax,[ebx]
 test ax,ax
 jz .yes
 mov dx,[edi]
 test dx,dx
 jz .next
 cmp ax,'A'
 jb @f
 cmp ax,'Z'
 ja @f
 add ax,32
@@:
 cmp dx,'A'
 jb @f
 cmp dx,'Z'
 ja @f
 add dx,32
@@:
 cmp ax,dx
 jne .next
 add ebx,2
 add edi,2
 jmp .inner
.next:
 add esi,2
 jmp .outer
.yes:
 mov eax,1
 jmp .done
.no:
 xor eax,eax
.done:
 pop edi
 pop esi
 pop ebx
 ret

ShowChecksums:
 call ComputeHashes
 mov edi,statusBuf
 mov esi,md5Label
 call StrCopyW
 mov esi,md5Hex
 call StrCatW
 mov esi,shaLabel
 call StrCatW
 mov esi,shaHex
 call StrCatW
 cmp [modified],0
 jne .buffer
 cmp word [filePath],0
 je .buffer
 mov esi,sourceFile
 jmp .show
.buffer:
 mov esi,sourceBuffer
.show:
 call StrCatW
 invoke MessageBox,[hwndMain],statusBuf,checksumTitle,MB_OK or MB_ICONINFORMATION
 ret

ComputeHashes:
 mov word [md5Hex],0
 mov word [shaHex],0
 invoke CryptAcquireContext,hProv,0,0,PROV_RSA_AES,CRYPT_VERIFYCONTEXT
 test eax,eax
 jz .ret
 invoke CryptCreateHash,[hProv],CALG_MD5,0,0,hMd5
 test eax,eax
 jz .release
 invoke CryptCreateHash,[hProv],CALG_SHA_256,0,0,hSha
 test eax,eax
 jz .destroymd5
 cmp [modified],0
 jne .buffer
 cmp word [filePath],0
 je .buffer
 invoke CreateFile,filePath,GENERIC_READ,FILE_SHARE_READ or FILE_SHARE_WRITE,0,OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,0
 cmp eax,INVALID_HANDLE_VALUE
 je .buffer
 mov [hHashFile],eax
.read:
 invoke ReadFile,[hHashFile],hashBuf,32768,hashRead,0
 test eax,eax
 jz .close
 cmp [hashRead],0
 je .close
 invoke CryptHashData,[hMd5],hashBuf,[hashRead],0
 invoke CryptHashData,[hSha],hashBuf,[hashRead],0
 jmp .read
.close:
 invoke CloseHandle,[hHashFile]
 jmp .finish
.buffer:
 invoke SendMessage,[hwndEdit],WM_GETTEXTLENGTH,0,0
 mov [tmpLen],eax
 inc eax
 shl eax,1
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [textPtr],eax
 mov eax,[tmpLen]
 inc eax
 invoke SendMessage,[hwndEdit],WM_GETTEXT,eax,[textPtr]
 invoke WideCharToMultiByte,CP_UTF8,0,[textPtr],[tmpLen],0,0,0,0
 mov [tmpSize],eax
 invoke GlobalAlloc,GMEM_FIXED or GMEM_ZEROINIT,eax
 mov [convPtr],eax
 invoke WideCharToMultiByte,CP_UTF8,0,[textPtr],[tmpLen],[convPtr],[tmpSize],0,0
 invoke CryptHashData,[hMd5],[convPtr],[tmpSize],0
 invoke CryptHashData,[hSha],[convPtr],[tmpSize],0
 invoke GlobalFree,[convPtr]
 invoke GlobalFree,[textPtr]
.finish:
 mov [hashLen],16
 invoke CryptGetHashParam,[hMd5],HP_HASHVAL,md5Bin,hashLen,0
 mov esi,md5Bin
 mov ecx,16
 mov edi,md5Hex
 call BytesToHexW
 mov [hashLen],32
 invoke CryptGetHashParam,[hSha],HP_HASHVAL,shaBin,hashLen,0
 mov esi,shaBin
 mov ecx,32
 mov edi,shaHex
 call BytesToHexW
 invoke CryptDestroyHash,[hSha]
.destroymd5:
 invoke CryptDestroyHash,[hMd5]
.release:
 invoke CryptReleaseContext,[hProv],0
.ret:
 ret

BytesToHexW:
 test ecx,ecx
 jz .done
.next:
 lodsb
 push ecx
 push eax
 shr al,4
 and eax,0Fh
 call NibbleToWide
 stosw
 pop eax
 and eax,0Fh
 call NibbleToWide
 stosw
 pop ecx
 loop .next
.done:
 mov word [edi],0
 ret

NibbleToWide:
 cmp al,9
 jbe .digit
 add al,'a'-10
 xor ah,ah
 ret
.digit:
 add al,'0'
 xor ah,ah
 ret

CheckForUpdates:
 mov byte [updateBuf],0
 mov word [remoteVersion],0
 invoke InternetOpen,updateAgent,INTERNET_OPEN_TYPE_PRECONFIG,0,0,0
 test eax,eax
 jz .fail
 mov [hInternet],eax
 invoke InternetOpenUrl,eax,updateUrl,0,0,INTERNET_FLAG_RELOAD or INTERNET_FLAG_NO_CACHE_WRITE,0
 test eax,eax
 jz .closeinet
 mov [hUpdate],eax
 invoke InternetReadFile,eax,updateBuf,UPDATE_BUF_SIZE-1,updateRead
 test eax,eax
 jz .closeboth
 mov eax,[updateRead]
 mov byte [updateBuf+eax],0
 invoke InternetCloseHandle,[hUpdate]
 invoke InternetCloseHandle,[hInternet]
 call ParseRemoteVersion
 test eax,eax
 jz .fail
 call IsRemoteNewer
 test eax,eax
 jnz .available
 invoke MessageBox,[hwndMain],updateLatest,updateTitle,MB_OK or MB_ICONINFORMATION
 ret
.available:
 mov edi,statusBuf
 mov esi,updateAvailable
 call StrCopyW
 mov esi,remoteVersion
 call StrCatW
 mov esi,updateDownload
 call StrCatW
 invoke MessageBox,[hwndMain],statusBuf,updateTitle,MB_OK or MB_ICONINFORMATION
 ret
.closeboth:
 invoke InternetCloseHandle,[hUpdate]
.closeinet:
 invoke InternetCloseHandle,[hInternet]
.fail:
 invoke MessageBox,[hwndMain],updateFail,updateTitle,MB_OK or MB_ICONWARNING
 ret

ParseRemoteVersion:
 mov esi,updateBuf
.search:
 cmp byte [esi],0
 je .fail
 cmp byte [esi],'"'
 jne .next
 cmp byte [esi+1],'v'
 jne .next
 cmp byte [esi+2],'e'
 jne .next
 cmp byte [esi+3],'r'
 jne .next
 cmp byte [esi+4],'s'
 jne .next
 cmp byte [esi+5],'i'
 jne .next
 cmp byte [esi+6],'o'
 jne .next
 cmp byte [esi+7],'n'
 jne .next
 cmp byte [esi+8],'"'
 jne .next
 add esi,9
.colon:
 cmp byte [esi],0
 je .fail
 cmp byte [esi],':'
 je .quote
 inc esi
 jmp .colon
.quote:
 inc esi
 cmp byte [esi],'"'
 jne .quote
 inc esi
 mov edi,remoteVersion
 mov ecx,31
.copy:
 mov al,[esi]
 cmp al,'"'
 je .done
 test al,al
 jz .fail
 xor ah,ah
 stosw
 inc esi
 loop .copy
.done:
 mov word [edi],0
 mov eax,1
 ret
.next:
 inc esi
 jmp .search
.fail:
 xor eax,eax
 ret

IsRemoteNewer:
 mov esi,remoteVersion
 call ParseVersionPart
 cmp eax,LOCAL_VER_MAJOR
 ja .yes
 jb .no
 call ParseVersionPart
 cmp eax,LOCAL_VER_MINOR
 ja .yes
 jb .no
 call ParseVersionPart
 cmp eax,LOCAL_VER_PATCH
 ja .yes
 jb .no
 call ParseVersionPart
 cmp eax,LOCAL_VER_BUILD
 ja .yes
.no:
 xor eax,eax
 ret
.yes:
 mov eax,1
 ret

ParseVersionPart:
 xor eax,eax
 xor ebx,ebx
.loop:
 mov bl,[esi]
 cmp bl,'0'
 jb .done
 cmp bl,'9'
 ja .done
 imul eax,eax,10
 sub bl,'0'
 add eax,ebx
 inc esi
 jmp .loop
.done:
 cmp byte [esi],'.'
 jne @f
 inc esi
@@:
 ret

OpenCommandLineFile:
 invoke GetCommandLine
 invoke CommandLineToArgvW,eax,tmpLen
 test eax,eax
 jz .ret
 mov [convPtr],eax
 cmp [tmpLen],2
 jb .free
 mov eax,[eax+4]
 mov esi,eax
 mov edi,filePath
 call StrCopyW
 call OpenFileDocument
.free:
 invoke LocalFree,[convPtr]
.ret:
 ret

StrCopyW:
.loop:
 lodsw
 stosw
 test ax,ax
 jnz .loop
 sub edi,2
 ret

StrCatW:
.find:
 cmp word [edi],0
 je .append
 add edi,2
 jmp .find
.append:
 call StrCopyW
 ret

AppendUIntW:
 push ebx
 push ecx
 push edx
 push esi
 mov esi,numBuf+30
 mov word [esi],0
 mov ebx,10
 test eax,eax
 jnz .digits
 sub esi,2
 mov word [esi],'0'
 jmp .copy
.digits:
 xor edx,edx
 div ebx
 add dx,'0'
 sub esi,2
 mov [esi],dx
 test eax,eax
 jnz .digits
.copy:
 call StrCatW
 pop esi
 pop edx
 pop ecx
 pop ebx
 ret

section '.rsrc' resource data readable
 directory RT_ICON,icons,\
           RT_GROUP_ICON,group_icons,\
           RT_VERSION,versions

 resource icons,\
          1,0409h,app_icon_16,\
          2,0409h,app_icon_32

 resource group_icons,\
          IDI_APP,0409h,app_icon_group

 resource versions,1,0409h,version

 ; Charcoal tile and white/orange CSV monogram, matching ByteForge's
 ; native embedded icon construction while remaining a separate mark.
 macro csvcoder_icon label,icon_width,icon_height
  { local data
    label dd RVA data,40+icon_width*icon_height*4+icon_height*4,0,0
    data:
      dd 40,icon_width,icon_height*2
      dw 1,32
      dd 0,icon_width*icon_height*4,0,0,0,0

    csv_row = 0
    while csv_row < icon_height
      csv_col = 0
      while csv_col < icon_width
        csv_x = csv_col*32/icon_width
        csv_y = (icon_height-1-csv_row)*32/icon_height
        csv_pixel = 0FF1B1E24h

        ; C - cool white.
        if ((csv_x >= 4) & (csv_x <= 6) & (csv_y >= 9) & (csv_y <= 22)) |\
           ((csv_x >= 6) & (csv_x <= 11) & (csv_y >= 7) & (csv_y <= 9)) |\
           ((csv_x >= 6) & (csv_x <= 11) & (csv_y >= 22) & (csv_y <= 24))
          csv_pixel = 0FFF1F4F6h
        end if

        ; S - ByteForge orange.
        if ((csv_x >= 13) & (csv_x <= 20) & (csv_y >= 7) & (csv_y <= 9)) |\
           ((csv_x >= 13) & (csv_x <= 15) & (csv_y >= 9) & (csv_y <= 15)) |\
           ((csv_x >= 13) & (csv_x <= 20) & (csv_y >= 14) & (csv_y <= 16)) |\
           ((csv_x >= 18) & (csv_x <= 20) & (csv_y >= 16) & (csv_y <= 22)) |\
           ((csv_x >= 13) & (csv_x <= 20) & (csv_y >= 22) & (csv_y <= 24))
          csv_pixel = 0FFFF982Eh
        end if

        ; V - white with an orange point tying the mark together.
        if ((csv_x >= 22) & (csv_x <= 24) & (csv_y >= 7) & (csv_y <= 18)) |\
           ((csv_x >= 28) & (csv_x <= 30) & (csv_y >= 7) & (csv_y <= 18)) |\
           ((csv_x >= 23) & (csv_x <= 25) & (csv_y >= 17) & (csv_y <= 21)) |\
           ((csv_x >= 27) & (csv_x <= 29) & (csv_y >= 17) & (csv_y <= 21))
          csv_pixel = 0FFF1F4F6h
        end if
        if (csv_x >= 25) & (csv_x <= 27) & (csv_y >= 21) & (csv_y <= 24)
          csv_pixel = 0FFFF982Eh
        end if

        dd csv_pixel
        csv_col = csv_col+1
      end while
      csv_row = csv_row+1
    end while

    repeat icon_height
      dd 0
    end repeat
    align 4 }

 csvcoder_icon app_icon_16,16,16
 csvcoder_icon app_icon_32,32,32

 app_icon_group dd RVA app_icon_group_data,34,0,0
 app_icon_group_data:
   dw 0,1,2
   db 16,16,0,0
   dw 1,32
   dd 40+16*16*4+16*4
   dw 1
   db 32,32,0,0
   dw 1,32
   dd 40+32*32*4+32*4
   dw 2
   align 4

versioninfo version,4,1,0,0409h,04E4h,\
  'FileDescription','CSVcoder 1.1.0 - compact native CSV viewer and editor',\
  'FileVersion','1.1.0.0',\
  'InternalName','CSVcoder',\
  'OriginalFilename','CSVcoder.exe',\
  'ProductName','CSVcoder',\
  'ProductVersion','1.1.0'

section '.idata' import data readable writeable
library kernel32,'KERNEL32.DLL',\
 user32,'USER32.DLL',\
 gdi32,'GDI32.DLL',\
 comdlg32,'COMDLG32.DLL',\
 comctl32,'COMCTL32.DLL',\
 shell32,'SHELL32.DLL',\
 advapi32,'ADVAPI32.DLL',\
 wininet,'WININET.DLL',\
 uxtheme,'UXTHEME.DLL'

include 'api\kernel32.inc'
include 'api\user32.inc'
include 'api\gdi32.inc'
include 'api\comdlg32.inc'
import comctl32,InitCommonControls,'InitCommonControls'
import shell32,\
 DragAcceptFiles,'DragAcceptFiles',\
 DragFinish,'DragFinish',\
 DragQueryFile,'DragQueryFileW',\
 CommandLineToArgvW,'CommandLineToArgvW'
import advapi32,\
 CryptAcquireContext,'CryptAcquireContextW',\
 CryptCreateHash,'CryptCreateHash',\
 CryptHashData,'CryptHashData',\
 CryptGetHashParam,'CryptGetHashParam',\
 CryptDestroyHash,'CryptDestroyHash',\
 CryptReleaseContext,'CryptReleaseContext'
import wininet,\
 InternetOpen,'InternetOpenW',\
 InternetOpenUrl,'InternetOpenUrlW',\
 InternetReadFile,'InternetReadFile',\
 InternetCloseHandle,'InternetCloseHandle'
import uxtheme,SetWindowTheme,'SetWindowTheme'
