; arithmetic, flags and a loop
org 100h
mov ax, 1234h
mov bx, 0011h
add ax, bx
sub ax, 0100h
xor dx, dx
mov cx, 5
top:
  add dx, ax
  dec cx
  jnz top
stc
adc dx, 1
hlt
