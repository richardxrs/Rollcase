'use strict';
const stockNames=[
 ...films.map(row=>row[0]),'Kodak Portra 160','Kodak Portra 800',
 'Kodak ColorPlus 200','Kodak UltraMax 400','Kodak Pro Image 100','Kodak Ektachrome E100',
 'Kodak Tri-X 400','Kodak T-Max 100','Kodak T-Max 400','Kodak T-Max 3200',
 'Fujifilm C200','Fujifilm Superia X-TRA 400','Fujifilm Provia 100F','Fujifilm Velvia 50','Fujifilm Velvia 100',
 'Fujifilm Neopan Acros II 100','Ilford FP4 Plus 125','Ilford Pan F Plus 50','Ilford XP2 Super 400',
 'Ilford Delta 100','Ilford Delta 400','Ilford Delta 3200','CineStill 50D','CineStill 400D'
].sort(collator.compare);
for(const stock of stockNames)$('stocks').append(new Option(stock,stock));
const fields={title:'rollName',stock:'stock',camera:'camera',lens:'lens',location:'location',date:'date',development:'development',notes:'notes'};
const available=()=>[...(showSamples?samples:[]),...imported];
const filtered=()=>Object.values(filters).some(Boolean);
function report(err){notify(err.message||String(err))}
function sound(event,duration=0){
 if(settings.sound!=='0'||event==='stop')native('sound',{event,duration}).catch(()=>{})
}
function appearance(dark){
 document.documentElement.toggleAttribute('data-dark',dark);
 $('theme').querySelector('use').setAttribute('href',dark?'#sunIcon':'#moonIcon');
 $('theme').setAttribute('aria-pressed',dark);
 $('dark').checked=dark;native('appearance',{dark}).catch(report)
}
$('theme').onclick=()=>{
 const dark=settings.dark!=='1';pref('dark',dark?'1':'0');appearance(dark)
};
$('dark').onchange=()=>$('theme').click();
$('sounds').onchange=e=>{pref('sound',e.target.checked?'1':'0');sound(e.target.checked?'tick':'stop')};
$('folder').onclick=()=>native('folder').catch(report);
$('help').onclick=()=>{
 finishGlide();$('showSamples').checked=showSamples;
 $('showSamples').disabled=isStrip()&&!!current()?.demo;
 $('showSamples').title=$('showSamples').disabled?'Close this sample roll first':'';
 $('settings').showModal()
};
$('showSamples').onchange=e=>{
 const id=current()?.id;showSamples=e.target.checked;pref('demo',showSamples?'1':'0');
 if(isStrip()){libraryChanged=true;return}
 refreshLibrary(id)
};
all('.close').forEach(b=>b.onclick=()=>{if(!busy)b.closest('dialog').close()});
all('dialog').forEach(dlg=>dlg.addEventListener('click',e=>{
 if(e.target!==dlg||busy)return;
 const r=dlg.getBoundingClientRect();
 if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)dlg.close()
}));
const starKey=(r,i)=>r.id+':'+i;
const starred=(r,i)=>stars.has(starKey(r,i));
let starBusy=false;
function refreshStar(){
 const on=isStrip()&&starred(current(),frame);
 for(const b of [$('star'),$('viewerStar')]){
  b.setAttribute('aria-pressed',on);b.title=on?'Remove favorite  F':'Favorite frame  F';
  b.setAttribute('aria-label',b.title)
 }
}
async function toggleStar(){
 if(!isStrip()||starBusy||rewinding)return;
 finishGlide();starBusy=true;
 const r=current(),i=frame,on=!starred(r,i);
 try{
  await native('star',{id:r.id,frame:i,on});
  if(on)stars.add(starKey(r,i));else stars.delete(starKey(r,i));
  if(current()===r)ui.film.children[i]?.classList.toggle('marked',on);
  refreshStar()
 }catch(e){report(e)}finally{starBusy=false}
}
$('star').onclick=$('viewerStar').onclick=toggleStar;

