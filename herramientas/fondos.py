import numpy as np
from PIL import Image,ImageDraw,ImageFilter
import os,sys
D=sys.argv[1] if len(sys.argv)>1 else '.'  # carpeta de salida; necesita numpy y Pillow
W,H=1920,1080; G=10; K=2; E=np.exp
T=dict(quasar=(169,220,255),ola=(230,232,238),horizonte=(255,192,143),pulsar=(207,192,255))
def lum(k,x,y):
    if k=='quasar':
        c,s=np.cos(.33),np.sin(.33); u=x*c-y*s; v=x*s+y*c; r=np.hypot(u,v); d=np.hypot(u,v/.24); a=np.arctan2(v/.24,u)
        l=E(-((d-.5)/.21)**2)*(.62+.38*np.sin(a*2+d*17))*(1-.35*np.cos(a+2.4)); l=np.where(d<.25,0,l); l=np.where((r<.15)&(v<.035),0,l)
        l=np.maximum(l,E(-((r-.178)/.02)**2)*.95); j=E(-(u/(.012+abs(v)*.085))**2)*E(-abs(v)*1.5)*1.05
        return np.where(abs(v)>.17,np.maximum(l,j),l),E(-d*1.5)
    if k=='ola':
        b=.1+.13*np.sin(x*3.1+1)+.07*np.sin(x*7.3); t=b-.28-.1*np.sin(x*2.2-1)
        return np.where((y>t)&(y<b),.25+.75*np.sin(x*4+y*13)**2,0),np.full_like(x,.5)
    if k=='horizonte':
        e=np.hypot(x,y-1.32)-1.02
        return np.where(e>0,E(-np.maximum(e,0)*7)*(.6+.4*E(-(x/.55)**2))*1.05,E(np.minimum(e,0)*26)*.5),E(-abs(x)*1.5)
    a=np.hypot(x+.34,y+.06); b=np.hypot(x-.34,y-.06)
    return (np.sin(a*19)+np.sin(b*19))**2/4*E(-np.minimum(a,b)*2.1)+E(-(a/.05)**2)+E(-(b/.05)**2),E(-np.minimum(a,b)*3)
os.makedirs(D,exist_ok=True); rng=np.random.default_rng(7)
for k,t in T.items():
    X,Y=np.meshgrid(np.arange(G/2,W,G),np.arange(G/2,H,G)); l,m=lum(k,(X-W/2)/H,(Y-H*.47)/H); s=rng.random(X.shape)
    im=Image.new('RGB',(W*K,H*K)); d=ImageDraw.Draw(im)
    for x,y,a,b,z in zip(X.flat,Y.flat,l.flat,m.flat,s.flat):
        if a<.05:
            if z<.985: continue
            a=.26
        a=min(1,a); r=max(.7,a*G*.44)*K; q=.35+.65*a; c=tuple(int((v+(255-v)*min(1,b))*q) for v in t)
        d.ellipse((x*K-r,y*K-r,x*K+r,y*K+r),fill=c)
    im=im.resize((W,H),Image.LANCZOS); im.save(f'{D}/quantum-glass-{k}.png',optimize=True)
    # borroso: la misma luz sin puntos, con grano para que no se vean escalones
    g=np.clip(l,0,1)[...,None]; m3=np.clip(m,0,1)[...,None]; c=(np.array(t)+(255-np.array(t))*m3*.6)*g*.62
    b=Image.fromarray(c.astype('uint8')).resize((W,H),Image.BICUBIC).filter(ImageFilter.GaussianBlur(58)); n=np.asarray(b).astype(float)*1.25+rng.normal(0,1.6,(H,W,1))
    Image.fromarray(np.clip(n,0,255).astype('uint8')).save(f'{D}/quantum-glass-{k}-borroso.jpg',quality=93)
