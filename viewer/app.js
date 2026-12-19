'use strict';
const $ = id => document.getElementById(id);
const canvas = document.querySelector('canvas'), ctx = canvas.getContext('2d');
const {atlas, sheets, counters, colors} = archive;
const pieces = new Map(counters.counters.map(c => [c.id, c]));
const hexes = new Map(), names = new Map(), positions = new Map();
const X = 188, Y = 162, span = X*33;
const screen = {x:0, y:0, scale:.4, w:0, h:0};
const state = {mode:'scan', hex:null, selected:null, face:'front', placedOnly:false};
const panels = sheets.panels.map((sheet,i) => {
  const [[a,b],[c,d],[e,f]] = sheet.transform;
  const world = new DOMMatrix([a/X,b/X,c/Y,d/Y,e,f]).inverse();
  world.e += i*span;
  return {...sheet, world, left:i ? i*span : -220, right:i===4 ? i*span+sheet.width : (i+1)*span};
});
for (const h of atlas.hexes) {
  h.x = (h.q+h.r/2)*X;
  h.y = h.r*Y;
  for (const s of h.scans) {
    hexes.set(s.id,h);
    const p = panels[s.panel.charCodeAt(0)-65];
    const point = p.world.transformPoint({x:s.x,y:s.y});
    h.sx = point.x;
    h.sy = point.y;
  }
  if (h.name) {
    names.set(h.name.toLowerCase(),names.get(h.name.toLowerCase()) || h);
    $('places').append(new Option(h.name+' · '+h.id,h.id));
  }
}
function button(text, action, title) {
  const el = document.createElement('button');
  el.textContent = text;
  el.onclick = action;
  if (title) el.title = el.ariaLabel = title;
  return el;
}
let noticeTimeout;
function notify(message) {
  $('notice').textContent = message;
  $('notice').hidden = false;
  clearTimeout(noticeTimeout);
  noticeTimeout = setTimeout(()=>$('notice').hidden=true,3500);
}
function xy(h) {return state.mode==='scan' ? [h.sx,h.sy] : [h.x,h.y];}
function go(x,y,scale) {
  screen.x = Math.max(-220,Math.min(31500,x));
  screen.y = Math.max(-10200,Math.min(480,y));
  screen.scale = Math.max(.006,Math.min(2.5,scale));
  redraw();
}
function focusHex(h) {go(...xy(h),Math.max(screen.scale,.42));}
function fit() {go(15500,-4800,Math.min((screen.w-30)/31700,(screen.h-120)/10650));}
function zoom(factor,u=screen.w/2,v=screen.h/2) {
  const next = Math.max(.006, Math.min(2.5,screen.scale*factor));
  const offset = 1/screen.scale - 1/next;
  go(screen.x+(u-screen.w/2)*offset, screen.y+(v-screen.h/2)*offset, next);
}
function resize() {
  const ratio = devicePixelRatio || 1;
  screen.w = canvas.clientWidth;
  screen.h = canvas.clientHeight;
  canvas.width = Math.round(screen.w*ratio);
  canvas.height = Math.round(screen.h*ratio);
  redraw();
}
const images = new Map();
function bitmap(url) {
  let im = images.get(url);
  if (im) images.delete(url);
  else {
    im = new Image();
    im.onload = redraw;
    im.onerror = () => notify('Missing image · '+url);
    im.src = url;
  }
  images.set(url,im);
  if (images.size>90) images.delete(images.keys().next().value);
  return im.complete && im.naturalWidth ? im : null;
}
function drawScan(left,top,right,bottom) {
  for (const p of panels) {
    if (p.left>right || p.right<left) continue;
    ctx.save();
    ctx.beginPath();
    ctx.rect(p.left,-10500,p.right-p.left,11200);
    ctx.clip();
    const m=p.world;
    ctx.transform(m.a,m.b,m.c,m.d,m.e,m.f);
    const preview=bitmap('assets/tiles/'+p.panel+'.webp');
    if (preview) ctx.drawImage(preview,0,0,p.width,p.height);
    if (screen.scale>.18) {
      const step=sheets.tile;
      for (let x=0;x<p.width;x+=step) {
        if (x+m.e>right+60 || x+m.e+step<left-60) continue;
        for (let y=0;y<p.height;y+=step) {
          if (y+m.f>bottom+60 || y+m.f+step<top-60) continue;
          const tile=bitmap('assets/tiles/'+p.panel+'-'+x/step+'-'+y/step+'.webp');
          if (tile) ctx.drawImage(tile,x,y);
        }
      }
    }
    ctx.restore();
  }
}
const polygon=new Path2D('M 0 -108 L 94 -54 94 54 0 108 -94 54 -94 -54 Z');
function outline(h,color,width) {
  ctx.save();
  ctx.translate(...xy(h));
  ctx.lineWidth=width/screen.scale;
  ctx.strokeStyle=color;
  ctx.stroke(polygon);
  ctx.restore();
}
function drawVector(left,top,right,bottom) {
  const lines=screen.scale>.045, labels=screen.scale>.18;
  ctx.textAlign='center';
  ctx.lineWidth=1/screen.scale;
  ctx.strokeStyle='#695b464f';
  for (const h of atlas.hexes) {
    if (h.x<left-100 || h.x>right+100 || h.y<top-110 || h.y>bottom+110) continue;
    ctx.save();
    ctx.translate(h.x,h.y);
    ctx.fillStyle=colors[h.terrain];
    ctx.fill(polygon);
    if (lines) ctx.stroke(polygon);
    if (labels || (h.name && screen.scale>.085)) {
      ctx.fillStyle='#233834';
      if (labels) {
        ctx.font='24px system-ui';
        ctx.fillText(h.id,0,-35);
      }
      if (h.name) {
        ctx.font='bold 28px Georgia';
        ctx.fillText(h.name,0,7,168);
      }
      if (screen.scale>.34) {
        ctx.font='20px system-ui';
        ctx.fillText(h.terrain.replaceAll('_',' '),0,44,164);
      }
    }
    ctx.restore();
  }
}
let pending=false;
function redraw() {
  if (!pending) requestAnimationFrame(paint);
  pending=true;
}
function paint() {
  pending=false;
  const {x,y,scale,w,h}=screen, factor=devicePixelRatio || 1;
  ctx.setTransform(factor,0,0,factor,0,0);
  ctx.clearRect(0,0,w,h);
  ctx.translate(w/2,h/2);
  ctx.scale(scale,scale);
  ctx.translate(-x,-y);
  const bounds=[x-w/2/scale,y-h/2/scale,x+w/2/scale,y+h/2/scale];
  if (state.mode==='scan') drawScan(...bounds);
  else drawVector(...bounds);
  const stacks=new Map();
  for (const [id,pos] of positions) {
    const tile=hexes.get(pos.hex_id);
    if (!stacks.has(tile)) stacks.set(tile,[]);
    stacks.get(tile).push(pieces.get(id)[pos.face]);
  }
  for (const [tile,stack] of stacks) {
    const [u,v]=xy(tile);
    if (u<bounds[0]-100 || u>bounds[2]+100 || v<bounds[1]-110 || v>bounds[3]+110) continue;
    const face=stack.at(-1), image=bitmap(face.atlas);
    if (image) ctx.drawImage(image,face.x,face.y,counters.tile,counters.tile,u-60,v-60,120,120);
    if (stack.length>1) {
      ctx.fillStyle='#143638';
      ctx.fillRect(u+23,v+24,50,40);
      ctx.fillStyle='white';
      ctx.font='bold 26px system-ui';
      ctx.textAlign='center';
      ctx.fillText(stack.length,u+48,v+53);
    }
  }
  if (state.hex) {
    outline(state.hex,'#fff9e9',5);
    outline(state.hex,'#bb4120',3);
  }
  const i=Math.max(0,Math.min(4,Math.floor(x/span)));
  $('status').textContent='Sheet '+panels[i].panel+'  ·  '+Math.round(scale*100)+'%  ·  '+(state.mode==='scan'?'Source scan':'Estimated terrain');
  [...$('sheets').children].forEach((b,n)=>b.classList.toggle('active',n===i));
}
function selectHex(h,center=false) {
  state.hex=h;
  const pretty=h.terrain.replaceAll('_',' ');
  $('details').innerHTML='<h2>'+h.id+(h.name?' · '+h.name:'')+'</h2>'+
    '<p><b>'+pretty[0].toUpperCase()+pretty.slice(1)+'</b> · '+(h.terrain_method==='visual'?'Visual reading':'Inferred terrain')+'</p>'+
    '<p>'+h.scans.map(s=>'<a href="source/CampaignNorthAfrica.pdf#page='+(188+s.panel.charCodeAt(0)-65)+'" target="_blank" rel="noopener">'+s.id+' · p'+(188+s.panel.charCodeAt(0)-65)+'</a>').join(' / ')+
    (h.synthetic_id?' · Local Malta ID':' · Grid-derived ID')+'</p>';
  if (new Set(h.scans.map(s=>s.terrain)).size>1) {
    const note=document.createElement('p');
    note.textContent='Scan readings differ · '+h.scans.map(s=>s.id+' '+s.terrain.replaceAll('_',' ')).join(' / ');
    $('details').append(note);
  }
  $('neighbors').replaceChildren(...['NW','NE','E','W','SW','SE'].map(dir=>{
    const id=h.neighbors[dir];
    const b=button(dir+' '+(id || '—'),()=>selectHex(hexes.get(id),true));
    b.disabled=!id;
    return b;
  }));
  if (center) focusHex(h);
  renderStack();
  inspector();
  redraw();
}
$('lookup').onsubmit=event=>{
  event.preventDefault();
  const q=$('query').value.toLowerCase().trim();
  const h=hexes.get(q.toUpperCase()) || names.get(q) || (q && [...names].find(([n])=>n.startsWith(q))?.[1]);
  if (h) selectHex(h,true);
  else notify('No matching place or mapped hex');
};
for (let i=0;i<5;i++) {
  $('sheets').append(button(panels[i].panel,()=>go((i+.5)*span,-4550, Math.min(screen.w/6700,screen.h/7400)),'Go to sheet '+panels[i].panel));
}
$('sheets').append(button('Malta',()=>selectHex(hexes.get('M0403'),true)));
for (const mode of ['scan','vector']) $(mode).onclick=()=>{
  state.mode=mode;
  $('scan').classList.toggle('active',mode==='scan');
  $('vector').classList.toggle('active',mode==='vector');
  redraw();
};
$('center').onclick=()=>focusHex(state.hex);
$('fit').onclick=fit;
$('plus').onclick=()=>zoom(1.5);
$('minus').onclick=()=>zoom(1/1.5);
canvas.onwheel=e=>{
  e.preventDefault();
  zoom(Math.exp(-Math.sign(e.deltaY)*.18),e.offsetX,e.offsetY);
};
canvas.onkeydown=e=>{
  const step=80/screen.scale;
  const key=e.key;
  if (key==='+' || key==='=') zoom(1.5);
  else if (key==='-') zoom(1/1.5);
  else if (key.startsWith('Arrow')) go(screen.x+step*((key==='ArrowRight')-(key==='ArrowLeft')),screen.y+step*((key==='ArrowDown')-(key==='ArrowUp')),screen.scale);
  else return;
  e.preventDefault();
};
let drag=null;
canvas.onpointerdown=e=>{
  if (drag || e.button!==0) return;
  canvas.setPointerCapture(e.pointerId);
  drag={id:e.pointerId,u:e.offsetX,v:e.offsetY,x:screen.x,y:screen.y};
};
canvas.onpointermove=e=>{
  if (drag?.id!==e.pointerId) return;
  go(drag.x-(e.offsetX-drag.u)/screen.scale,drag.y-(e.offsetY-drag.v)/screen.scale,screen.scale);
};
canvas.onpointercancel=()=>drag=null;
canvas.onpointerup=e=>{
  if (drag?.id!==e.pointerId) return;
  const click=Math.hypot(e.offsetX-drag.u,e.offsetY-drag.v)<5;
  drag=null;
  if (!click) return;
  const u=screen.x+(e.offsetX-screen.w/2)/screen.scale;
  const v=screen.y+(e.offsetY-screen.h/2)/screen.scale;
  let found,dist=Infinity;
  for (const h of atlas.hexes) {
    const [x,y]=xy(h),dx=Math.abs(x-u),dy=Math.abs(y-v);
    if (dx<=94 && dy<=108-dx*54/94 && dx*dx+dy*dy<dist) {
      found=h;
      dist=dx*dx+dy*dy;
    }
  }
  if (found) selectHex(found);
};