const selectors={stock:'byStock',camera:'byCamera',location:'byLocation'};
function matchesRoll(roll,test){
 for(const key of Object.keys(selectors))if(test[key]&&roll[key]!==test[key])return false;
 const terms=(test.query||'').trim().toLowerCase().split(/\s+/);
 const hay=Object.keys(fields).map(k=>roll[k]||'').join(' ').toLowerCase();
 return terms.every(t=>hay.includes(t))
}
function readFilters(){
 const result={query:$('query').value.trim()};
 for(const [key,id] of Object.entries(selectors))result[key]=$(id).value;
 return result
}
function countResults(){
 const query=readFilters(),n=available().filter(r=>matchesRoll(r,query)).length;
 $('apply').textContent='Show '+n+(n===1?' roll':' rolls')
}
$('filter').onclick=()=>{
 finishGlide();
 for(const [key,id] of Object.entries(selectors)){
  const values=[...new Set(available().map(r=>r[key]).filter(Boolean))].sort(collator.compare);
  $(id).replaceChildren(new Option('All',''),...values.map(x=>new Option(x,x)));
  $(id).value=filters[key]||''
 }
 $('query').value=filters.query||'';countResults();$('filters').showModal();$('query').focus()
};
$('queryForm').oninput=countResults;
function clearFilters(){filters={};$('filters').close();refreshLibrary(current()?.id)}
$('clearFilters').onclick=clearFilters;
$('queryForm').onsubmit=e=>{e.preventDefault();filters=readFilters();$('filters').close();refreshLibrary(current()?.id)};

