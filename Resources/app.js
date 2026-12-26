'use strict';
const $=id=>document.getElementById(id), all=s=>[...document.querySelectorAll(s)];
const ui={rail:$('rail'),strip:$('strip'),film:$('film'),stage:$('stage'),viewer:$('viewer'),screen:$('screen'),grid:$('grid'),ticks:$('ticks'),info:$('info')};
const clamp=(n,min,max)=>Math.min(max,Math.max(min,n));
const mod=(n,m)=>((n%m)+m)%m;
const pad=n=>String(n).padStart(2,'0');
const shortDate=s=>s?new Date(s+'T12:00:00').toLocaleDateString('en-US',{month:'short',day:'numeric',year:'numeric'}):'';
const reduce=matchMedia('(prefers-reduced-motion: reduce)');
let settings={},rewinding=false,filters={},stars=new Set();
const native=(op,payload={})=>window.webkit.messageHandlers.library.postMessage({op,...payload});
function readPref(key){return settings[key]}
function pref(key,value){settings[key]=value;native('pref',{key,value}).catch(report)}
function el(tag,cls,text){const item=document.createElement(tag);if(cls)item.className=cls;if(text!==undefined)item.textContent=text;return item}
function picture(src,alt=''){const img=el('img');img.draggable=false;img.alt=alt;img.src=src;return img}
function notify(text){$('toast').textContent=text;$('toast').hidden=false;clearTimeout(notify.timeout);notify.timeout=setTimeout(()=>$('toast').hidden=true,3900)}
let imported=[],showSamples=readPref('demo')!=='0',rolls=showSamples?[...samples]:[],index=showSamples?3:0;
let mode='shelf',fromGrid=false,frame=0,position=index,target=index,framePos=0,moveID,drag=null,opened=0,transitionID=0;
let pitch=0,stripH=0,rollHeight=0,spacing=0;
const current=()=>rolls[index],isStrip=()=>mode==='strip',viewing=()=>!ui.viewer.hidden;
const nitems=()=>isStrip()?current().photos.length:rolls.length;
const currentNumber=()=>isStrip()?frame:index;
const looping=()=>!isStrip()&&rolls.length>=7;
function wrapDistance(n){const size=rolls.length;return looping()?mod(n+size/2,size)-size/2:n}
function resetWheel(){
 if(glide.active){
  clearGlide(true);
  position=target=index
 }
}
let keyboardFocus=false;
document.addEventListener('pointerdown',()=>keyboardFocus=false,true);
const makeRoll=(roll,i)=>{
 const b=el('button','roll');b.setAttribute('aria-label',[roll.title,roll.stock].filter(Boolean).join(' · '));b.dataset.i=i;b.append(picture(paintRoll(roll.stock)));
 b.onclick=()=>{if(isStrip())goBack();else if(index===i)openRoll();else select(i)};
 return b
};
function buildShelf(){
 ui.rail.replaceChildren(...rolls.map(makeRoll));ui.grid.replaceChildren();
 if(!rolls.length){let empty=el('div','empty');empty.append(el('h2','','Your shelf is empty'),el('p','','Import a 35mm roll to start your collection.'));if(filtered()){empty.replaceChildren(el('h2','','No matching rolls'));const reset=el('button','solid','Clear filters');reset.onclick=clearFilters;empty.append(reset)}ui.grid.append(empty)}
 for(let [i,r] of rolls.entries()){
   let b=el('button','card'),s=el('div','smallRoll');s.append(picture(paintRoll(r.stock)));let m=el('div','metadata');
   for(const x of [r.photos.length+' '+(r.photos.length===1?'frame':'frames'),shortDate(r.date)].filter(Boolean))m.append(el('span','',x));
   b.append(s,el('strong','',r.title||r.stock));if(r.title)b.append(el('small','',r.stock));b.append(m);
   b.onclick=()=>{index=target=position=i;openRoll(true)};ui.grid.append(b)
 }
 position=target=index;
 setMode(mode==='grid'?'grid':'shelf');measure();
}
function refreshLibrary(id){
 finishGlide();cancelAnimationFrame(moveID);
 rolls=available().filter(r=>matchesRoll(r,filters));
 $('filter').setAttribute('aria-pressed',String(filtered()));
 index=Math.max(0,rolls.findIndex(r=>r.id===id));
 buildShelf()
}
function setMode(next){
 mode=next;resetWheel();document.body.dataset.mode=next;
 const g=mode==='grid',s=isStrip();
 document.querySelector('nav').hidden=s;
 $('import').hidden=s;$('back').hidden=$('details').hidden=!s;document.querySelector('.logo').hidden=s;
 ui.grid.hidden=!g&&rolls.length>0;ui.stage.hidden=ui.info.hidden=ui.ticks.hidden=g||!rolls.length;
 $('shelfView').setAttribute('aria-pressed',String(!g));$('gridView').setAttribute('aria-pressed',String(g));
 $('previous').setAttribute('aria-label',s?'Previous frame':'Previous roll');$('following').setAttribute('aria-label',s?'Next frame':'Next roll');
 $('openHint').textContent=s?'View photo':'Open roll';
 updateInfo();if(!g&&rolls.length)measure()
}
function updateInfo(){
 const r=current(),n=currentNumber(),total=nitems(),s=isStrip();
 if(!r){$('count').textContent='0 rolls';$('tips').hidden=true;return}
 $('tips').hidden=false;setLeader(r.stock);
 $('count').replaceChildren(el('b','',pad(n+1)),el('i','','/'),el('span','',pad(total)));
 refreshStar();
 $('title').textContent=r.title||r.stock;$('title').title=r.title||r.stock;
 let meta=[r.title?r.stock:'',r.camera,s?'Frame '+pad(n+1):r.photos.length+(r.photos.length===1?' frame':' frames'),shortDate(r.date)].filter(Boolean);
 $('subtitle').replaceChildren(...meta.map(x=>el('span','',x)));
 $('previous').disabled=!looping()&&!n;$('following').disabled=!looping()&&n===total-1;
 [...ui.rail.children].forEach((b,i)=>{b.tabIndex=i===index?0:-1;b.setAttribute('aria-current',String(i===index))});
 if(s)[...ui.film.children].forEach((b,i)=>{b.tabIndex=i===frame?0:-1;b.setAttribute('aria-current',String(i===frame))});
 const max=innerWidth<540?9:15,begin=clamp(n-Math.floor(max/2),0,Math.max(0,total-max));
 ui.ticks.replaceChildren();for(let i=begin;i<Math.min(total,begin+max);i++){
   const btn=el('button','tick');btn.setAttribute('aria-label',s?'Frame '+(i+1):rolls[i].stock+' · roll '+(i+1));btn.setAttribute('aria-current',String(i===n));btn.onclick=()=>select(i);ui.ticks.append(btn)
 }
}
// Model the die-cut 135 leader in millimetres. Ten perforations span
// 1.25 frames. The narrow tongue retains only the upper row.
const leaderCache=new Map();
function leaderArt(mono){
 if(leaderCache.has(mono))return leaderCache.get(mono);
 const c=el('canvas'),s=24,w=47.5,h=35;
 c.width=w*s;c.height=h*s;
 const g=c.getContext('2d');g.scale(s,s);
 const path=new Path2D('M0 0 H24 C33 0 40 .35 45.9 1.25 Q46.64 1.39 46.64 2.08 V4.1 L47.46 4.8 V18.95 Q47.48 20.35 46.1 20.11 C40.8 19.25 33 18.86 23 18.86 C17.3 18.86 15.75 21.55 14.75 27.85 C14 32.57 12.14 35 8 35 H0 Z');
 const holes=new Path2D();
 for(let i=0;i<10;i++){
  const x=4.75*(i+.5);
  const bend=1.28*Math.pow(Math.max(0,(x-24)/23.5),2);
  holes.roundRect(x-1.01,1.22+bend,2.02,2.52,.44);
  if(i<3)holes.roundRect(x-1.01,31.26,2.02,2.52,.44);
 }
 g.save();g.clip(path);
 const tone=g.createLinearGradient(0,0,w,0);
 const colors=mono?['#242426','#28252b','#343439','#444348','#3c393e','#524e54','#69686b','#49484a','#2d2b30']:
 ['#211d1a','#291e1b','#3a241d','#573125','#46291f','#69442f','#90694b','#693e27','#41251a'];
 [0,.1,.23,.39,.52,.70,.82,.92,1].forEach((p,i)=>tone.addColorStop(p,colors[i]));
 g.fillStyle=tone;g.fillRect(0,0,w,h);
 const gloss=g.createLinearGradient(0,0,-1,20);
 for(const [p,col] of [[0,'#ffffff35'],[.07,'#f7d4bf13'],[.24,'#ffffff00'],[.61,'#17020a1c'],[.82,'#13040c26'],[1,'#24101938']])gloss.addColorStop(p,col);
 g.fillStyle=gloss;g.fillRect(0,0,w,h);
 const reflected=g.createLinearGradient(28,0,45,1.8);
 reflected.addColorStop(0,'#fff0');reflected.addColorStop(.42,'#fff5ec18');reflected.addColorStop(.55,'#fff5ec24');reflected.addColorStop(.88,'#fff0');
 g.fillStyle=reflected;g.fillRect(0,0,w,h);
 g.lineWidth=.13;g.strokeStyle='#ffe4c285';g.stroke(path);
 g.strokeStyle='#12070099';g.lineWidth=.085;g.stroke(holes);
 g.save();g.translate(0,.075);g.strokeStyle='#fff3e04d';g.lineWidth=.065;g.stroke(holes);g.restore();
 g.globalCompositeOperation='destination-out';g.fillStyle='#000';g.fill(holes);g.restore();
 const pix=g.getImageData(0,0,c.width,c.height);
 let seed=71;
 for(let i=0;i<pix.data.length;i+=4){
  if(!pix.data[i+3])continue;
  seed=seed*16807%2147483647;const grain=(seed/2147483647-.5)*16;
  for(let j=0;j<3;j++)pix.data[i+j]+=grain
 }
 g.resetTransform();g.putImageData(pix,0,0);
 const result=c.toDataURL('image/png');leaderCache.set(mono,result);return result
}
const isBW=stock=>/ilford|fomapan|tri[- ]?x|t[- ]?max|acros|黑白|monochrome|kentmere|orwo un|rollei (retro|rpx)/i.test(stock);
const tip=$('tongue'),sleeve=$('sleeve');
tip.onclick=()=>{if(mode==='shelf'&&opened===0)openRoll()};
function setLeader(stock){
 const mono=isBW(stock);
 const type=mono?'mono':'color';
 if(tip.dataset.emulsion!==type){
   tip.dataset.emulsion=type;tip.src=leaderArt(mono);
   ui.stage.classList.toggle('mono',mono);
 }
}
function drawLeader(left,top,height,scale){
 // All positions are relative to the axis of the currently selected spool.
 // As the roll opens, the die-cut tip leads the moving strip out of the slot.
 const unit=height*.73/.93;
 const slot=left+height*.301;
 const travel=clamp((opened-.05)/.94,0,1);
 const stubLength=clamp((spacing/rollHeight-.44)*height,.285*height,.51*height);
 const extent=stubLength+(innerWidth*.5-slot+1.28*unit-stubLength)*travel;
 const handoff=clamp((travel-.43)*2.3,0,1);
 sleeve.style.transform='translate3d('+slot+'px,'+(top+height*.05)+'px,0) translateY(-50%)';
 sleeve.style.width=Math.max(0,extent)+'px';sleeve.style.height=height*.73+'px';
 sleeve.style.setProperty('--perforation',unit/8+'px');
 // Fade the tongue at the midpoint before anchoring it to the next roll.
 const weight=glide.active&&!isStrip()?clamp((.5-Math.abs(position-target))*6,0,1):1;
 sleeve.style.opacity=weight*clamp((scale-.80)*5,0,1)*(1-clamp((travel-.88)/.12,0,1));
 sleeve.style.visibility=opened===1?'hidden':'visible';
 if(!ui.strip.hidden){
   const cut=Math.max(0,innerWidth/2+slot-2);
   const right=Math.max(0,innerWidth/2-slot-extent+unit*1.23);
   ui.strip.style.clipPath='inset(0 '+right+'px 0 '+cut+'px)';
   ui.strip.style.opacity=handoff;
   ui.strip.style.transform='translateY(-50%) translateY('+(top+height*.05)+'px) scaleY('+(height*.73/stripH)+')';
   ui.film.style.transform='translate3d('+(-(framePos+.5)*pitch-(1-handoff)*pitch*.18)+'px,0,0)';

 }
}

