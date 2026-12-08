; Memory
DEF _VRAM     EQU $8000   ; tile data
DEF _SCRN0    EQU $9800   ; background tilemap, 32x32 tiles

; Registers
DEF rLCDC     EQU $FF40   ; LCD control
DEF rSCY      EQU $FF42   ; background scroll Y
DEF rSCX      EQU $FF43   ; background scroll X
DEF rLY       EQU $FF44   ; current scanline
DEF rBGP      EQU $FF47   ; background palette
DEF rBOOT     EQU $FF50   ; write to unmap the boot ROM

; LCDC bits
DEF LCDCF_ON     EQU %10000000
DEF LCDCF_BG8000 EQU %00010000
DEF LCDCF_BGON   EQU %00000001

; Screen
DEF SCRN_VBLANK  EQU 144  ; first VBlank line
