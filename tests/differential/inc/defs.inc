VALUE equ 0ABCDh
greet MACRO letter
  mov dl, letter
  mov ah, 2
  int 21h
ENDM
