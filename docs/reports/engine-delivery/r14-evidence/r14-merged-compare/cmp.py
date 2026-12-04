import sys
sys.path.insert(0,'docs/reports/engine-delivery/case-b/tools')
from ocf_raster import read_png
d="docs/reports/engine-delivery/case-b/"
for m,p in [("drive-f00420","lamps-on-f00420"),("drive-f00960","lamps-on-f00960"),("lamps-off-f00420","lamps-off-f00420"),("lamps-off-f00960","lamps-off-f00960")]:
    w,h,bpp,ra=read_png(d+"r14-merged/"+m+".png"); _,_,_,rb=read_png(d+"b3/"+p+".png")
    n=0;mx=0
    for x,y in zip(ra,rb):
        for i in range(0,len(x),bpp):
            if x[i:i+bpp]!=y[i:i+bpp]:
                n+=1; mx=max(mx,max(abs(x[i+k]-y[i+k]) for k in range(3)))
    print(f"{m} vs pre-core7 {p}: {n} of {w*h} pixels differ, max channel delta {mx}")
