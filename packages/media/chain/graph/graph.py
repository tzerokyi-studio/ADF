"""Scoped graph scene candidate. Pillow/FFmpeg, no source skill or JS runtime."""
from bisect import bisect_left
from math import hypot, isfinite
from PIL import Image, ImageDraw, ImageFont

W,H=1080,1920

def scene(values, final=None):
    if len(values)<2 or any(not isinstance(v,(int,float)) or isinstance(v,bool) or not isfinite(v) or v<0 for v in values) or max(values)==0: raise ValueError('invalid values')
    final=values[-1] if final is None else final
    if not isfinite(final) or (values[-1]==0 and final!=0): raise ValueError('invalid final')
    scale=final/values[-1] if values[-1] else 1
    peak=max(values); knots=[(120+820*i/(len(values)-1),1330-560*v/peak) for i,v in enumerate(values)]
    pts=[knots[0]]
    for i,(b,c) in enumerate(zip(knots,knots[1:])):
        a,e=knots[max(0,i-1)],knots[min(len(knots)-1,i+2)]
        u=tuple(b[j]+(c[j]-a[j])/6 for j in range(2)); w=tuple(c[j]-(e[j]-b[j])/6 for j in range(2))
        for k in range(1,129):
            t=k/128; s=1-t
            pts.append(tuple(s**3*b[j]+3*s*s*t*u[j]+3*s*t*t*w[j]+t**3*c[j] for j in range(2)))
    dist=[0.]
    for a,b in zip(pts,pts[1:]): dist.append(dist[-1]+hypot(b[0]-a[0],b[1]-a[1]))
    def sample(t):
        if not isfinite(t) or t<0: raise ValueError('invalid time')
        p=min(1,max(0,(t-.3)/2.7)); p=2*p*p if p<.5 else 1-2*(1-p)**2
        length=p*dist[-1]; i=max(1,bisect_left(dist,length)); z=(length-dist[i-1])/(dist[i]-dist[i-1]); tip=tuple(pts[i-1][j]+z*(pts[i][j]-pts[i-1][j]) for j in range(2))
        count=0 if p==0 else final if p==1 else max(0,(1330-tip[1])*peak/560)*scale
        return p,pts[:i]+[tip],tip,count
    return sample

def raster(sample,t,label,labels,font_regular,font_bold,dark=False):
    bg,fg,grid,muted=('black','white','#262626','#8a8a8a') if dark else ('white','black','#e6e6e6','#8c8c8c')
    im=Image.new('RGB',(W,H),bg); d=ImageDraw.Draw(im)
    def font(path,size): return ImageFont.truetype(path,size)
    d.text((120,330),label,fill=muted,font=font(font_regular,34))
    p,path,(x,y),count=sample(t); text=f'{count:,.0f}'; size=180
    while d.textlength(text,font=font(font_bold,size))>850 and size>1: size-=1
    d.text((114,382),text,fill=fg,font=font(font_bold,size))
    for i,yy in enumerate((1330,1050,770)):
        q=min(1,max(0,(t-i*.06)/.45)); d.line((120,yy,120+820*(1-(1-q)**3),yy),fill=fg if i==0 else grid,width=2)
    for i,lab in enumerate(labels):
        if t>=.1+i*.03 and i%max(1,(len(labels)+11)//12)==0: d.text((120+820*i/max(1,len(labels)-1),1388),lab,fill=muted,font=font(font_regular,26),anchor='ms')
    if p>0: d.line(path,fill=fg,width=6,joint='curve')
    if t>.3: d.ellipse((x-13,y-13,x+13,y+13),fill=fg,outline=bg,width=5)
    if 3<=t<3.7:
        r=13+47*(t-3)/.7; alpha=.18*(1-(t-3)/.7); col=round(255*(alpha if dark else 1-alpha)); d.ellipse((x-r,y-r,x+r,y+r),outline=(col,col,col),width=3)
    if t>=3 and y+22<1330:
        end=y+22+(1330-y-22)*min(1,max(0,(t-3.05)/.45))
        for yy in range(int(y+22),int(end),12): d.line((x,yy,x,min(yy+3,end)),fill=fg,width=2)
    return im
