// Draws water and creatures. One segment is one instance; its kind decides how it is painted
import { W, H, NX, NY, bedAt } from './sea.js';
const QUAD = `const vec2 Q[4]=vec2[4](vec2(-1,-1),vec2(1,-1),vec2(-1,1),vec2(1,1));`, HASH = `float h1(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}float ns(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y);}float fb(vec2 p){float s=0.,a=.5;for(int i=0;i<5;i++){s+=a*ns(p);p=mat2(1.6,1.2,-1.2,1.6)*p+7.;a*=.5;}return s;}`;
const BG_V = `#version 300 es
${QUAD}out vec2 u;void main(){gl_Position=vec4(Q[gl_VertexID],0,1);u=Q[gl_VertexID];}`;
const BG_F = `#version 300 es
precision highp float;in vec2 u;out vec4 o;uniform vec4 cam;uniform float tm,px,sun;uniform sampler2D bed,fld;${HASH}
void main(){vec2 p=cam.xy+u*cam.zw*vec2(1,-1);float x=p.x/${W}.;float b=texture(bed,vec2(x,.5)).r*${H}.;float d=p.y;
 if(d<0.){float k=clamp(-d/260.,0.,1.);vec3 s=mix(vec3(.80,.90,.86),vec3(.36,.58,.62),k)*(.82+.18*sun);o=vec4(s,1);float e=smoothstep(3.*px,0.,abs(d));o.rgb=mix(o.rgb,vec3(1.,1.,.94),e);return;}
 vec4 f=texture(fld,vec2(x,d/${H}.));float dk=clamp(d/${H}.,0.,1.);
 vec3 c=mix(vec3(.175,.54,.52),vec3(.04,.255,.32),smoothstep(0.,.35,dk));c=mix(c,vec3(.012,.055,.09),smoothstep(.22,1.,dk));
 c*=.62+.42*sun;c+=vec3(.05,.12,.02)*f.g*(1.-dk)+vec3(.10,.065,.03)*f.r;
 float sl=p.x+d*.38;float ray=ns(vec2(sl*.011,tm*.05))*ns(vec2(sl*.031+9.,tm*.08+3.));ray*=exp(-d*.0042);c+=vec3(.42,.62,.48)*ray*ray*1.5*sun;
 float ed=smoothstep(26.,0.,d)*(.5+.5*ns(vec2(p.x*.05,tm*.4)));c+=vec3(.22,.32,.26)*ed;
 for(int l=0;l<2;l++){float sc=l==0?.045:.09;vec2 q=p*sc+vec2(float(l)*7.3,-tm*(l==0?.12:.2));vec2 i=floor(q);float h=h1(i);vec2 g=fract(q)-vec2(.2+.6*h,.2+.6*fract(h*17.));float r=length(g)/sc;float w=max(.55+.5*h,px*.8);c+=vec3(.62,.60,.46)*smoothstep(w,w*.3,r)*step(1.-.75*clamp(f.r*1.6+.05,0.,1.),fract(h*31.))*.42*min(1.,1.1/px);}
 float g=d-b;if(g>-14.){float gr=fb(p*.07),gf=fb(p*.42+3.);vec2 pq=p*.16+fb(p*.05)*1.5;float peb=smoothstep(.62,.2,length((fract(pq)-.5-(h1(floor(pq))-.5)*.35)*vec2(1.,1.35))/(.35+.5*h1(floor(pq)+3.)))*step(.45,h1(floor(pq)+9.));gr=gr*.75+gf*.35;float lit=exp(-b*.0024);vec3 s=mix(vec3(.05,.075,.09),vec3(.56,.52,.40),lit)*(.45+.95*gr);s=mix(s,s*1.35+vec3(.02),peb*.55);s*=mix(1.,.30,smoothstep(0.,130.,g));s*=.95+.05*sin(g*.28+fb(p*.03)*14.);float e=smoothstep(-1.6,1.6,g+(gr-.5)*7.);c=mix(c,s+vec3(.06,.07,.05)*lit*smoothstep(8.,0.,abs(g)),e);}
 o=vec4(c,1);}`;
const SEG_V = `#version 300 es
${QUAD}layout(location=0) in vec4 a;layout(location=1) in vec4 b;uniform vec4 cam;uniform float px;out vec2 q;flat out float L,R,kind,hue,vig,seed,shade;flat out float thin;
void main(){vec2 d=a.zw-a.xy;L=max(length(d),.01);d/=L;kind=mod(b.x,8.);hue=b.y;vig=b.z;seed=b.w;float k=kind;
 R=k<.5?1.05:k<1.5?clamp(L*.23,1.5,3.4):k<2.5?clamp(L*.24,1.6,3.2):k<3.5?clamp(L*.42,1.8,5.5):k<4.5?clamp(L*.26,1.7,3.4):k<5.5?1.2:.42;thin=1.;float m=px*1.05;if(R<m){thin=R/m;R=m;}
 float pad=R*1.5+px*2.;vec2 c=Q[gl_VertexID];q=vec2(c.x>0.?L+pad:-pad,c.y*(R+pad*.75));vec2 p=a.xy+d*q.x+vec2(-d.y,d.x)*q.y;shade=b.x>7.5?1.:mix(.62,1.,exp(-max(p.y,0.)*.0022));vec2 v=(p-cam.xy)/cam.zw;gl_Position=vec4(v.x,-v.y,0,1);}`;
