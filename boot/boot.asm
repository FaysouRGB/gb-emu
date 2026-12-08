INCLUDE "hardware.inc"

DEF LOGO_ROW   EQU 8
DEF LOGO_COL   EQU 4
DEF CENTER_X   EQU -3     ; SCX that centers the logo
DEF CENTER_Y   EQU -4     ; SCY that centers the logo

SECTION "Boot", ROM0[$0000]
Boot:
    ld sp, $FFFE          ; stack at the top of HRAM

    ; Copy letter tiles to tile 1+, tile 0 stays blank.
    ; Low plane + high plane = color 3.
    ld de, Logo
    ld hl, _VRAM + 16
    ld b, LogoEnd - Logo
.copy
    ld a, [de]
    inc de
    ld [hl+], a           ; low plane
    ld [hl+], a           ; high plane
    dec b
    jr nz, .copy

    ; Tile numbers 1, 2, 3 ... into the tilemap.
    ld hl, _SCRN0 + LOGO_ROW * 32 + LOGO_COL
    ld a, 1
.map
    ld [hl+], a
    inc a
    cp (LogoEnd - Logo) / 8 + 1  ; past the last tile
    jr nz, .map

    ld a, CENTER_Y
    ldh [rSCY], a
    xor a
    ldh [rBGP], a         ; all white, logo hidden
    ld a, LCDCF_ON | LCDCF_BG8000 | LCDCF_BGON
    ldh [rLCDC], a

    ; Swing around the center, shrinking, while fading in.
    ld de, FadeValues
    ld b, 8
.swing
    ld a, e
    cp LOW(FadeValues + 4)
    jr z, .faded
    ld a, [de]
    ldh [rBGP], a         ; next fade step
    inc de
.faded
    ld a, CENTER_X
    add b
    ldh [rSCX], a         ; left of center
    dec b
    ld c, 3
    call WaitFrames
    ld a, CENTER_X
    sub b
    ldh [rSCX], a         ; right of center
    ld c, 3
    call WaitFrames
    dec b
    jr nz, .swing

    ld a, CENTER_X
    ldh [rSCX], a         ; rest at center

    ; Chime
    ld hl, rNR52
    ld a, $F7
    ld [hl-], a           ; NR52
    ld [hl-], a           ; NR51
    ld [hl-], a           ; NR50
    ld l, LOW(rNR11)
    ld [hl+], a           ; NR11
    ld [hl+], a           ; NR12
    ld [hl], $83          ; NR13: frequency $783, ~1048 Hz
    inc l
    ld [hl], $87          ; NR14: frequency high bits + trigger
    ld c, 6
    call WaitFrames       ; first note lasts 6 frames
    dec l
    ld [hl], $C1          ; NR13: frequency $7C1, ~2080 Hz (no retrigger, envelope keeps fading)
    ld c, 60              ; hold 60 frames
    call WaitFrames

    xor a
    ldh [rSCY], a
    ldh [rSCX], a

    ; Register init for the game.
    ld bc, $01B0
    push bc
    pop af
    ld bc, $0013
    ld de, $00D8
    ld hl, $014D
    jp Handoff

; Wait c frames.
WaitFrames:
    call WaitFrame
    dec c
    jr nz, WaitFrames
    ret

; Wait for the next VBlank. Overwrites a.
WaitFrame:
.leave
    ldh a, [rLY]
    cp SCRN_VBLANK
    jr z, .leave
.wait
    ldh a, [rLY]
    cp SCRN_VBLANK
    jr nz, .wait
    ret

FadeValues:
    db $00, $54, $A8, $FC ; white, light, dark, black

INCLUDE "logo.inc"

SECTION "Handoff", ROM0[$00FE]
Handoff:
    ldh [rBOOT], a        ; unmap boot ROM