function measure(){
 $('browseHint').textContent=innerWidth<=700?'Swipe to browse':'Scroll to browse';
 if(mode==='grid'||!rolls.length)return;
 rollHeight=ui.rail.firstChild.offsetHeight;
 pitch=Math.round(Math.min(innerWidth*(innerWidth<700?.79:.36),innerHeight*(innerHeight<620?.33:.39),530));
 stripH=Math.round(pitch*.93);spacing=Math.max(rollHeight*.8,innerWidth*(innerWidth<700?.45:innerWidth<950?.285:.224));
 $('pointer').style.marginLeft=(-rollHeight*.11)+'px';
 sleeve.style.visibility='visible';
 document.documentElement.style.setProperty('--step',pitch+'px');document.documentElement.style.setProperty('--stripH',stripH+'px');
 layout()
}
function layout(){
 // Keep the start of frame one visible even on phone screens.
 const leader=clamp(innerWidth*.5-pitch*.9,pitch*.595,pitch*.9);
 const xSlot=-leader-framePos*pitch;
 const loadedHeight=stripH*1.37,loadX=xSlot-loadedHeight*.294;
 if(isStrip()&&opened===1&&sleeve.style.visibility==='hidden'&&!rewinding){
   ui.rail.children[index].style.transform='translate(-50%,-50%) translate3d('+loadX+'px,'+(-loadedHeight*.05)+'px,0) scale('+(loadedHeight/rollHeight)+')';
   ui.strip.style.clipPath='inset(0 0 0 '+Math.max(0,innerWidth/2+loadX+loadedHeight*.301-2)+'px)';
   ui.film.style.transform='translate3d('+(-(framePos+.5)*pitch)+'px,0,0)';
   return
 }
 const shelfWidth=spacing;
 for(let i=0;i<rolls.length;i++){
   const b=ui.rail.children[i],d=wrapDistance(i-position),a=Math.abs(d);
   const scale=1/(1+.303*a+.037*a*a);
   const x=rollHeight*(-.11+.18*Math.min(1,Math.max(0,d)))+Math.sign(d)*shelfWidth*(a<=1?a:1+Math.min(1,a-1)*.77+Math.max(0,a-2)*.60);
   const selected=i===index;
   const y=(1-scale)*rollHeight*.105;
   const sc=selected?scale+(loadedHeight/rollHeight-scale)*opened:scale;
   const left=selected?x+(loadX-x)*opened:x+Math.sign(d)*innerWidth*.72*opened;
   const top=selected?y*(1-opened)-loadedHeight*.05*opened:y;
   if(selected)drawLeader(left,top,sc*rollHeight,scale);
   b.style.transform='translate(-50%,-50%) translate3d('+left+'px,'+top+'px,0) scale('+sc+')';
   b.style.zIndex=selected?'6':String(Math.max(0,4-Math.floor(a)));
   b.style.opacity=selected?1:clamp(1-(a-3)*2,0,1)*(1-opened);
   b.style.visibility=(!selected&&opened===1)||a>=3.5?'hidden':'visible';
   b.style.pointerEvents=opened>0&&!selected?'none':'auto'
 }

}
function animate(){
 cancelAnimationFrame(moveID);
 let prev=performance.now();
 function next(t){
  const f=reduce.matches?1:1-Math.exp(-Math.max(6,t-prev)/88);prev=t;
  const delta=isStrip()?frame-framePos:target-position;
  if(isStrip())framePos+=Math.abs(delta)<.001?delta:delta*f;else position+=Math.abs(delta)<.001?delta:delta*f;
  layout();if(Math.abs(delta)>=.001)moveID=requestAnimationFrame(next)
 }
 moveID=requestAnimationFrame(next)
}
function select(n){
 if(rewinding||!rolls.length||mode==='grid')return;
 const old=currentNumber();clearGlide(true);
 if(isStrip()){
   frame=clamp(n,0,nitems()-1);
   if(viewing())showPhoto(false);
 }else{
   index=looping()?mod(n,rolls.length):clamp(n,0,nitems()-1);
   target+=wrapDistance(index-target);
 }
 if(old!==currentNumber())sound('tick');updateInfo();animate()
}
function step(dir){select(currentNumber()+dir)}
let activeURLs=[];
function release(){for(let url of activeURLs)URL.revokeObjectURL(url);activeURLs=[]}
function srcOf(p,full=false){
 if(p.src)return p.src;
 const url=URL.createObjectURL(full?p.file:p.preview);activeURLs.push(url);return url
}
function makeFilm(){
 release();ui.film.replaceChildren();
 current().photos.forEach((p,i)=>{
  let b=el('button','frame'),edge=el('div','edgecode'),num=el('div','frameid');
  if(i===0){
   const leader=el('div','leader');leader.setAttribute('aria-hidden','true');
   leader.append(el('div','fog'),el('div','leaderCode','00A'),el('div','leaderBars'));b.append(leader)
  }
  if(i===current().photos.length-1){
   const end=picture(leaderArt(isBW(current().stock)));end.className='looseEnd';b.append(end)
  }
  b.setAttribute('aria-label','View frame '+(i+1));edge.append(el('span','',current().stock),el('span','',pad(i+1)));
  num.append(el('span','','▶  '+pad(i+1)),el('span','',pad(i+1)+'A'));
  b.classList.toggle('marked',starred(current(),i));const img=picture(srcOf(p));img.loading='lazy';b.append(edge,img,num);b.onclick=()=>{select(i);showPhoto(true,b)};ui.film.append(b)
 })
}
function reveal(open,instant=false,done=null){
 cancelAnimationFrame(transitionID);
 const start=opened,end=open?1:0,t0=performance.now(),duration=instant||reduce.matches?1:open?990:690;
 function draw(t){
   const p=clamp((t-t0)/duration,0,1),ease=p*p*(3-2*p);
   opened=start+(end-start)*ease;layout();
   if(p<1)transitionID=requestAnimationFrame(draw);
   else if(!open){ui.strip.hidden=true;ui.film.replaceChildren();release();done?.()}
 }
 draw(t0+(duration===1?1:0))
}
function openRoll(grid=false,instant=false){
 if(!rolls.length||isStrip())return;
 sleeve.style.visibility='visible';
 fromGrid=grid;position=target=index;frame=framePos=0;
 cancelAnimationFrame(moveID);pref('latest',current().id);
 makeFilm();ui.strip.hidden=false;setMode('strip');reveal(true,instant);
 if(!instant)sound('wind',reduce.matches?280:990)
}
function goBack(home=false){
 if(rewinding)return;
 if(viewing()){closePhoto();return}
 if(!isStrip()){setMode('shelf');return}
 clearGlide(true);cancelAnimationFrame(moveID);cancelAnimationFrame(transitionID);drag=null;
 const g=fromGrid&&!home,origin=framePos,t0=performance.now(),id=current().id;
 const duration=reduce.matches||origin<.01?0:Math.min(1050,250+150*Math.sqrt(origin));
 rewinding=true;document.body.classList.add('rewinding');
 sound('rewind',reduce.matches?280:duration+690);
 function wind(t){
   const u=duration?clamp((t-t0)/duration,0,1):1;
   framePos=origin*(1-u*u*(3-2*u));layout();
   const nearest=Math.round(framePos);
   if(nearest!==frame){frame=nearest;updateInfo()}
   if(u<1){transitionID=requestAnimationFrame(wind);return}
   frame=framePos=0;
   reveal(false,false,()=>{
     rewinding=false;document.body.classList.remove('rewinding');glide.quietUntil=performance.now()+100;
     mode=g?'grid':'shelf';
     if(libraryChanged||!matchesRoll(current(),filters)){libraryChanged=false;refreshLibrary(id)}else setMode(mode)
   })
 }
 wind(t0)
}
$('shelfView').onclick=()=>setMode('shelf');$('gridView').onclick=()=>setMode('grid');
document.querySelector('.logo').onclick=()=>goBack(true);
$('back').onclick=()=>goBack();$('previous').onclick=()=>step(-1);$('following').onclick=()=>step(1);
$('selected').onclick=()=>isStrip()?showPhoto(true):openRoll();
window.onresize=()=>{if(!document.body.dataset.ready)return;measure();updateInfo();if(viewing())placePhoto()};
let zoom=1,panX=0,panY=0,fullUrl=null,priorFocus=null;
function placePhoto(){const img=$('full');const w=img.clientWidth,h=img.clientHeight,ratio=(img.naturalWidth||1)/(img.naturalHeight||1);const dx=Math.max(0,Math.min(w,h*ratio)*zoom-w)/2,dy=Math.max(0,Math.min(h,w/ratio)*zoom-h)/2;
 panX=clamp(panX,-dx,dx);panY=clamp(panY,-dy,dy);img.style.transform='translate('+panX+'px,'+panY+'px) scale('+zoom+')';
 img.style.cursor=zoom===1?'zoom-in':'zoom-out';$('zoomPhoto').setAttribute('aria-label',zoom===1?'Zoom in':'Zoom out');$('zoomPhoto').querySelector('use').setAttribute('href',zoom===1?'#zoom':'#shrink')
}
function resetZoom(){zoom=1;panX=panY=0;placePhoto()}
function toggleZoom(event){finishGlide();if(zoom===1){zoom=2.3;if(event?.currentTarget===$('full')){panX=(innerWidth/2-event.clientX)*(zoom-1);panY=(innerHeight/2-event.clientY)*(zoom-1)}placePhoto()}else resetZoom()}
function updateCaption(){
 const p=current().photos[frame];
 $('viewerName').textContent=current().title||current().stock;$('frameNumber').textContent=pad(frame+1)+' / '+pad(nitems());
 $('credit').textContent=p.source?'Sample photo · Unsplash':p.name;
 if(p.source)$('credit').href=p.source;else $('credit').removeAttribute('href');
 $('prevPhoto').disabled=!frame;$('nextPhoto').disabled=frame===nitems()-1;
}
function showPhoto(enter,origin){
 if(enter&&glide.active)finishGlide();
 const p=current().photos[frame];
 if(enter){
   priorFocus=origin||ui.film.children[frame];ui.viewer.hidden=false;resetWheel();
   for(let item of document.querySelectorAll('main,header,footer'))item.inert=true;
   $('closeViewer').focus({preventScroll:true});
 }
 if(fullUrl)URL.revokeObjectURL(fullUrl);
 fullUrl=p.file?URL.createObjectURL(p.file):null;
 const img=$('full');
 // A thumbnail fills the gap while a large original decodes.
 img.style.backgroundImage=fullUrl||p.full?'url("'+ui.film.children[frame].lastElementChild.src+'")':'';
 img.onload=()=>{img.style.backgroundImage=''};
 img.onerror=()=>{if(!ui.viewer.hidden){img.style.backgroundImage='';notify('Could not load the full scan. Check the Rollcase folder in Finder.')}};
 img.src=fullUrl||p.full||p.src;img.alt=p.name||current().stock+' frame '+(frame+1);resetZoom();
 updateCaption();
 if(enter&&!reduce.matches){
   const box=priorFocus.getBoundingClientRect();
   img.animate([{opacity:.5,transform:'translate('+((box.x+box.width/2)-innerWidth/2)+'px,'+((box.y+box.height/2)-innerHeight/2)+'px) scale(.42)'},{opacity:1,transform:'none'}],{duration:320,easing:'cubic-bezier(.2,.75,.2,1)'})
 }
}
function closePhoto(){
 if(glide.active){clearGlide();framePos=frame;layout()}
 ui.viewer.hidden=true;$('full').removeAttribute('src');if(fullUrl)URL.revokeObjectURL(fullUrl);fullUrl=null;
 for(let item of document.querySelectorAll('main,header,footer'))item.inert=false;
 resetWheel();ui.film.children[frame]?.focus({preventScroll:true});
 if(returnToSheet){returnToSheet=false;contact(false)}
}
$('prevPhoto').onclick=()=>step(-1);$('nextPhoto').onclick=()=>step(1);$('closeViewer').onclick=closePhoto;
$('zoomPhoto').onclick=toggleZoom;$('full').onclick=toggleZoom;
// A wheel gesture has a fractional destination. Keep the button/keyboard
// animation separate so it can interrupt either the glide or the final snap.
const glide={active:false,dest:0,raf:0,time:0,last:0,origin:0,quietUntil:0,slides:new Map()};
const settleDelay=125;
const glidePosition=()=>isStrip()?framePos:position;
function clearGlide(interrupted=false){
 if(!glide.active)return;
 if(interrupted&&performance.now()-glide.last<100)glide.quietUntil=performance.now()+100;
 cancelAnimationFrame(glide.raf);
 glide.active=false;glide.raf=0;
 if(glide.full){
  glide.full.style.translate='';glide.full=null;
  for(const img of glide.slides.values())img.remove();
  glide.slides.clear()
 }
}
function startGlide(t){
 cancelAnimationFrame(moveID);
 glide.active=true;glide.origin=currentNumber();glide.time=t-12;
 if(viewing()){
  // The lightbox jumps immediately on arrow presses. Its strip may still be
  // catching up underneath, so begin at the photo actually on screen.
  framePos=frame;glide.full=$('full');
  glide.full.getAnimations().forEach(a=>a.cancel());resetZoom()
 }
 glide.dest=glidePosition()
}
function slidePhotos(value){
 const base=glide.origin;
 const offset=i=>((i-value)*102)+'% 0';
 glide.full.style.translate=offset(base);
 const left=Math.floor(value),right=Math.ceil(value);
 for(const [i,img] of glide.slides){
  if(i<left||i>right){img.remove();glide.slides.delete(i)}
 }
 for(let i=left;i<=right;i++){
  if(i===base)continue;
  let img=glide.slides.get(i);
  if(!img){
   // Reuse the already prepared scans during movement. Open just the
   // selected original after settling, even when crossing an entire roll.
   img=picture(ui.film.children[i].lastElementChild.src);
   img.className='glidePhoto';img.setAttribute('aria-hidden','true');
   glide.slides.set(i,img);ui.screen.append(img)
  }
  img.style.translate=offset(i)
 }
}
function drawGlide(value){
 const nearest=Math.round(value);
 if(!isStrip()){
  // Keep the fractional track continuous across the seam. Only the label
  // and selected item wrap, so the canisters never reverse or jump.
  position=value;target=nearest;
  const roll=looping()?mod(nearest,rolls.length):nearest;
  if(index!==roll){index=roll;sound('tick');updateInfo()}
  layout();return
 }
 framePos=value;
 if(nearest!==frame){
  frame=nearest;sound('tick');updateInfo();
  if(viewing())updateCaption()
 }
 if(viewing())slidePhotos(value);
 layout()
}
function finishGlide(){
 if(!glide.active)return;
 const reload=viewing()&&frame!==glide.origin;
 clearGlide(true);
 if(isStrip())framePos=frame;
 else position=target=index;
 if(reload)showPhoto(false);
 layout()
}
function glideTick(t){
 glide.raf=0;
 if(!glide.active)return;
 const dt=clamp(t-glide.time,1,70);
 glide.time=t;
 const idle=t-glide.last,at=glidePosition();
 if(idle<settleDelay){
  // A short time-based filter smooths stepped mice without adding artificial
  // momentum on top of the trackpad's own inertia.
  const gain=reduce.matches?1:1-Math.exp(-dt/31);
  drawGlide(at+(glide.dest-at)*gain)
 }else{
  if(glide.snapAt===null){
   glide.snapAt=t;glide.from=at;glide.to=Math.round(glide.dest)
  }
  const p=reduce.matches?1:clamp((t-glide.snapAt)/185,0,1);
  const u=1-Math.pow(1-p,3);
  drawGlide(glide.from+(glide.to-glide.from)*u);
  if(p===1||Math.abs(glide.to-glidePosition())<.00015){finishGlide();return}
 }
 glide.raf=requestAnimationFrame(glideTick)
}
function scrollItems(delta,unit){
 const stride=isStrip()?pitch:spacing;
 if(rewinding||drag?.active||nitems()<2||!stride)return;
 const t=performance.now();
 if(t<glide.quietUntil){glide.quietUntil=t+100;return}
 // Use the actual roll spacing or frame width for pixel-based swipes.
 const amount=unit===1?delta/4:unit===2?delta:delta/stride;
 const at=glidePosition(),wrap=looping();
 if(!glide.active){
  if(!wrap&&((at<=0&&amount<0)||(at>=nitems()-1&&amount>0)))return;
  startGlide(t)
 }
 if(glide.snapAt!=null)glide.dest=at;
 glide.snapAt=null;glide.last=t;
 const dest=glide.dest+amount;
 glide.dest=wrap?dest:clamp(dest,0,nitems()-1);
 if(!glide.raf)glide.raf=requestAnimationFrame(glideTick)
}

