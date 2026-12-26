import fs from 'node:fs'
import vm from 'node:vm'
import assert from 'node:assert/strict'
const app=fs.readFileSync('Resources/app.js','utf8')
const html=fs.readFileSync('Resources/index.html','utf8');
const scripts=['gallery','rolls','app','library'].map(x=>fs.readFileSync('Resources/'+x+'.js','utf8')).join('\n');
new vm.Script(scripts)
const controls=[...scripts.matchAll(/\$\('([^']+)'\)/g)].map(m=>m[1])
const ids=[...html.matchAll(/\sid="([^"]+)"/g)].map(m=>m[1])
assert.deepEqual(controls.filter(x=>!ids.includes(x)),[])
let now=1000,seq=0,hear,raf=new Map(),captions=[],loads=[],slides=new Set(),steps=[],samples=[],isFull=false
const c={rewinding:false,sound(){},window:{addEventListener:(type,f)=>hear=f},document:{querySelector:()=>null},rolls:[0,1,2],mode:'shelf',
 position:0,target:0,index:0,spacing:300,frame:0,framePos:0,moveID:0,drag:null,reduce:{matches:false},pitch:320,
 isStrip:()=>c.mode==='strip',nitems:()=>c.isStrip()?12:c.rolls.length,viewing:()=>isFull,performance:{now:()=>now},clamp:(n,min,max)=>Math.min(max,Math.max(min,n)),
 updateInfo(){},updateCaption:()=>captions.push(c.frame),showPhoto:()=>loads.push(c.frame),layout:()=>samples.push(c.framePos),
 currentNumber:()=>c.isStrip()?c.frame:c.index,resetZoom(){},requestAnimationFrame:f=>{raf.set(++seq,f);return seq},cancelAnimationFrame:i=>raf.delete(i),
 $:()=>({getAnimations:()=>[],style:{}}),picture:src=>({src,style:{},setAttribute(){},remove(){slides.delete(this)}}),
 ui:{film:{children:Array.from({length:12},(_,i)=>({lastElementChild:{src:'thumb'+i}}))},screen:{append(img){slides.add(img)}}}
}
const code=app.slice(app.indexOf('const mod='),app.indexOf('const pad='))+app.slice(app.indexOf('const looping='),app.indexOf('let keyboardFocus'))+app.slice(app.indexOf('function animate()'),app.indexOf('let activeURLs='))+app.slice(app.indexOf('const glide='),app.indexOf('function gestures'))+'\nthis.glide=glide;'
vm.runInNewContext(code,c)
function tick(dt){const until=now+dt;while(now<until){now=Math.min(until,now+10);const calls=[...raf.values()];raf.clear();for(const f of calls)f(now)}}
function wheel(x,y,dt=0,unit=0){tick(dt);hear({deltaX:x,deltaY:y,deltaMode:unit,preventDefault(){}})}
function settled(want){tick(900);assert.equal(c.frame,want);assert.equal(c.framePos,want);assert.equal(raf.size,0);assert(!c.glide.active);assert.equal(slides.size,0)}
function shelfSettled(want){tick(900);assert.equal(c.index,want);assert.equal(c.wrapDistance(c.position-want),0);assert.equal(c.target,c.position);assert.equal(raf.size,0);assert(!c.glide.active)}
wheel(10,0);tick(20);assert(c.position>0&&c.position<.05);shelfSettled(0)
wheel(0,210);shelfSettled(1);wheel(0,2000);shelfSettled(2)
wheel(0,180);shelfSettled(2);wheel(-2400,0);shelfSettled(0)
c.rolls=[0];wheel(470,0);shelfSettled(0)
c.rolls=[0,1,2,3,4,5,6];wheel(-312,0);tick(80);assert(c.position<0&&c.index===6);shelfSettled(6)
wheel(280,0);tick(75);assert(c.position>6.5&&c.index===0);shelfSettled(0)
for(let i=0;i<50;i++)wheel(60,0,10)
shelfSettled(3)
wheel(0,-210);tick(65);assert(c.index===2);c.step(-1);wheel(0,-75,10);shelfSettled(1)
c.step(1);c.step(1);shelfSettled(3)
wheel(120,0);tick(160);const moving=c.position;wheel(-70,0);tick(10);assert(Math.abs(c.position-moving)<.1);shelfSettled(3)
wheel(-180,0);tick(90);c.resetWheel();shelfSettled(2)
c.mode='grid';wheel(0,1000,500);shelfSettled(2)
c.mode='strip'
wheel(0,27);tick(20);assert(c.framePos>0&&c.framePos<.1);settled(0)
for(let i=0;i<56;i++)wheel(15,1,10)
assert(c.framePos>2.36&&c.framePos<2.625);settled(3)
wheel(0,-251);settled(2)
wheel(0,120);tick(160);let pre=c.framePos;wheel(0,128);tick(10);assert(Math.abs(c.framePos-pre)<.13);settled(3)
wheel(0,-3000);settled(0);wheel(0,-50);settled(0);wheel(0,4500);settled(11)
wheel(-3,0,100,1);settled(10);wheel(0,-1,200,2);settled(9)
wheel(-240,0);tick(50);let before=c.frame;c.step(1);settled(before+1)
c.step(-1);c.step(-1);c.step(-1);settled(before-2)
isFull=true;const base=c.frame;wheel(520,0);tick(60);assert(slides.size>=1&&slides.size<=2);assert.equal(loads.length,0);settled(base+2);assert.deepEqual(loads,[base+2])
wheel(0,-90);settled(base+2);assert.equal(loads.length,1)
wheel(0,-640);tick(80);c.step(-1);settled(base-1);assert.equal(loads.at(-1),base-1)
wheel(0,210);tick(20);c.clearGlide();assert.equal(slides.size,0);assert.equal(raf.size,0)
isFull=false;c.reduce.matches=true;c.frame=c.framePos=0;wheel(0,210,300);settled(1)
assert(samples.every(n=>n>=0&&n<=11))
console.log('PASS: '+samples.length+' animation samples, nearest frame, resumed snap, fractional deltas, both scroll axes, wheel units, endpoints, reduced motion, keyboard/button interruption, full-photo slides, cleanup, shelf behavior, bundle and controls.')

assert.equal(ids.length,new Set(ids).size)