const SEG_F = `#version 300 es
precision highp float;in vec2 q;flat in float L,R,kind,hue,vig,seed,shade,thin;uniform float px,tm;out vec4 o;${HASH}
vec3 hsv(float h){return .55+.45*cos(6.2832*(h+vec3(0,.33,.67)));}
void main(){float t=clamp(q.x/L,0.,1.),y=q.y,x=q.x;float w=R;vec3 body,rim;float fill=.5;float d;
 if(kind>5.5){float a=smoothstep(R*1.6,0.,length(vec2(x-t*L,y)))*sin(3.1416*clamp(t*.9+.05,0.,1.))*vig*thin;o=vec4(vec3(.80,.96,.90)*a*shade,a*.35);return;}
 if(kind<.5){w=R*(.8+.2*cos(t*6.283));d=length(vec2(x-t*L,y))-w;body=vec3(.62,.74,.70);rim=vec3(.90,.98,.94);fill=.34;}
 else if(kind<1.5){float s=sin(3.1416*clamp(t*.94+.03,0.,1.));w=R*(.28+.72*sqrt(s));d=length(vec2(x-t*L,y))-w;float cell=ns(vec2(x*.9+seed*40.,y*1.1));body=mix(vec3(.20,.46,.10),vec3(.62,.78,.20),cell);body=mix(body,vec3(.86,.90,.46),smoothstep(.45,0.,abs(y))*.5);rim=vec3(.72,.86,.46);fill=.88;}
 else if(kind<2.5){float open=.5+.5*sin(tm*3.+seed*30.);w=R*mix(.45,1.15,t*t);d=length(vec2(x-t*L,y))-w;float gape=length(vec2((x-L-R*.2)*.8,y))-R*(.55+.25*open);d=max(d,-gape);body=mix(vec3(.74,.22,.20),vec3(.96,.46,.34),t);rim=vec3(1.,.74,.62);fill=.80;float rays=smoothstep(.5,.0,abs(fract(atan(y,x-L)*2.2+.5)-.5))*smoothstep(R*2.1,R*1.1,length(vec2(x-L,y)))*step(L-R*.1,x);if(d>0.&&px<.55){o=vec4(rim*rays*.5,rays*.28)*shade;return;}}
 else if(kind<3.5){vec2 c=vec2((x-L*.5)/(L*.56),y/R);d=(length(c)-1.)*R;body=vec3(.66,.84,.90);rim=vec3(.94,1.,1.);fill=.16+.5*smoothstep(.25,.0,length(c-vec2(-.35,-.38)));}
 else if(kind<4.5){w=R*(1.-.5*t);float n=max(1.,floor(L/2.6));float st=fract(t*n);w*=.86+.2*st;d=length(vec2(x-t*L,y))-w;body=mix(vec3(.66,.64,.74),vec3(1.,.95,.88),st)*(.88+.14*sin(y*2.+seed*9.))+.11*cos(6.2832*(vec3(0.,.33,.67)+t*.8+y*.12));rim=vec3(1.,.97,.93);fill=.93;}
 else{float s=y+sin(x*1.3+seed*20.)*.5*t;w=R*(1.-.65*t);d=length(vec2(x-t*L,s))-w;float fr=abs(fract(x*.45)-.5)*2.;d=min(d,max(abs(abs(s)-fr*1.6)-.22,x-L)+(1.-step(L*.4,x))*9.);body=vec3(.52,.36,.24);rim=vec3(.80,.64,.46);fill=.85;}
 float aa=max(px*.75,.05);float in_=smoothstep(aa,-aa,d);float edge=smoothstep(max(.75,px*1.3),0.,abs(d+.35))*in_;float halo=exp(-max(d,0.)*.7)*.075*(1.-in_)*smoothstep(R*1.1,0.,d);
 float a=in_*mix(fill,1.,edge*.7);vec3 c=mix(body*(.72+.28*smoothstep(R,-R,y)),rim,edge*.75);
 if(seed<0.){float n=length(vec2(x-L*.42,y));float m=smoothstep(R*.6+aa,R*.42-aa,n);c=mix(c,mix(hsv(hue)*.9,vec3(1.),smoothstep(R*.3,0.,length(vec2(x-L*.42+R*.16,y+R*.18)))*.45),m*.8);a=max(a,m*.88);}
 c*=shade*(.55+.45*min(vig,1.));c=mix(c,vec3(1.,.42,.30),clamp(vig-1.,0.,1.)*.5);a*=thin;halo*=thin;o=vec4(c*a+rim*halo*shade,a+halo*.25);}`;
