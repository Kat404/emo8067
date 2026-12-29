; BIOS text page, cursor, colour and teletype
org 100h
mov ah, 0
mov al, 3
int 10h
mov ah, 2
mov bh, 0
mov dx, 0105h
int 10h
mov ah, 9
mov al, 41h
mov bh, 0
mov bl, 1Eh
mov cx, 3
int 10h
mov ah, 0Eh
mov al, 42h
int 10h
hlt