function sprite(face) {
  const el=document.createElement('span');
  el.style.backgroundImage='url("'+face.atlas+'")';
  el.style.backgroundSize=counters.columns*100+'% '+counters.rows*100+'%';
  el.style.backgroundPosition=100*face.x/counters.tile/(counters.columns-1)+'% '+100*face.y/counters.tile/(counters.rows-1)+'%';
  return el;
}
function choose(c) {
  state.selected=c;
  state.face=positions.get(c.id)?.face || 'front';
  document.querySelectorAll('.piece').forEach(b=>b.classList.toggle('chosen',b.dataset.id===c.id));
  inspector();
  if (matchMedia('(max-width:800px)').matches) $('inspector').scrollIntoView({block:'nearest'});
}
function piece(c,stack=false) {
  const pos=positions.get(c.id);
  const b=button('',()=>choose(c),[c.id,c.label,c.side,c.faction,c.kind,pos?.hex_id].filter(Boolean).join(' · '));
  b.className='piece'+(pos?' used':'')+(state.selected===c?' chosen':'');
  b.dataset.id=c.id;
  b.append(sprite(c[pos?.face || 'front']));
  if (!stack) b.append(c.label || c.id);
  return b;
}
function renderStack() {
  $('stack').replaceChildren(...[...positions].filter(([,pos])=>pos.hex_id===state.hex.id).map(([id])=>piece(pieces.get(id),true)));
}
function inspector() {
  const c=state.selected, box=$('inspector');
  box.hidden=!c;
  if (!c) return;
  const pos=positions.get(c.id), face=c[state.face];
  const row=document.createElement('div'), description=document.createElement('div');
  row.className='row';
  const title=document.createElement('strong');
  title.textContent=(state.face==='back'?face.label:c.label) || c.kind;
  const detail=document.createElement('p');
  detail.textContent=[c.id,c.faction,c.kind,'p'+face.page].filter(Boolean).join(' · ');
  description.append(title,detail);
  row.append(sprite(face),description);
  const actions=document.createElement('div');
  actions.className='actions';
  const place=button((pos?.hex_id===state.hex.id?'Update':pos?'Move to':'Place on')+' '+state.hex.id,()=>{
    positions.set(c.id,{hex_id:state.hex.id,face:state.face});
    refresh();
  });
  place.className='primary';
  place.disabled=pos?.hex_id===state.hex.id && pos.face===state.face;
  actions.append(place);
  if (c.back) actions.append(button('Flip',()=>{
    state.face=state.face==='front'?'back':'front';
    inspector();
  },'Preview reverse face, then place or update to apply'));
  if (pos) {
    actions.append(button(pos.hex_id,()=>selectHex(hexes.get(pos.hex_id),true),'Locate '+c.id),
      button('Remove',()=>{positions.delete(c.id);refresh();}));
  }
  actions.append(button('×',()=>{state.selected=null;refresh();},'Close counter details'));
  box.replaceChildren(row,actions);
}
let matches=[],shown=0;
function more() {
  const next=matches.slice(shown,shown+80);
  $('counters').append(...next.map(c=>piece(c)));
  shown+=next.length;
}
function library() {
  const q=$('filter').value.trim().toLowerCase(), side=$('side').value;
  matches=counters.counters.filter(c=>(!state.placedOnly || positions.has(c.id)) &&
    (!side || c.side===side) && [c.id,c.label,c.faction,c.kind,c.side,c.back?.label].join(' ').toLowerCase().includes(q));
  $('results').textContent=matches.length.toLocaleString('en-US')+' matching · '+counters.counters.length.toLocaleString('en-US')+' total';
  $('counters').replaceChildren();
  $('counters').scrollTop=0;
  shown=0;
  more();
}
function refresh() {
  const top=$('counters').scrollTop, count=shown;
  library();
  while (shown<count && shown<matches.length) more();
  $('counters').scrollTop=top;
  $('placed').textContent='On map · '+positions.size;
  renderStack();
  inspector();
  redraw();
}
for (const side of new Set(counters.counters.map(c=>c.side))) $('side').append(new Option(side,side));
$('filter').oninput=$('side').onchange=library;
$('counters').onscroll=()=>{
  const el=$('counters');
  if (el.scrollTop+el.clientHeight>el.scrollHeight-160 && shown<matches.length) more();
};
$('placed').onclick=()=>{
  state.placedOnly=!state.placedOnly;
  $('placed').classList.toggle('active',state.placedOnly);
  library();
};
function positionData() {
  return {schema:'campaign-position-v1',placements:[...positions].map(([counter_id,p])=>({counter_id,...p}))};
}
function readPosition(data) {
  if (data?.schema!=='campaign-position-v1' || !Array.isArray(data.placements)) throw Error('Expected a campaign-position-v1 file');
  const next=new Map();
  for (const p of data.placements) {
    const c=pieces.get(p?.counter_id), h=hexes.get(p?.hex_id);
    if (!c || !h || !['front','back'].includes(p.face) || !c[p.face]) throw Error('Unknown counter, hex, or face');
    if (next.has(c.id)) throw Error('Duplicate counter '+c.id);
    next.set(c.id,{hex_id:h.id, face:p.face});
  }
  return next;
}
$('save').onclick=()=>{
  const file=new Blob([JSON.stringify(positionData(),null,2)+'\n'],{type:'application/json'});
  const a=document.createElement('a');
  a.href=URL.createObjectURL(file);
  a.download='campaign-position.json';
  a.click();
  setTimeout(()=>URL.revokeObjectURL(a.href),2000);
};
$('open').onclick=()=>$('file').click();
$('file').onchange=async()=>{
  const file=$('file').files[0];
  if (!file) return;
  try {
    const next=readPosition(JSON.parse(await file.text()));
    if (positions.size && !confirm('Replace the current position with the imported position?')) return;
    positions.clear();
    for (const [k,v] of next) positions.set(k,v);
    state.selected=null;
    refresh();
    if (next.size) selectHex(hexes.get(next.values().next().value.hex_id),true);
    notify('Loaded '+next.size+' counters');
  } catch (error) {notify('Import failed · '+error.message);}
  finally {$('file').value='';}
};
new ResizeObserver(resize).observe(canvas);
resize();
selectHex(hexes.get('E3613'),true);
library();
