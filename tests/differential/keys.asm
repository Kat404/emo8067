; the keyboard door: read a key and echo it
org 100h
mov ah, 0
int 16h
cmp al, 79h
jne done
mov ah, 0Eh
mov al, 59h
int 10h
done:
hlt
