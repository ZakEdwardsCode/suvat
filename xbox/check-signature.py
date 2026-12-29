import struct,sys,hashlib,zlib
def parse(b):
    e=b.rfind(b'PK\5\6'); eo=list(struct.unpack('<4sHHHHIIH',b[e:e+22])); z64=b[e-20:e-16]==b'PK\6\7'
    n,cds,cdo=eo[4],eo[5],eo[6]; zr=None
    if z64: z=struct.unpack('<Q',b[e-12:e-4])[0]; zr=b[z:z+56]; n,cds,cdo=struct.unpack('<4sQHHIIQQQQ',zr)[7:]
    o=cdo; ent=[]
    for i in range(n):
        nl,xl,cl=struct.unpack('<HHH',b[o+28:o+34]); ent.append((b[o+46:o+46+nl].decode(),b[o:o+46+nl+xl+cl])); o+=46+nl+xl+cl
    return z64,zr,eo,ent,cdo,b[e:e+22]
def claimed(b,ent):
    r=[x for x in ent if x[0]=='AppxSignature.p7x'][0][1]; off=struct.unpack('<I',r[42:46])[0]; cs=struct.unpack('<I',r[20:24])[0]; nl,xl=struct.unpack('<HH',b[off+26:off+30]); d=b[off+30+nl+xl:off+30+nl+xl+cs]
    sig=zlib.decompress(d,-15) if r[10]==8 else d; i=sig.find(b'AXCD'); return sig[i+4:i+36],off
for p in sys.argv[1:]:
    b=open(p,'rb').read(); z64,zr,eo,ent,cdo,tail=parse(b); c,off=claimed(b,ent); cd=b''.join(x[1] for x in ent if x[0]!='AppxSignature.p7x'); n=len(ent)-1
    H=lambda d:hashlib.sha256(d).digest(); mk=lambda:struct.pack('<4sQHHIIQQQQ',b'PK\6\6',44,45,45,0,0,n,n,len(cd),off)+struct.pack('<4sIQI',b'PK\6\7',0,off+len(cd),1)+struct.pack('<4sHHHHIIH',b'PK\5\6',0,0,0xffff,0xffff,0xffffffff,0xffffffff,0)
    print(p[-45:],'zip64',z64,'| Windows formula matches:',H(cd+mk())==c,'| plain zip:',H(cd+struct.pack('<4sHHHHIIH',b'PK\5\6',0,0,n,n,len(cd),off,0))==c)
