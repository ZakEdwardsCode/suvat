import struct,sys
d=open(sys.argv[1],'rb').read();pe=struct.unpack_from('<I',d,60)[0];n=struct.unpack_from('<H',d,pe+6)[0];o=struct.unpack_from('<H',d,pe+20)[0]
S=[struct.unpack_from('<IIII',d,pe+24+o+40*i+8) for i in range(n)]
def f(r):
    for vs,va,rs,p in S:
        if va<=r<va+max(vs,rs): return r-va+p
z=lambda p:d[p:d.index(b'\0',p)].decode()
i=f(struct.unpack_from('<I',d,pe+24+112+8)[0])
while True:
    a,_,_,nm,ft=struct.unpack_from('<IIIII',d,i)
    if not nm:break
    t=f(a or ft);L=[]
    while (v:=struct.unpack_from('<Q',d,t)[0]): L.append(z(f(v)+2) if v<1<<63 else '#%d'%(v&65535)); t+=8
    print(z(f(nm)),L); i+=20
