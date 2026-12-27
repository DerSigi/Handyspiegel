# Erzeugt app.ico: Smartphone vor Monitor
import io, math, cairocffi as c
from PIL import Image
BG=(.106,.125,.165); LINE=(.62,.68,.77); AC=(1,.60,.38); DK=(.063,.075,.102)
def rr(x,a,b,w,h,r):
    x.new_sub_path()
    for cx,cy,s in ((a+w-r,b+r,-90),(a+w-r,b+h-r,0),(a+r,b+h-r,90),(a+r,b+r,180)):
        x.arc(cx,cy,r,math.radians(s),math.radians(s+90))
    x.close_path()
def draw(n):
    s=c.ImageSurface(c.FORMAT_ARGB32,n,n); x=c.Context(s); x.scale(n/64,n/64)
    small=n<=24
    rr(x,1,1,62,62,13); x.set_source_rgb(*BG); x.fill()
    lw=5 if small else 3.2
    x.set_line_width(lw); x.set_source_rgb(*LINE); rr(x,17,14,38,27,4); x.stroke()
    x.move_to(38,41); x.line_to(38,50); x.stroke()
    x.move_to(31,50); x.line_to(48,50); x.stroke()
    rr(x,7,20,22,36,5.5); x.set_source_rgb(*BG); x.fill_preserve(); x.set_line_width(5); x.stroke()
    rr(x,9,22,18,32,4); x.set_source_rgb(*AC); x.fill()
    if not small: rr(x,15,25,6,2,1); x.set_source_rgb(*DK); x.fill()
    b=io.BytesIO(); s.write_to_png(b); b.seek(0); return Image.open(b).convert("RGBA")
sizes=[16,20,24,32,40,48,64,128,256]
ims=[draw(n) for n in sizes]
ims[-1].save("app.ico",sizes=[(n,n) for n in sizes],append_images=ims[:-1]); ims[-1].save("icon.png")
