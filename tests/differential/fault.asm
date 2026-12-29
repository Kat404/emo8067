; a divide by zero stops the run with a fault
org 100h
mov ax, 1
mov bl, 0
div bl
hlt
