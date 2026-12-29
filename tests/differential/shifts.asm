; shifts, rotates, BCD, multiply and divide
org 100h
mov ax, 8123h
shl ax, 1
shr ax, 1
mov bx, 1234h
mov cl, 3
rol bx, cl
ror bx, 1
mov al, 29h
add al, 37h
daa
mov ax, 0007h
mov bx, 0009h
mul bx
mov dx, ax
mov ax, 0064h
mov bx, 0007h
div bx
hlt
