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

; Sound
DEF rNR11     EQU $FF11   ; duty, length
DEF rNR12     EQU $FF12   ; volume envelope
DEF rNR13     EQU $FF13   ; frequency low 8 bits
DEF rNR14     EQU $FF14   ; frequency high 3 bits, trigger
DEF rNR50     EQU $FF24   ; master volume
DEF rNR51     EQU $FF25   ; left/right routing
DEF rNR52     EQU $FF26   ; sound on/off