export class View {
  constructor(canvas, small) {
    this.cv = canvas; const g = this.g = canvas.getContext('webgl2', { antialias: false, alpha: true, premultipliedAlpha: true, preserveDrawingBuffer: false }); if (!g) throw new Error('This page needs WebGL2.');
    const sh = (t, s) => { const o = g.createShader(t); g.shaderSource(o, s); g.compileShader(o); if (!g.getShaderParameter(o, g.COMPILE_STATUS)) throw new Error(g.getShaderInfoLog(o)); return o; }, pr = (v, f) => { const p = g.createProgram(); g.attachShader(p, sh(g.VERTEX_SHADER, v)); g.attachShader(p, sh(g.FRAGMENT_SHADER, f)); g.linkProgram(p); if (!g.getProgramParameter(p, g.LINK_STATUS)) throw new Error(g.getProgramInfoLog(p)); const u = {}; for (let i = 0; i < g.getProgramParameter(p, g.ACTIVE_UNIFORMS); i++) { const n = g.getActiveUniform(p, i).name; u[n] = g.getUniformLocation(p, n); } return { p, u }; };
    this.bg = pr(BG_V, BG_F); this.seg = pr(SEG_V, SEG_F); this.cap = small ? 4000 : 60000; this.buf = new Float32Array(this.cap * 8); this.vb = g.createBuffer(); this.va = g.createVertexArray(); this.none = g.createVertexArray(); g.bindVertexArray(this.va); g.bindBuffer(g.ARRAY_BUFFER, this.vb); g.bufferData(g.ARRAY_BUFFER, this.buf.byteLength, g.DYNAMIC_DRAW); for (let i = 0; i < 2; i++) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 4, g.FLOAT, false, 32, i * 16); g.vertexAttribDivisor(i, 1); }
    const tex = (w, h, f, d, wrap) => { const t = g.createTexture(); g.bindTexture(g.TEXTURE_2D, t); g.texImage2D(g.TEXTURE_2D, 0, f === g.RED ? g.R16F : g.RGBA8, w, h, 0, f, f === g.RED ? g.FLOAT : g.UNSIGNED_BYTE, d); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.LINEAR); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MAG_FILTER, g.LINEAR); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_S, wrap); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE); return t; };
    if (!small) { this.bed = tex(1024, 1, g.RED, this.floor(), g.REPEAT); this.fb = new Uint8Array(NX * NY * 4); this.fld = tex(NX, NY, g.RGBA, this.fb, g.REPEAT); } g.enable(g.BLEND); g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA); this.n = 0;
  }
  floor() { return Float32Array.from({ length: 1024 }, (_, i) => bedAt((i + .5) / 1024 * W) / H); }
  // another sea floor under the same view
  land() { const g = this.g; g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.bed); g.texSubImage2D(g.TEXTURE_2D, 0, 0, 0, 1024, 1, g.RED, g.FLOAT, this.floor()); }
  size(w, h) { if (this.cv.width !== w || this.cv.height !== h) { this.cv.width = w; this.cv.height = h; } }
  add(x0, y0, x1, y1, kind, hue, vig, seed) { if (this.n >= this.cap) return; const b = this.buf, i = this.n++ * 8; b[i] = x0; b[i + 1] = y0; b[i + 2] = x1; b[i + 3] = y1; b[i + 4] = kind; b[i + 5] = hue; b[i + 6] = vig; b[i + 7] = seed; }
  // cam: centre x, centre y, half width, half height, in sea units
  draw(cam, tm, sea) {
    const g = this.g; g.viewport(0, 0, this.cv.width, this.cv.height); const px = 2 * cam[2] / this.cv.width; g.clearColor(0, 0, 0, 0); g.clear(g.COLOR_BUFFER_BIT);
    if (sea) { const f = this.fb; for (let i = 0; i < NX * NY; i++) { f[i * 4] = Math.min(255, sea.d[i] * 4); f[i * 4 + 1] = Math.min(255, sea.n[i] * 2.4); } g.useProgram(this.bg.p); g.bindVertexArray(this.none); g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.bed); g.activeTexture(g.TEXTURE1); g.bindTexture(g.TEXTURE_2D, this.fld); g.texSubImage2D(g.TEXTURE_2D, 0, 0, 0, NX, NY, g.RGBA, g.UNSIGNED_BYTE, f); const u = this.bg.u; g.uniform4fv(u.cam, cam); g.uniform1f(u.tm, tm); g.uniform1f(u.px, px); g.uniform1f(u.sun, sea.sun()); g.uniform1i(u.bed, 0); g.uniform1i(u.fld, 1); g.drawArrays(g.TRIANGLE_STRIP, 0, 4); }
    if (this.n) { g.useProgram(this.seg.p); g.bindVertexArray(this.va); g.bindBuffer(g.ARRAY_BUFFER, this.vb); g.bufferSubData(g.ARRAY_BUFFER, 0, this.buf, 0, this.n * 8); const u = this.seg.u; g.uniform4fv(u.cam, cam); g.uniform1f(u.px, px); g.uniform1f(u.tm, tm); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, this.n); } this.n = 0;
  }
}