window.addEventListener('wheel',e=>{
 if(document.querySelector('dialog[open]')||mode==='grid'||!rolls.length||e.ctrlKey)return;
 e.preventDefault();
 const unit=e.deltaMode;
 const d=Math.abs(e.deltaX)>Math.abs(e.deltaY)?e.deltaX:e.deltaY;
 if(d)scrollItems(d,unit)
},{passive:false});
function gestures(surface){
 surface.addEventListener('pointerdown',e=>{
  if(rewinding||e.button!==0||!e.isPrimary||drag||!rolls.length)return;
  if(glide.active){
   if(viewing())finishGlide();else clearGlide(true)
  }
  drag={start:e.clientX,y:e.clientY,pos:isStrip()?framePos:position,id:e.pointerId,active:false,dx:panX,dy:panY}
 });
 surface.addEventListener('pointermove',e=>{
  if(!drag||drag.id!==e.pointerId)return;
  const delta=e.clientX-drag.start,dy=e.clientY-drag.y;
  if(!drag.active&&Math.abs(delta)<5&&Math.abs(dy)<6)return;
  drag.active=true;surface.setPointerCapture(e.pointerId);
  if(viewing()){if(zoom>1){panX=drag.dx+delta;panY=drag.dy+dy;placePhoto()}return}
  cancelAnimationFrame(moveID);
  const was=Math.round(glidePosition());const pos=drag.pos-delta/(isStrip()?pitch:spacing);
  if(isStrip())framePos=clamp(pos,0,nitems()-1);else position=looping()?pos:clamp(pos,0,nitems()-1);
  if(Math.round(glidePosition())!==was)sound('tick');layout()
 });
 function end(e){
  if(!drag||drag.id!==e.pointerId)return;
  const {active,start,pos}=drag;drag=null;
  if(!active){if(!viewing()&&(isStrip()?framePos!==frame:position!==target))animate();return}
  const dx=start-e.clientX;
  if(viewing()){if(zoom===1&&Math.abs(dx)>35)step(Math.sign(dx));return}
  let v=isStrip()?framePos:position;
  if(Math.abs(dx)>30&&Math.round(v)===Math.round(pos))v=Math.round(pos)+Math.sign(dx);
  if(!isStrip())target=position;
  select(Math.round(v))
 }
 surface.addEventListener('pointerup',end);surface.addEventListener('pointercancel',end)
}
gestures(ui.stage);gestures(ui.screen);
document.addEventListener('keydown',e=>{
 if(document.querySelector('dialog[open]')||e.ctrlKey||e.altKey||e.metaKey)return;
 if(rewinding){e.preventDefault();return}
 if(e.key.toLowerCase()==='f'&&isStrip()){if(!e.repeat)toggleStar();return}
 if(e.key==='Tab')keyboardFocus=true;
 if(e.key==='Escape'){keyboardFocus=false;goBack();return}
 if(e.key==='?'&&!viewing()){$('help').click();return}
 if(!rolls.length||mode==='grid')return;
 if(e.key==='ArrowRight'||e.key==='ArrowLeft'){keyboardFocus=false;e.preventDefault();step(e.key==='ArrowRight'?1:-1);return}
 if(e.key==='Home'||e.key==='End'){e.preventDefault();select(e.key==='Home'?0:nitems()-1);return}
 if(e.key==='Enter'||e.key===' '){
   if(keyboardFocus&&e.target.matches('a,button')&&!e.target.matches('.roll,.frame'))return;
   e.preventDefault();if(e.repeat)return;
   if(viewing())toggleZoom();else if(isStrip())showPhoto(true);else openRoll()
 }
});

