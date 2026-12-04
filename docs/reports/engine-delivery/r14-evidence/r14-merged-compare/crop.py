import sys
sys.path.insert(0,'docs/reports/engine-delivery/case-b/tools')
from ocf_raster import read_png, write_png
d="docs/reports/engine-delivery/case-b/"
for m,p in [("drive-f00420","lamps-on-f00420"),("drive-f00960","lamps-on-f00960")]:
    w,h,bpp,ra=read_png(d+"r14-merged/"+m+".png"); _,_,_,rb=read_png(d+"b3/"+p+".png")
    xs=[];ys=[]
    for y,(a,b) in enumerate(zip(ra,rb)):
        for i in range(0,len(a),bpp):
            if a[i:i+bpp]!=b[i:i+bpp]: xs.append(i//bpp); ys.append(y)
    x0,x1,y0,y1=max(min(xs)-40,0),min(max(xs)+40,w),max(min(ys)-40,0),min(max(ys)+40,h)
    print(m,"diff bbox",min(xs),max(xs),min(ys),max(ys))
    cw=x1-x0
    out=bytearray()
    for y in range(y0,y1):
        for rows in (rb,ra):
            r=rows[y]
            for x in range(x0,x1): out+=r[x*bpp:x*bpp+3]
    write_png(f".local/integ/r14/crop-{m}.png",cw*2,y1-y0,bytes(out))