let editing=null,previewTimer,confirming=false,libraryChanged=false;
function renderPreview(){
 const text=$('stock').value.trim()||'Kodak Gold 200';
 $('previewStock').src=paintRoll(text);$('previewStock').alt=text
}
$('browseStocks').onclick=()=>{
 const grid=$('stockGrid');
 if(!grid.children.length){
  for(const name of stockNames){
   const button=el('button','stockChoice'),img=el('img');img.alt='';img.draggable=false;
   button.append(img,el('span','',name));
   button.onclick=()=>{
    $('stock').value=name;$('stockChooser').close();checkImport();renderPreview()
   };
   grid.append(button)
  }
 }
 const chosen=$('stock').value.toLowerCase(),buttons=[...grid.children];
 buttons.forEach((b,i)=>b.setAttribute('aria-pressed',stockNames[i].toLowerCase()===chosen));
 $('stockChooser').showModal();$('stockChooser').scrollTop=0;
 const pending=buttons.filter(b=>!b.firstChild.getAttribute('src'));
 function draw(){
   if(!$('stockChooser').open||!pending.length)return;
   const b=pending.shift();b.firstChild.src=paintRoll(b.lastElementChild.textContent);
   if(pending.length)requestAnimationFrame(draw)
 }
 requestAnimationFrame(draw)
};
$('stock').oninput=()=>{checkImport();clearTimeout(previewTimer);previewTimer=setTimeout(renderPreview,130)};
function form(row){
 finishGlide();editing=row;confirming=false;
 $('newRoll').reset();clearPreviews();selectedFiles=[];error.textContent='';
 const demo=!!row?.demo;
 for(const [k,id] of Object.entries(fields)){
  $(id).value=row?.[k]||'';$(id).disabled=demo
 }
 $('browseStocks').disabled=demo;$('browseStocks').lastElementChild.hidden=demo;
 $('extra').open=!!row?.notes||!!row?.development;
 $('formTitle').textContent=demo?'Sample roll':row?'Roll details':'Import roll';
 $('drop').hidden=!!row;$('removeRoll').hidden=!row||demo;$('removeRoll').textContent='Remove from library';
 $('importNote').textContent=demo?'These sample details are illustrative. Import a roll to add your own scans and notes.':
   row?row.photos.length+' scans · 135 film':'Rollcase saves a full copy of each scan on this Mac.';
 $('choose').querySelector('strong').textContent='Select photos or drop them here';
 $('saveRoll').hidden=demo;$('saveRoll').textContent=row?'Save changes':'Import roll';
 renderPreview();checkImport();$('importer').showModal();$('importer').scrollTop=0;
 if(!demo)$(row?'rollName':'stock').focus()
}
$('import').onclick=()=>form(null);
$('details').onclick=()=>form(current());
function chunk64(blob){
 return new Promise((resolve,reject)=>{
  const reader=new FileReader();
  reader.onload=()=>resolve(reader.result.split(',')[1]);
  reader.onerror=()=>reject(reader.error);reader.readAsDataURL(blob)
 })
}
async function importRoll(data,files){
 await native('begin');
 try{
  let n=0;
  for(const file of files){
   $('saveRoll').textContent='Saving scan '+(++n)+' of '+files.length+'…';
   const size=1024*1024;
   for(let pos=0;pos<file.size;pos+=size)await native('chunk',{data:await chunk64(file.slice(pos,pos+size))});
   await native('finish',{name:file.name})
  }
  return await native('commit',{fields:data})
 }catch(e){await native('abort').catch(()=>{});throw e}
}
function lockForm(on){
 busy=on;$('newRoll').querySelectorAll('input,textarea,button').forEach(b=>b.disabled=on);checkImport()
}
$('newRoll').onsubmit=async e=>{
 e.preventDefault();
 if(busy||editing?.demo||$('saveRoll').disabled)return;
 const data=Object.fromEntries(Object.entries(fields).map(([key,id])=>[key,$(id).value.trim()]));
 const canonical=stockNames.find(n=>n.toLowerCase()===data.stock.toLowerCase());if(canonical)data.stock=canonical;
 lockForm(true);error.textContent='';
 try{
  if(editing){
   await native('edit',{id:editing.id,fields:data});Object.assign(editing,data);
   ui.rail.children[index].firstChild.src=paintRoll(data.stock);
   libraryChanged=true;makeFilm();updateInfo();measure()
  }else{
   const row=await importRoll(data,selectedFiles);
   imported.push(row);filters={};pref('latest',row.id);
   mode='shelf';refreshLibrary(row.id)
  }
  $('importer').close();keyboardFocus=false
 }catch(e){error.textContent=e.message||String(e);$('saveRoll').textContent=editing?'Save changes':'Import roll'}
 finally{lockForm(false)}
};
$('removeRoll').onclick=async()=>{
 if(!editing||editing.demo||busy)return;
 if(!confirming){
  confirming=true;$('removeRoll').textContent='Confirm removal';
  $('importNote').textContent='Scans will move to Recently Removed in the Rollcase folder. The files you imported from will stay where they are.';return
 }
 lockForm(true);
 try{
  const id=editing.id;await native('remove',{id});
  imported=imported.filter(r=>r.id!==id);
  for(const key of stars)if(key.startsWith(id+':'))stars.delete(key);
  libraryChanged=true;$('importer').close();goBack()
 }catch(e){error.textContent=e.message||String(e)}
 finally{lockForm(false)}
};

