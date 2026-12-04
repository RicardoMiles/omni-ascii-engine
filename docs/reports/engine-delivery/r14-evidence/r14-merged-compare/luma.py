import sys
sys.path.insert(0,'docs/reports/engine-delivery/case-b/tools')
from ocf_raster import read_png
for p in sys.argv[1:]:
    w,h,bpp,rows=read_png(p); L=[]
    for r in rows:
        for i in range(0,len(r),bpp*4): L.append(0.2126*r[i]+0.7152*r[i+1]+0.0722*r[i+2])
    L.sort(); n=len(L)
    print(p.split('engine-delivery/')[-1].split('integ/')[-1], "median %.1f p90 %.1f mean %.1f"%(L[n//2],L[n*9//10],sum(L)/n))
