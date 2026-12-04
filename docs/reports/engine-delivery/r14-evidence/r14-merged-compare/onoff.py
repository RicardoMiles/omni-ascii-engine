import struct
o=".local/integ/r14/"
def cells(p):
    b=open(p,"rb").read(); gw,gh=struct.unpack("<HH",b[4:8])
    return [b[8+7*i:15+7*i] for i in range(gw*gh)]
for f in ["f00000","f00420","f00600","f00960","f01200"]:
    a=cells(o+"ocf-case-b-drive/"+f+".ocf"); b=cells(o+"ocf-case-b-drive-lamps-off/"+f+".ocf")
    ch=sum(x!=y for x,y in zip(a,b)); br=sum(1 for x,y in zip(a,b) if sum(x[1:4])-sum(y[1:4])>=30)
    print(f, "changed", ch, "of", len(a), "| fg >=30 brighter", br)