let returnToSheet=false;
function contact(favorites=false){
 finishGlide();
 const entries=[];
 for(const r of favorites?rolls:[current()])r.photos.forEach((photo,i)=>{
  if(!favorites||starred(r,i))entries.push({r,i,photo})
 });
 const r=current();cancelAnimationFrame(moveID);if(isStrip()){framePos=frame;layout()}
 $('sheetTitle').textContent=favorites?'Favorite frames':r.title||r.stock;
 $('sheetMeta').textContent=[favorites?(filtered()?'Filtered rolls':'All visible rolls'):[r.title?r.stock:'',r.camera,r.location,shortDate(r.date)].filter(Boolean).join(' · '),entries.length+(entries.length===1?' frame':' frames')].filter(Boolean).join(' · ');
 $('export').hidden=favorites;$('sheetError').textContent='';$('sheetBody').replaceChildren();
 if(!entries.length)$('sheetBody').append(el('p','muted','Press F on a frame to save it here.'));
 for(const {r,i,photo} of entries){
  const b=el('button','cell'),image=picture(photo.src,r.stock+' · '+pad(i+1));
  const line=el('span','',pad(i+1)+(favorites?'  '+(r.title||r.stock):''));
  if(starred(r,i))line.append(el('b','',' ♥'));
  if(!favorites&&i===frame)b.classList.add('chosen');
  b.append(image,line);
  b.onclick=()=>{
   $('contact').close();
   if(favorites){index=position=target=rolls.indexOf(r);openRoll(mode==='grid',true)}
   framePos=frame=i;updateInfo();layout();returnToSheet=!favorites;
   showPhoto(true,ui.film.children[i])
  };
  $('sheetBody').append(b)
 }
 $('contact').showModal();$('contact').scrollTop=0
}
$('sheet').onclick=()=>contact(false);$('favorites').onclick=()=>contact(true);
async function sheetJPEG(r){
 const cols=6,rows=Math.ceil(r.photos.length/cols);
 const w=Math.min(460,Math.floor(11000/rows)),h=Math.round(w*.72),margin=80;
 const canvas=el('canvas');canvas.width=cols*w+2*margin;canvas.height=rows*h+310;
 const ctx=canvas.getContext('2d');
 ctx.fillStyle='#181716';ctx.fillRect(0,0,canvas.width,canvas.height);
 ctx.fillStyle='#f4f2ec';ctx.font='600 64px Helvetica Neue';ctx.fillText(r.title||r.stock,margin,108,canvas.width-2*margin);
 ctx.font='32px Menlo';ctx.fillStyle='#e1b87e';
 const desc=[r.title?r.stock:'',r.camera,r.lens,r.location,r.date,r.development].filter(Boolean);
 ctx.fillText(desc.join('  /  '),margin,169,canvas.width-2*margin);
 for(const [i,p] of r.photos.entries()){
  const url=new URL(p.src,document.baseURI).href;
  const photo=picture('data:image/jpeg;base64,'+await native('preview',{src:url}));await photo.decode();
  const x=margin+i%cols*w,y=215+Math.floor(i/cols)*h;
  const scale=Math.min((w-22)/photo.naturalWidth,(h-54)/photo.naturalHeight);
  const dw=scale*photo.naturalWidth,dh=scale*photo.naturalHeight;
  ctx.drawImage(photo,x+(w-dw)/2,y+(h-48-dh)/2,dw,dh);
  ctx.fillStyle=starred(r,i)?'#ff6e42':'#e1b87e';ctx.font='24px Menlo';
  ctx.fillText(pad(i+1)+(starred(r,i)?' ♥':''),x+10,y+h-15)
 }
 ctx.fillStyle='#e1b87e';ctx.font='24px Menlo';ctx.fillText('ROLLCASE    /    135    /    '+r.photos.length+' FRAMES',margin,canvas.height-34);
 const jpeg=canvas.toDataURL('image/jpeg',.94).split(',')[1];
 if(!jpeg)throw Error('Could not render this sheet.');
 return jpeg
}
$('export').onclick=async()=>{
 const btn=$('export');btn.disabled=true;btn.textContent='Preparing…';
 try{
  const jpeg=await sheetJPEG(current());if($('contact').open)await native('saveSheet',{jpeg})
 }catch(e){$('sheetError').textContent=e.message||String(e)}
 finally{btn.disabled=false;btn.textContent='Save JPEG'}
};
window.command=id=>{
 if(document.querySelector('dialog[open]')||rewinding||viewing())return;
 if((id==='sheet'&&!isStrip())||(isStrip()&&['filter','favorites','import'].includes(id)))return;
 $(id)?.click()
};
async function init(){
 try{
  const snapshot=await native('load');
  imported=snapshot.rolls;settings=snapshot.preferences;stars=new Set(snapshot.stars);
  showSamples=settings.demo!=='0';$('sounds').checked=settings.sound!=='0';
  appearance(settings.dark==='1');
  refreshLibrary(settings.latest||samples[3].id);document.body.dataset.ready='true'
 }catch(e){
  $('import').disabled=true;
  const msg=el('div','empty');msg.append(el('h2','','Could not open your library'),el('p','',e.message||String(e)));
  ui.grid.replaceChildren(msg);ui.grid.hidden=false;ui.stage.hidden=ui.info.hidden=ui.ticks.hidden=true
 }
}
init();
