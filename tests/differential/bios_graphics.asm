; mode 13h framebuffer and the pixel service
org 100h
mov ah, 0
mov al, 13h
int 10h
mov ah, 0Ch
mov al, 0Ah
mov cx, 10
mov dx, 20
int 10h
mov al, 04h
mov cx, 319
mov dx, 199
int 10h
mov al, 1Fh
mov cx, 319
mov dx, 0
int 10h
hlt
