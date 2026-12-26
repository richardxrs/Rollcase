// The flat label is projected onto a cylinder at render time. A roll only
// needs to be painted once, even as it changes size on the shelf.
const films=[
  ['Kodak Ektar 100','Leica M6','2026-06-23'],
  ['Ilford HP5 Plus 400','Nikon S2','2026-07-14'],
  ['Fujifilm 400','Canon AE-1','2026-08-20'],
  ['Kodak Gold 200','Nikon FM2n','2026-09-12'],
  ['CineStill 800T','Nikon S2','2026-10-08'],
  ['Kodak Portra 400','Nikon FM2n','2026-11-17'],
  ['Seagull 800T','Olympus OM-1','2026-12-01']
];
const samples=films.map(([stock,camera,date],i)=>({stock,camera,date,id:'sample-'+i,demo:true,photos:gallery[i]}));
const paintCache=new Map();
function paintRoll(stock){
 if(paintCache.has(stock))return paintCache.get(stock);
 const res=3;
 function canvas(w,h){const c=document.createElement('canvas');c.width=w*res;c.height=h*res;const x=c.getContext('2d');x.scale(res,res);return x}
 const c=canvas(240,375),l=canvas(344,286);
 function rect(x,y,w,h,col){l.fillStyle=col;l.fillRect(x,y,w,h)}
 function txt(str,y,w,size,color,weight=700,spacing=0,x=172,family='Arial',stroke=0){
   l.save();l.font=weight+' '+size+'px '+family+', sans-serif';l.textBaseline='alphabetic';l.textAlign='center';l.fillStyle=color;
   if('letterSpacing' in l)l.letterSpacing=spacing+'px';
   l.translate(x,y);l.scale(w/l.measureText(str).width,1);l.fillText(str,0,0);
   if(stroke){l.strokeStyle=color;l.lineWidth=stroke;l.lineJoin='round';l.strokeText(str,0,0)}
   l.restore()
 }
 const yellow='#ffbf09', red='#dc2416', black='#151513',white='#f9f8f2',green='#008d55';
 const iso=stock.match(/\b\d{2,4}[TD]?\b/i)?.[0].toUpperCase()||'';
 function footer(y,ink,bg){
    txt('DX',y,27,14,ink,900,-.8,98,'Arial',.6);
    rect(118,y-11,1,12,ink);
    txt('135-36',y,52,14,ink,700,.1,152);
    rect(186,y-13,38,16,ink);txt('36 EXP',y-2,31,11,bg,700,0,205);
    rect(229,y-13,26,16,ink);txt('C-41',y-2,21,10,bg,700,0,242);
 }
 function kodak(y,col,w=169,size=51){
    txt('Kodak',y,w,size,col,900,-2.6,171,'Helvetica Neue, Arial',1.85);
    txt('®',y-size*.58,9,10,col,700,0,171+w/2+5);
 }
 function holes(y,ink){for(let i=0;i<20;i++){l.fillStyle=ink;l.beginPath();l.roundRect(4+18*i,y,10,13,1.5);l.fill()}}
 rect(0,0,344,286,white);
 if(/kodak gold 200/i.test(stock)){
   rect(0,0,344,286,yellow);kodak(75,red,181,56);
   rect(0,95,344,63,'#b52216');rect(0,95,344,4,red);
   txt('GOLD',144,156,48,'#ffda40',900,.2,172,'Arial',1.8);
   txt('200',223,133,69,black,900,-2.6,172,'Arial',2.8);
   footer(263,black,yellow);
 }else if(/^fujifilm 400$/i.test(stock)){
   rect(0,0,344,110,green);rect(0,110,344,8,'#36bb88');
   txt('FUJIFILM',78,186,37,white,900,-.5,172,'Arial',1.2);
   rect(159,48,6,6,'#e92f47');
   txt('400',207,145,87,black,700,-3,170,'Arial',1.2);
   rect(0,226,344,25,black);
   txt('COLOR NEGATIVE FILM',243,168,14,white,700,1);
   txt('135   •   36 EXPOSURES',274,139,12,black,700,1);
 }else if(/^Ilford HP5( Plus)?( 400)?$/i.test(stock)){
   rect(0,0,344,286,'#1e1e1c');rect(0,21,344,58,white);
   txt('ILFORD',66,177,46,black,900,-1.3,172,'Arial',2);
   txt('HP5',161,133,76,white,900,-2,150,'Arial',3);
   txt('PLUS',156,43,23,'#9cce52',800,0,243);
   rect(0,179,344,30,'#a6c940');txt('400',202,55,27,black,900,0,172,'Arial',1);
   txt('BLACK & WHITE FILM',241,164,13,white,700,1);
   txt('135  •  36 EXP',266,89,14,white,700,1);
 }else if(/^cinestill 800t$/i.test(stock)){
   rect(0,0,344,286,'#ed3223');holes(14,black);holes(257,black);
   txt('CINESTILL',82,188,34,white,900,-1.6,172,'Arial',.8);
   rect(0,98,344,94,'#151516');
   txt('800T',174,184,78,white,700,-3,171,'Arial',1.2);
   txt('TUNGSTEN   •   3200K',219,154,14,black,700,1.4);
   txt('COLOR NEGATIVE FILM',239,145,11,white,700,1);
 }else if(/^kodak (portra \d+|ektar 100)$/i.test(stock)){
   const ektar=/ektar/i.test(stock),base=ektar?'#bb2128':'#f9b930',band=ektar?'#81202e':'#80284c';
   rect(0,0,344,286,base);kodak(69,ektar?yellow:red,153,49);
   rect(0,93,344,112,band);
   txt(ektar?'EKTAR':'PORTRA',136,169,35,white,800,0,172,'Arial',1);
   txt(iso,186,96,50,white,700,0);
   txt('PROFESSIONAL',235,167,16,ektar?white:black,700,2);
   footer(264,ektar?white:black,base);
 }else if(/kodak (ultra\s?max|color\s?plus|pro image)/i.test(stock)){
   const ultra=/ultra/i.test(stock),pro=/pro image/i.test(stock);
   const band=ultra?'#153b89':pro?'#743121':'#d72d26';
   rect(0,0,344,286,yellow);kodak(69,red,172,52);
   rect(0,86,344,149,band);
   if(!pro){
     l.save();l.translate(0,ultra?36:20);l.transform(1,-.12,0,1,0,0);
     ['#f48319','#ffcf24','#fdf2cc'].forEach((v,i)=>rect(0,82+i*5,344,4,v));l.restore()
   }
   txt(ultra?'ULTRAMAX':pro?'PRO IMAGE':'ColorPlus',156,179,ultra?35:37,white,900,-1,171,'Arial',1);
   txt(iso||(ultra?'400':pro?'100':'200'),217,104,58,ultra||pro?yellow:white,900,-2,172,'Arial',1.4);
   footer(265,black,yellow)
 }else if(/kodak (tri[- ]?x|t[- ]?max|ektachrome)/i.test(stock)){
   const tri=/tri/i.test(stock),slide=/ektachrome/i.test(stock),band=slide?'#004d88':tri?'#222324':'#5f3269';
   rect(0,0,344,286,slide?'#d4dcdf':yellow);kodak(57,red,136,41);
   txt('P R O F E S S I O N A L',80,167,13,black,800);
   rect(0,93,344,115,band);rect(0,96,344,2,'#ffffff66');
   txt(slide?'EKTACHROME':tri?'TRI-X':'T-MAX',143,177,slide?30:49,white,900,-1,172,'Arial',1);
   txt(slide?'E100':iso||'400',191,100,45,slide||!tri?white:yellow,900,-1);
   txt(slide?'COLOR REVERSAL':'BLACK & WHITE',238,155,17,black,800,1);
   txt(slide?'DX    135-36    E-6':'DX    135-36    B&W',264,140,13,black,700,1)
 }else if(/fuji.*(c200|color 200|superia|provia|velvia|acros)/i.test(stock)){
   const slide=/provia|velvia/i.test(stock),superia=/superia/i.test(stock),mono=/acros/i.test(stock);
   const brand=/velvia/i.test(stock)?'Velvia':slide?'Provia':mono?'ACROS II':superia?'SUPERIA':'FUJICOLOR';
   const band=mono?'#1b2024':slide?(/velvia/i.test(stock)?'#912464':'#10629b'):superia?'#ee3737':'#037749';
   rect(0,0,344,286,mono?'#c9cac9':white);rect(0,0,344,84,green);rect(0,84,344,6,'#79ce8e');
   txt('FUJIFILM',60,177,37,white,900,-.5,172,'Arial',1);rect(159,30,6,6,'#ed3040');
   rect(0,101,344,57,band);
   txt(brand,143,171,slide?45:32,white,900,-1,172,slide?'Georgia':'Arial',.6);
   txt(superia?'X-TRA 400':/c200/i.test(stock)?'C200':iso||'100',220,superia?180:134,superia?40:62,mono?black:band,900,-2,172,'Arial',1.4);
   txt(slide?'PROFESSIONAL   E-6':mono?'NEOPAN   •   B&W':'COLOR NEGATIVE   C-41',248,168,13,black,700,1);
   txt('DX   135  •  36 EXP',271,126,13,black,700,1)
 }else if(/ilford.*(delta|fp4|pan f|xp2)/i.test(stock)){
   const delta=/delta/i.test(stock),fp=/fp4/i.test(stock),xp=/xp2/i.test(stock);
   const color=fp?'#6589ce':xp?'#c260ac':/3200/.test(stock)?'#e67939':/400/.test(stock)?'#d95341':delta?'#69b4ce':'#c3c3c3';
   const name=delta?'DELTA':fp?'FP4':xp?'XP2':'PAN F';
   rect(0,0,344,286,'#212224');rect(0,20,344,59,white);
   txt('ILFORD',65,177,46,black,900,-1.3,172,'Arial',2);
   txt(name,147,168,delta?51:62,white,900,-1,172,'Arial',2);
   txt(delta?'PROFESSIONAL':xp?'SUPER':'PLUS',173,delta?155:78,17,color,800,2);
   rect(0,185,344,36,color);txt(iso||(fp?'125':'400'),213,70,29,black,900,-1);
   txt('BLACK & WHITE FILM',247,162,14,white,700,1);
   txt(xp?'135-36   •   C-41':'DX   •   135-36',268,117,13,white,700,1)
 }else if(/cinestill (50d|400d)/i.test(stock)){
   const day=/50d/i.test(stock),base=day?'#47bfe2':'#ff9e41';
   rect(0,0,344,286,base);holes(14,black);holes(257,black);
   txt('CINESTILL',82,188,34,black,900,-1.6,172,'Arial',.8);
   rect(0,98,344,94,'#151516');txt(day?'50D':'400D',174,180,78,white,700,-3,171,'Arial',1);
   txt('DAYLIGHT   •   5500K',220,161,14,black,700,1.2);txt('COLOR NEGATIVE FILM',239,145,11,black,700,1)

 }else{
   const colors=['#2852a0','#116762','#865094','#c6541e','#29313a','#a02a38'];
   let hash=0; for(let s of stock)hash+=s.charCodeAt(0);
   const base=/seagull/i.test(stock)?'#2f64b4':colors[hash%colors.length];
   rect(0,0,344,286,base);holes(15,white);holes(257,white);
   const name=stock.toUpperCase().replace(iso,'').trim()||'FILM';
   const words=name.split(' ');let lines=[''];for(let w of words){
    if((lines.at(-1)+w).length>12&&lines.at(-1))lines.push('');
    lines[lines.length-1]+=(lines.at(-1)?' ':'')+w;
   }
   const step=Math.min(44,78/lines.length);
   lines.forEach((v,i)=>txt(v,95+(i-(lines.length-1)/2)*step,Math.min(181,v.length*30),step*.91,white,800,0,172,'Arial',1));
   rect(0,131,344,73,white);txt(iso||'135',191,Math.min(174,(iso.length||3)*43),64,base,800,-1,172,'Arial',1);
   txt('35mm    •    36 EXP',238,130,14,white,700,.8);
 }
 // Wrap printing and edge markings.
 rect(16,0,9,286,black);rect(29,0,18,286,white);
 for(let j=0;j<66;j++)rect(30,12+j*4,16,1+(j*7%4)*.65,'#151515');
 l.save();l.translate(291,145);l.rotate(Math.PI/2);txt('135    36 EXP.    •    35mm FILM',0,210,13,black,700,1,0);l.restore();
 for(let n=0;n<9;n++)rect(303,10+n*30,26,27,n%3?'#222':'#dbd9d0');
 function grad(a,b,...stops){let g=c.createLinearGradient(a,0,b,0);for(let [pos,v] of stops)g.addColorStop(pos,v);return g}
 function path(d,fill){c.fillStyle=fill;c.fill(new Path2D(d))}
 function ellipse(x,y,rx,ry,fill){c.fillStyle=fill;c.beginPath();c.ellipse(x,y,rx,ry,0,0,Math.PI*2);c.fill()}
 function metal(x1,x2){return grad(x1,x2,[0,'#090909'],[.025,'#323232'],[.047,'#181818'],[.13,'#343434'],[.19,'#565654'],[.235,'#41413f'],[.29,'#292928'],[.41,'#181818'],[.61,'#101010'],[.78,'#050505'],[.86,'#151515'],[.91,'#282828'],[.97,'#090909'],[1,'#080808'])}
 // Pressure plate, felt-lined exit and base rim.
 path('M201 50 L233 51 Q238 52 238 58 L238 342 Q238 348 232 348 L207 350Z',grad(210,238,[0,'#000'],[.66,'#1e1e1e'],[.85,'#444'],[1,'#0e0e0e']));
 path('M231 56h5v286h-5Z','#090909');
 path('M10 53H228V351Q225 367 119 367Q15 367 10 350Z','#101010');
 path('M6 337H231V355C231 375 6 375 6 355Z',metal(6,231));
 path('M6 352 C6 372 231 372 231 352 L231 355 C231 376 6 376 6 355Z','#070707');
 path('M6 341 C6 361 231 361 231 341 L231 342 C231 362 6 362 6 342Z','#ffffff40');
 const wrap=new Path2D('M10 48H228V338 C228 355 10 355 10 338Z');
 c.save();c.clip(wrap);
 // Project label onto the curved wall of the canister.
 c.imageSmoothingQuality='high';
 for(let i=0;i<218*res;i++){
   const u=(i+.5)/(218*res)*2-1, a=Math.asin(u),bow=Math.sqrt(1-u*u);
   const sx=172+109*a;
   c.drawImage(l.canvas,sx*res,0,1/Math.max(.07,bow),l.canvas.height,10+i/res,48+bow*15,1/res+.02,293+bow*1.2)
 }
 c.fillStyle=grad(10,228,[0,'#150e05a0'],[.025,'#28130050'],[.08,'#140b001a'],[.15,'#ffebce11'],[.24,'#fffadd26'],[.38,'#fffdf503'],[.5,'#41140000'],[.7,'#18080015'],[.84,'#1b0e003c'],[.91,'#150a005a'],[.96,'#08060481'],[1,'#0b0804b8']);c.fillRect(8,38,224,322);
 c.fillStyle=grad(10,228,[0,'#fff0'],[.055,'#fff1'],[.11,'#fff0'],[.153,'#fff1'],[.29,'#fff0'],[.91,'#fff0'],[.96,'#ffffff0e'],[1,'#fff0']);c.fillRect(8,38,224,322);
 path('M9 44H230V59C228 83 9 83 9 59Z','#120a0245');
 path('M9 332 C9 351 228 351 228 332 V342 C228 361 9 361 9 342Z','#110a0119');
 c.restore();
 // Top ring with a recessed centre and hollow spindle.
 path('M6 45H231V58C231 77 6 77 6 58Z',metal(6,231));
 path('M6 54 C6 74 231 74 231 54 L231 56 C231 76 6 76 6 56Z','#ffffff0c');
 path('M6 57 C6 76 231 76 231 57 L231 59 C231 78 6 78 6 59Z','#070707');
 ellipse(118.5,45,112.5,14.5,'#373737');ellipse(118.5,45.4,111.9,14.1,'#101010');
 ellipse(118.5,46.2,104,11.8,'#252526');ellipse(118.5,46.5,102,11.3,'#080808');
 ellipse(118.5,48.6,96,9.3,'#171718');ellipse(118.5,48,59,7.2,'#080808');
 ellipse(118,47.6,44,6,'#232323');ellipse(118,47.8,42,5.5,'#0a0a0a');
 path('M80 7H157V46 C157 54 80 54 80 46Z',metal(80,157));
 ellipse(118.5,7.4,38.6,6.4,'#444');ellipse(118.5,7.9,38.1,6.1,'#242424');
 ellipse(118.5,7.8,31.2,4.85,'#070707');ellipse(118.5,9.3,25,3,'#111');
 // A slight matte grain prevents the inks from looking like flat plastic.
 const pixels=c.getImageData(0,0,c.canvas.width,c.canvas.height);let seed=987654;
 for(let i=0;i<pixels.data.length;i+=4){if(!pixels.data[i+3])continue;
   seed=(seed*16807)%2147483647;
   const noise=(seed/2147483647-.5)*(pixels.data[i]<60?12:21);
   for(let k=0;k<3;k++)pixels.data[i+k]+=noise;
 }
 c.resetTransform();c.putImageData(pixels,0,0);
 const url=c.canvas.toDataURL('image/webp',.94);
 if(paintCache.size>45)paintCache.delete(paintCache.keys().next().value);
 paintCache.set(stock,url);return url
}
