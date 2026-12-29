; the reference's bracket order: matrix[si][bx] falls through to 110
org 100h
matrix db 1, 2, 3
mov si, 1
mov bx, 2
mov dl, matrix[si][bx]
mov matrix[si][bx], dl
mov dl, matrix[bx][si]
hlt
