; strings, calls, stack and registers
org 100h
mov ax, 2000h
mov ds, ax
mov si, 0
mov cx, 6
mov al, 41h
fill:
  mov [si], al
  inc al
  inc si
  loop fill
call target
mov ax, 4C00h
hlt
target:
  mov dx, 0B800h
  mov es, dx
  mov di, 0
  mov si, 0
  mov cx, 6
  cld
  rep movsb
  ret