let selectedFiles=[],previewURLs=[],busy=false;
function clearPreviews(){previewURLs.forEach(u=>URL.revokeObjectURL(u));previewURLs=[];$('previews').replaceChildren();$('previews').hidden=true}
const error=document.querySelector('.error');
const collator=new Intl.Collator(undefined,{numeric:true,sensitivity:'base'});
function checkImport(){$('saveRoll').disabled=busy||(!editing&&!selectedFiles.length)||!$('stock').value.trim()}
function pick(files){
 if(busy||!files.length)return;
 clearPreviews();error.textContent='';
 selectedFiles=[...files].sort((a,b)=>collator.compare(a.name,b.name));
 if(selectedFiles.some(f=>!/^image\/(jpeg|png|webp|tiff|heic|heif)$/i.test(f.type)&&!(/\.(jpe?g|png|webp|tiff?|heic|heif)$/i.test(f.name)))){
  error.textContent='Choose JPEG, PNG, WebP, HEIC or TIFF scans.';selectedFiles=[]
 }
 if(selectedFiles.length){
  const n=selectedFiles.length;
  $('choose').querySelector('strong').textContent=n+(n===1?' scan':' scans')+' selected · Choose again';
  $('previews').hidden=false;
  for(const file of selectedFiles.slice(0,10)){
    const url=URL.createObjectURL(file);previewURLs.push(url);
    let img=picture(url,file.name);img.title=file.name;$('previews').append(img)
  }
 }else $('choose').querySelector('strong').textContent='Select photos or drop them here';
 checkImport()
}
$('choose').onclick=()=>$('files').click();$('files').onchange=e=>pick(e.target.files);
$('drop').ondragover=e=>{e.preventDefault();$('drop').classList.add('over')};
$('drop').ondragleave=()=>$('drop').classList.remove('over');
$('drop').ondrop=e=>{e.preventDefault();$('drop').classList.remove('over');pick(e.dataTransfer.files)};
$('importer').onclose=()=>{clearPreviews();selectedFiles=[];$('files').value=''};
$('importer').oncancel=e=>{if(busy)e.preventDefault()};
