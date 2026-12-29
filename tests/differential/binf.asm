#make_bin#
#load_segment=1234#
#load_offset=0100#
#al=12#
#ax=BEEF#
#ds=2000#
#cs=1234#
#ip=0100#
#ss=3000#
#sp=FFFE#
#mem=1000,01ABCDEF0122-0100:FFFE,00FF#
org 100h
nop
mov ax, 1234h
hlt
