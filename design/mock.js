"use strict";
const $=(s,e=document)=>e.querySelector(s),$$=(s,e=document)=>[...e.querySelectorAll(s)];
const W=387,H=852,scr=$("#screen"),clamp=(v,a,b)=>Math.min(b,Math.max(a,v));
const now=new Date(),ln=p=>`<svg class="ln" viewBox="0 0 24 24">${p}</svg>`;

/* ---------- apps ---------- */
const D=d=>`<path d="${d}"/>`,F=d=>`<path d="${d}" fill="#fff" stroke="none"/>`;
const A={
 phone:["Phone","#1d9d5f",F("M6.2 2.5l3 .2 1.7 4.5-2.2 2.1c1.1 2.6 3 4.6 5.8 5.9l2.2-2.2 4.6 1.7.2 3.1c-.3 2.3-2.2 3.7-4.5 3.5C9.6 20.6 3.5 14.4 2.7 7 2.5 4.7 4 2.8 6.2 2.5z")],
 messaging:["Messages","#0c8a99",F("M12 3C6.5 3 2 6.6 2 11.2c0 2.6 1.4 4.9 3.7 6.4L5 21.5l4.6-2.3c.8.1 1.6.2 2.4.2 5.5 0 10-3.6 10-8.2S17.5 3 12 3z")+'<g fill="#0c8a99" stroke="none"><circle cx="7.6" cy="11.3" r="1.4"/><circle cx="12" cy="11.3" r="1.4"/><circle cx="16.4" cy="11.3" r="1.4"/></g>'],
 browser:["Browser","#2b66d9",'<circle cx="12" cy="12" r="9.5"/><ellipse cx="12" cy="12" rx="4.2" ry="9.5"/>'+D("M3 9h18M3 15h18")],
 camera:["Camera","#3c434d",F("M8.5 4.5h7L17 7h3.5A1.5 1.5 0 0 1 22 8.5v10a1.5 1.5 0 0 1-1.5 1.5h-17A1.5 1.5 0 0 1 2 18.5v-10A1.5 1.5 0 0 1 3.5 7H7z")+'<circle cx="12" cy="13.2" r="3.7" stroke="#3c434d"/>'],
 people:["People","#c23a55",'<g fill="#fff" stroke="none"><circle cx="12" cy="8" r="4.6"/><path d="M3 21c0-4.7 4-7 9-7s9 2.3 9 7z"/></g>'],
 store:["Store","#6b4bcc",F("M4.5 8h15l1 13h-17z")+D("M8 10V7a4 4 0 0 1 8 0v3")],
 gallery:["Gallery","#dd6b20",'<rect x="2.5" y="4" width="19" height="16" rx="2.5"/><circle cx="8" cy="9.2" r="1.7"/>'+D("M3 17.5l5.5-4.5 3.5 3 4-4.5 5.5 5")],
 settings:["Settings","#66707c",D("M2.5 6.5h10M19 6.5h2.5M2.5 17.5H5M11.5 17.5h10")+'<circle cx="15.7" cy="6.5" r="3"/><circle cx="8.2" cy="17.5" r="3"/>'],
 tutorial:["Tutorial","#2a9d8f",D("M9 18.5h6M10 21.5h4M12 2.5a6.5 6.5 0 0 0-3.5 12v1.5h7v-1.5a6.5 6.5 0 0 0-3.5-12z")],
 clock:["Clock","#15181d",'<circle cx="12" cy="12" r="10"/>'+D("M12 6v6l4 2.5")],
 shell:["Terminal","#262c35",D("M4 6.5l6 5.5-6 5.5M12.5 18H21")],
 email:["Mail","#3687d6",'<rect x="2" y="5" width="20" height="14.5" rx="2.5"/>'+D("M3 7l9 6.5L21 7")],
 calendar:["Calendar","#fff",`<g stroke="none" text-anchor="middle" font-family="Inter"><text x="12" y="4" font-size="7" font-weight="650" fill="#2b66d9">${now.toLocaleDateString("en",{weekday:"short"})}</text><text x="12" y="23.5" font-size="21" font-weight="480" letter-spacing="-1" fill="#1f2d3d">${now.getDate()}</text></g>`],
 notes:["Notes","#d9a514",D("M5 6h14M5 12h14M5 18h8")],
 calculator:["Calculator","#48525e",D("M3 7h7M6.5 3.5v7M14.5 7H21M4 14.5l5 5M9 14.5l-5 5M14.5 15.5H21M14.5 19H21")],
 mediaplayer:["Music","#c93a78",D("M9 18V5l11-2.5v13")+'<g fill="#fff"><circle cx="6.3" cy="18" r="2.7"/><circle cx="17.3" cy="15.5" r="2.7"/></g>'],
 office:["Documents","#3f62b5",D("M6 2.5h8l5 5v14H6zM14 2.5v5h5M9.5 12.5h6M9.5 16.5h6")],
 "file-manager":["Files","#4797bd",F("M2 6.5A1.5 1.5 0 0 1 3.5 5H9l2.2 2.5h9.3A1.5 1.5 0 0 1 22 9v9.5a1.5 1.5 0 0 1-1.5 1.5h-17A1.5 1.5 0 0 1 2 18.5z")],
 audiorecorder:["Recorder","#a93434",D("M3 10v4M7.5 6.5v11M12 3v18M16.5 6.5v11M21 10v4")],
 todo:["Tasks","#54953f",'<circle cx="12" cy="12" r="10"/>'+D("M7.5 12.3l3.2 3.2 6-6.5")],
};
const SYS=new Set("phone messaging browser camera people store gallery settings clock".split(" "));
let pages=[["calendar","clock","gallery","email","notes","calculator","mediaplayer","office","people","store","settings","f1"],["todo","audiorecorder"]],
 dock=["phone","messaging","browser","camera"],folders={f1:{n:"Tools",a:["shell","file-manager","tutorial"]}},gone=new Set;
let notes=[{a:"messaging",t:"Anna",b:"Are we still on for Sunday?",w:"9:12"},{a:"phone",t:"Missed call",b:"Mikael, mobile",w:"8:40"},{a:"store",t:"Updates ready",b:"2 apps can be updated",w:"Yesterday"}];
const tile=id=>`<span class="tile" style="background:${A[id][1]}"><svg viewBox="-7 -7 38 38" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${A[id][2]}</svg><img draggable="false" alt="" src="assets/stock/icon-launcher-${id}.png"></span>`;
const nameOf=id=>folders[id]?folders[id].n:A[id][0];

/* ---------- home ---------- */
let view="lock",under=null,pull=null,edit=false,page=0,cur=0,recent=[],sw=0,openF=null,dragId=null;
const els={},pager=$("#pager"),dockEl=$("#dock");
const cell=(i,p=0)=>[20+(i%4)*86.75+p*W,50+Math.floor(i/4)*104],dockX=(i,n)=>(365-n*88)/2+i*88+1;
function makeIcon(id){
  const e=document.createElement("div");e.className="ic";e.dataset.id=id;e.tabIndex=0;e.setAttribute("role","button");
  e.innerHTML='<span class="w"></span>';return e;
}
function fillIcon(e,id){
  const f=folders[id],n=notes.filter(x=>f?f.a.includes(x.a):x.a==id).length;
  const html=(f?`<span class="tile fold">${f.a.slice(0,9).map(a=>`<i>${tile(a)}</i>`).join("")}</span>`:tile(id))+`<small>${nameOf(id)}</small>${n?`<b class="bd">${n}</b>`:""}${f?"":'<button class="x" tabindex="-1" aria-label="Remove">&minus;</button>'}`;
  if(e._h!==html){e._h=html;e.firstChild.innerHTML=html}
  e.setAttribute("aria-label",nameOf(id));
}
function place(e,parent,x,y){
  const t=`translate(${x}px,${y}px)`;
  if(e.parentNode!==parent){e.style.transition="none";parent.append(e);e.style.transform=t;e.offsetWidth;e.style.transition=""}
  else e.style.transform=t;
}
const row=a=>`<div class="row" role="button" tabindex="0" data-id="${a}">${tile(a)}${A[a][0]}</div>`;
function render(){
  for(const k in folders)if(!folders[k].a.length){pages=pages.map(p=>p.filter(i=>i!=k));dock=dock.filter(i=>i!=k);delete folders[k]}
  for(let i=0;i<pages.length;i++)if(pages[i].length>24)(pages[i+1]??=[]).unshift(...pages[i].splice(24));
  if(!dragId)pages=pages.filter((p,i)=>p.length||!i);
  const seen=new Set;
  const put=(id,par,x,y)=>{const e=els[id]??=makeIcon(id);fillIcon(e,id);place(e,par,x,y);e.classList.toggle("hold",id==dragId);seen.add(id)};
  pages.forEach((p,pi)=>p.forEach((id,i)=>put(id,pager,...cell(i,pi))));
  dock.forEach((id,i)=>put(id,dockEl,dockX(i,dock.length),15));
  for(const id in els)if(!seen.has(id)){els[id].remove();delete els[id]}
  let all=$("#all");if(!all){all=document.createElement("div");all.id="all";pager.append(all)}
  all.style.left=pages.length*W+"px";
  const l=Object.keys(A).filter(a=>!gone.has(a)).sort((a,b)=>A[a][0].localeCompare(A[b][0]));
  all.innerHTML=`<h2>All apps</h2><div class="list">${l.map(row).join("")}</div>`;
  page=clamp(page,0,pages.length);turn();
  $$(".notes").forEach(n=>n.innerHTML=notes.map((x,i)=>`<div class="note" data-note="${i}" role="button" tabindex="0">${tile(x.a)}<div><b>${x.t}<time>${x.w}</time></b>${x.b}</div></div>`).join("")
    +(n.closest("#nc")?(notes.length?'<button class="clr" data-do="clear">Clear all</button>':'<p class="none">No notifications</p>'):""));
}
function turn(dx=0){
  pager.style.transform=`translateX(${-page*W+dx}px)`;
  $("#dots").innerHTML=dx||edit||page?Array.from({length:pages.length+1},(_,i)=>`<i class="${i==page?"on":""}"></i>`).join(""):"Search";
}
function sync(){
  const c=scr.classList,app=recent[cur];
  c.toggle("behind",view=="app"||view=="switcher");c.toggle("under",!!under);c.toggle("cards",view=="switcher");c.toggle("edit",edit);
  $("#folder").classList.toggle("on",under=="folder");$("#search").classList.toggle("on",under=="search");
  for(const p of ["nc","cc"]){$("#"+p).classList.toggle("on",pull==p);$("#"+p).style.transform=""}
  $("#lock").classList.toggle("up",view!="lock");$("#lock").style.transform="";
  const dark=view=="app"&&!pull&&!NIGHT.has(app);
  $("#status").classList.toggle("dark",dark);$("#bar").classList.toggle("dark",dark);$("#bar").classList.toggle("off",view=="home"&&!pull&&!under);
}

/* ---------- things the layout can do ---------- */
function pluck(id){pages=pages.map(p=>p.filter(i=>i!=id));dock=dock.filter(i=>i!=id);for(const k in folders)folders[k].a=folders[k].a.filter(i=>i!=id)}
function remove(id){pluck(id);if(under=="folder")folders[openF]?.a.length?openFolder(openF):close();render()}
function toast(t){const e=$("#toast");e.textContent=t;e.classList.add("on");clearTimeout(toast.t);toast.t=setTimeout(()=>e.classList.remove("on"),1500)}
function close(){under=null;openF=null;$("#search input").blur();sync()}
function openFolder(k){
  openF=k;under="folder";$("#folder h2").textContent=folders[k].n;
  const g=$("#fgrid");g.innerHTML="";
  folders[k].a.forEach((a,i)=>{const e=makeIcon(a);fillIcon(e,a);g.append(e);e.style.transform=`translate(${14+i%3*98}px,${18+Math.floor(i/3)*98}px)`});sync();
}
const PAGES="WLAN,Bluetooth,Mobile network,Display,Sounds,Device lock,Battery,Storage,Users,Language,Sailfish OS updates,Developer tools".split(",");
function find(){
  const q=$("#search input").value.trim().toLowerCase();
  const a=Object.keys(A).filter(i=>!gone.has(i)&&(q?A[i][0].toLowerCase().includes(q):["phone","messaging","browser","gallery","settings"].includes(i)));
  const s=q?PAGES.filter(p=>p.toLowerCase().includes(q)):[];
  $("#results").innerHTML=a.length+s.length?`<div class="list">${a.map(row).join("")}${s.map(p=>`<div class="row" role="button" tabindex="0" data-id="settings" data-go="${p}">${tile("settings")}${p}</div>`).join("")}</div>`:'<p class="none">Nothing found</p>';
}
function openSearch(){under="search";edit=false;$("#search input").value="";find();sync()}
function menu(id,x,y,inList){
  const m=$("#menu"),pinned=pages.flat().concat(dock,...Object.values(folders).map(f=>f.a)).includes(id),b=[];
  if(!inList)b.push(["edit","Edit home screen"]);
  if(!folders[id])b.push(pinned?["unpin","Remove from home"]:["pin","Add to home"]);
  if(A[id]&&!SYS.has(id))b.push(["kill","Uninstall","bad"]);
  m.innerHTML=b.map(([d,t,c=""])=>`<button data-do="${d}" class="${c}">${t}</button>`).join("");m.dataset.id=id;
  const h=b.length*47;m.style.left=clamp(x-60,12,W-226)+"px";m.style.top=(y+h+24>H-20?y-h-78:y+24)+"px";m.classList.add("on");
}
const menuOff=()=>$("#menu").classList.remove("on");

/* ---------- app windows ---------- */
const NIGHT=new Set(["camera","clock","shell"]),wins={};
const hm=()=>new Date().toLocaleTimeString("en-GB",{hour:"2-digit",minute:"2-digit"});
const cells=r=>`<div class="cells">${r.map(([t,s,v])=>`<button class="cell" data-go="${t}"><div><b>${t}</b>${s?`<span>${s}</span>`:""}</div>${v?`<span>${v}</span>`:""}</button>`).join("")}</div>`;
const pic=i=>`<div style="background:url(assets/${["glacial","silent","ruska"][i%3]}.jpg) ${i*37%100}% ${i*53%100}%/340%"></div>`;
const BODY={
 phone:()=>`<div class="keys">${"123456789*0#".split("").map(k=>`<div>${k}</div>`).join("")}<div class="call"><svg width="34" viewBox="0 0 24 24">${A.phone[2]}</svg></div></div>`,
 camera:()=>'<div class="view"></div><div class="shut"></div>',
 gallery:()=>`<div class="pics">${Array.from({length:18},(_,i)=>pic(i)).join("")}</div>`,
 clock:()=>`<div class="big">${hm()}</div>${cells([["Alarm","Weekdays","7:00"],["Alarm 2","Weekend","9:30"]])}`,
 shell:()=>'<pre>[defaultuser@JollaPhone2026 ~]$ _</pre>',
 messaging:()=>cells([["Anna","Are we still on for Sunday?","9:12"],["Mikael","Thanks, got it","Yesterday"],["Parcel service","Your parcel is ready","Monday"]]),
 settings:()=>cells([["WLAN","","Home"],["Bluetooth","","Off"],["Mobile network"],["Display"],["Sounds"],["Device lock"],["Battery","","90%"],["Storage"],["Users"],["Sailfish OS updates","","5.2.0.18"],["Developer tools"]]),
 browser:()=>cells([["sailfishos.org","Sailfish OS"],["forum.sailfishos.org","Community forum"],["docs.sailfishos.org","Documentation"]]),
 people:()=>cells([["Anna"],["Mikael"],["Parcel service"]]),
 store:()=>cells([["Updates","2 apps can be updated"],["My apps"],["Categories"]]),
};
function ensure(id){
  if(wins[id])return wins[id];
  const e=document.createElement("div");e.className="win gone";e.dataset.win=id;
  const bare=id=="camera"||id=="phone"||id=="shell";
  e.innerHTML=`<div class="pg ${NIGHT.has(id)?"night":""}">${bare?"":`<header><h3>${A[id][0]}</h3></header>`}${(BODY[id]||(()=>cells([["First item"],["Second item"],["Third item"]])))()}</div><div class="splash">${tile(id)}</div>`;
  const c=document.createElement("div");c.className="cap";c.innerHTML=tile(id)+A[id][0];
  $("#wins").append(e,c);return wins[id]={e,c};
}
function go(title){
  const id=recent[cur],w=ensure(id).e,p=document.createElement("div");p.className="pg right"+(NIGHT.has(id)?" night":"");
  p.innerHTML=`<header><button class="bk" data-do="back">${A[id][0]}</button><h3>${title}</h3></header>${cells([["Example item","","On"],["Another one"]])}`;
  w.insertBefore(p,$(".splash",w));p.offsetWidth;p.classList.remove("right");
}
function back(){
  const p=$$(".pg:not(.right)",wins[recent[cur]].e);if(p.length<2)return;
  const t=p.pop();t.style.transform="";t.classList.add("right");setTimeout(()=>t.remove(),380);
}
function spot(id){ /* where the app's icon is on screen right now */
  let i=dock.indexOf(id);if(i>=0)return[11+dockX(i,dock.length)+12,H-109+15];
  i=(pages[page]||[]).findIndex(x=>x==id||folders[x]?.a.includes(id));
  if(i<0)return null;const[x,y]=cell(i);return[x+12,y];
}
function setW(w,x,y,s,cut=0,r=15){w.e.style.transform=`translate(${x}px,${y}px) scale(${s})`;w.e.style.clipPath=`inset(0 0 ${cut}px 0 round ${r}px)`;w.c.style.transform=`translate(${x+4}px,${y-35}px)`}
function atIcon(id){const p=spot(id);p?setW(ensure(id),p[0],p[1],62/W,H-W,17*W/62):setW(ensure(id),W*.2,H*.2,.6,0,30)}
const CS=.66,CW=W*CS,STEP=CW+18,CY=132;
function layout(drag){
  recent.forEach((id,i)=>{
    const w=ensure(id);w.e.classList.toggle("drag",!!drag);
    if(view=="switcher"){w.e.classList.remove("gone");setW(w,(W-CW)/2-i*STEP+sw,CY,CS,0,26)}
    else if(view=="app"){w.e.classList.toggle("gone",i!=cur);setW(w,(cur-i)*(W+14),0,1)}
    else{w.e.classList.add("gone");if(i==cur)atIcon(id);else setW(w,(W-CW)/2-i*STEP,CY,CS,0,26)}
  });
}
function settle(){if(recent[cur]){const[x]=recent.splice(cur,1);recent.unshift(x)}cur=0}
function openApp(id,sub){
  menuOff();edit=false;pull=null;
  if(!(view=="app"&&recent[cur]==id)){
    const fromHome=view=="home"||view=="lock";settle();
    const w=ensure(id);recent=[id,...recent.filter(x=>x!=id)];cur=0;
    if(fromHome){w.e.classList.add("drag","gone");atIcon(id);w.e.offsetWidth;w.e.classList.remove("drag")}
    view="app";
  }
  under=null;openF=null;$("#search input").blur();layout();sync();turn();if(sub)go(sub);
}
function home(){settle();view="home";pull=null;sw=0;layout();sync()}
function switcher(){settle();pull=null;edit=false;under=null;if(!recent.length){home();render();return toast("No open apps")}view="switcher";sw=0;layout();sync()}
function kill(id){
  const i=recent.indexOf(id),w=wins[id];setW(w,(W-CW)/2-i*STEP+sw,-H,CS,0,26);w.c.style.opacity=0;recent.splice(i,1);delete wins[id];setTimeout(()=>{w.e.remove();w.c.remove()},400);
  if(view!="switcher")return;
  if(recent.length){sw=clamp(sw,0,(recent.length-1)*STEP);layout()}else setTimeout(()=>{if(view=="switcher")home()},260);
}
function lock(){settle();view="lock";pull=null;edit=false;under=null;menuOff();layout();sync();turn()}

/* ---------- quick controls ---------- */
const CC={flight:["Flight mode",D("M12 2.5c1 0 1.6 1.2 1.6 2.7v4l7.9 4.8v2l-7.9-2.5v4.2l2.6 2v1.6L12 20.2l-4.2 1.1v-1.6l2.6-2v-4.2L2.5 16v-2l7.9-4.8v-4c0-1.5.6-2.7 1.6-2.7z")],mobile:["Mobile data",D("M7.5 20V4.5M7.5 4.5l-4 4M7.5 4.5l4 4M16.5 4v15.5M16.5 19.5l-4-4M16.5 19.5l4-4")],wlan:["WLAN",D("M2.5 9a14 14 0 0 1 19 0M5.8 12.7a9.2 9.2 0 0 1 12.4 0M9 16.2a4.5 4.5 0 0 1 6 0M12 19.5v.1")],bt:["Bluetooth",D("M6.5 7.5l11 9L12 21V3l5.5 4.5-11 9")],
 rot:["Portrait lock",'<rect x="3" y="4" width="9" height="16" rx="2"/><path d="M15 4.2a6 6 0 0 1 5 5.3M17.9 7.9l2.2 2.1 1.9-2.4"/><rect x="15.2" y="16.2" width="6.6" height="4.6" rx="1" fill="currentColor"/><path d="M16.9 16v-.9a1.6 1.6 0 0 1 3.2 0v.9"/>'],silent:["Silent",D("M4 4l16 16M10 20.5a2.2 2.2 0 0 0 4 0M8 5.5A6 6 0 0 1 18 10c0 2.5.5 4.3 1.2 5.6M16 17H4.5C6 15.5 6 13 6 10")],dnd:["Do not disturb",D("M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5z")],torch:["Torch",D("M7 3h10v3.5l-2.5 4V21h-5V10.5L7 6.5zM7 6.5h10M12 13.5v2")],
 hot:["Hotspot",'<circle cx="12" cy="12" r="1.8"/>'+D("M8 16a5.7 5.7 0 1 1 8 0M5 19a10 10 0 1 1 14 0")],loc:["Location",D("M12 21.5S5 15 5 9.5a7 7 0 0 1 14 0c0 5.5-7 12-7 12z")+'<circle cx="12" cy="9.5" r="2.5"/>'],save:["Battery saving",'<rect x="2.5" y="7.5" width="17" height="9.5" rx="2.5"/>'+D("M22 11v2.5M11.5 9L9 12.5h4L10.5 16")],vpn:["VPN",D("M12 2.5l8 3v6c0 5-3.5 8.3-8 10-4.5-1.7-8-5-8-10v-6z")],
 lock:["Lock",'<rect x="5" y="10.5" width="14" height="10" rx="2.5"/>'+D("M8 10.5v-3a4 4 0 0 1 8 0v3")],shot:["Screenshot",D("M3.5 8V3.5H8M16 3.5h4.5V8M20.5 16v4.5H16M8 20.5H3.5V16")],set:["Settings",A.settings[2]],amb:["Wallpaper",'<rect x="5" y="2.5" width="14" height="19" rx="3"/>'+D("M5.5 17l4-4.5 3 3 2.5-2.5 3.5 4")]};
const WP=["ruska","glacial","silent"];
function paper(n){for(const s of ["#wall","#lock"])$(s).style.backgroundImage=`url(assets/${n}.jpg)`;$(`[name=wp][value=${n}]`).checked=true}
const on=new Set(["mobile","wlan","loc"]),lv={bri:.8,vol:.45};
const tg=k=>`<button data-tg="${k}" class="${on.has(k)?"on":""}" title="${CC[k][0]}" aria-label="${CC[k][0]}" aria-pressed="${on.has(k)}">${ln(CC[k][1])}</button>`;
const SL=[["bri","Brightness",'<circle cx="12" cy="12" r="4"/>'+D("M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M18.7 5.3l-1.4 1.4M6.7 17.3l-1.4 1.4")],["vol","Volume",D("M4 9.5v5h3.5L12 19V5L7.5 9.5zM15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11")]];
function cc(){
  $("#cc").innerHTML=`<div class="ccg"><div class="conn">${["flight","mobile","wlan","bt"].map(tg).join("")}</div>
  <div class="now"><div><b>Nothing playing</b>Music controls show up here</div></div>
  ${["rot","silent"].map(tg).join("")}${SL.map(([k,t,i])=>`<div class="sl" data-sl="${k}" role="slider" aria-label="${t}" aria-valuenow="${Math.round(lv[k]*100)}" title="${t}"><i style="height:${lv[k]*100}%"></i>${ln(i)}</div>`).join("")}
  ${["dnd","torch","hot","loc","save","vpn","shot","set","lock","amb"].map(tg).join("")}</div>`;
  $("#dim").style.opacity=Math.max(0,.75-lv.bri);$('#lbtns [data-do=torch]').classList.toggle("on",on.has("torch"));
}
function toggle(k){
  if(k=="set")return openApp("settings");if(k=="lock")return lock();if(k=="amb")return paper(WP[(WP.indexOf($("[name=wp]:checked").value)+1)%3]);if(k=="shot"){pull=null;sync();return toast("Screenshot saved")}
  on.has(k)?on.delete(k):on.add(k);if(k=="flight"&&on.has(k))["mobile","wlan","bt"].forEach(x=>on.delete(x));cc();toast(`${CC[k][0]} ${on.has(k)?"on":"off"}`);
}

/* ---------- taps ---------- */
function act(d,e){
  const id=$("#menu").dataset.id;
  if(d=="back")return back();if(d=="torch")return toggle("torch");if(d=="cam")return openApp("camera");
  if(d=="kill"&&!e.dataset.sure){e.dataset.sure=1;e.textContent="Tap again to uninstall";return}
  menuOff();
  if(d=="edit")edit=true;
  if(d=="unpin")remove(id);
  if(d=="pin"){(pages.find(p=>p.length<24)||pages[0]).push(id);render();toast("Added to home screen")}
  if(d=="kill"){gone.add(id);if(recent.includes(id))kill(id);remove(id);toast(A[id][0]+" uninstalled")}
  if(d=="clear"){notes=[];render()}
  turn();sync();
}
function tap(t){
  const q=s=>t.closest(s);let e;
  if($("#menu").classList.contains("on")&&!q("#menu"))return menuOff();
  if(q("#done")){edit=false;turn();return sync()}
  if(e=q("[data-do]"))return act(e.dataset.do,e);
  if(e=q("[data-tg]"))return toggle(e.dataset.tg);
  if(e=q("[data-note]")){const n=notes.splice(+e.dataset.note,1)[0];openApp(n.a);return render()}
  if(pull){if(!q(".ccg")){pull=null;sync()}return}
  if(view=="switcher"){if(e=q(".win")){cur=recent.indexOf(e.dataset.win);settle();view="app";layout();return sync()}return home()}
  if(view=="app"){if(e=q("[data-go]"))go(e.dataset.go);return}
  if(view=="lock")return;
  if(q(".x"))return remove(q("[data-id]").dataset.id);
  if(e=q("[data-id]")){const id=e.dataset.id;if(folders[id])return openFolder(id);if(edit&&!q(".row"))return;return openApp(id,e.dataset.go)}
  if(q("#dots"))return openSearch();
  if(under=="folder"){if(!q("#fgrid"))close();return}
  if(under=="search"){if(!q("label"))close();return}
  if(edit){edit=false;turn();sync()}
}

/* ---------- gestures ---------- */
let G=null,flipT,foldT,foldInto=null,moveT,moveTo=null;
const hold=()=>{clearTimeout(moveT);moveTo=null};
const local=r=>{const s=scr.getBoundingClientRect(),k=s.width/W;return{x:(r.left-s.left)/k,y:(r.top-s.top)/k,h:r.height/k}};
function down(x,y,t){
  G={x0:x,y0:y,x,y,t,log:[[performance.now(),x,y]],m:null};
  const sl=t.closest("[data-sl]");if(sl){G.m="slider";return slide(y,sl)}
  const ic=t.closest(".ic,#all .row"),free=view=="home"&&!pull&&under!="search"&&!$("#menu").classList.contains("on");
  if(free&&!t.closest(".x,#dots,#done"))G.lp=setTimeout(()=>{
    if(!G||G.m)return;
    if(ic&&!edit){G.held=true;const r=local(ic.getBoundingClientRect());menu(ic.dataset.id,r.x+20,r.y+(ic.matches(".ic")?58:30),ic.matches(".row"))}
    else if(!ic&&!under&&page<pages.length){G.held=true;edit=true;turn();sync()}
  },460);
}
function slide(y,sl){const r=local(sl.getBoundingClientRect()),k=sl.dataset.sl;lv[k]=clamp(1-(y-r.y)/r.h,0,1);$("i",sl).style.height=lv[k]*100+"%";$("#dim").style.opacity=Math.max(0,.75-lv.bri)}
function mode(dx,dy){
  const{x0,y0,t}=G,hz=Math.abs(dx)>Math.abs(dy),ic=t.closest(".ic");
  if(G.held){if(ic&&!under){menuOff();edit=true;sync();return"icon"}return"none"}
  if(edit&&ic&&!under)return"icon";
  if(pull)return t.closest(".note")&&hz?"note":dy<0&&!hz?"pullup":"none";
  if(y0<34&&dy>0&&!hz)return x0>W/2?"cc":view=="lock"?"none":"nc";
  if(view=="lock")return t.closest(".note")&&hz?"note":dy<0?"unlock":"none";
  if(y0>H-34&&view=="app")return hz?"quick":dy<0?"home":"none";
  if(y0>H-34&&dy<0&&!hz)return"homebar";
  if(view=="switcher")return hz?"cards":t.closest(".win")&&dy<0?"kill":"none";
  if(view=="app")return x0<26&&dx>0?"back":"none";
  if(under)return under=="search"&&dy<0&&!hz?"unsearch":"none";
  if(hz)return"pager";if(page==pages.length)return"all";return dy>0&&!edit?"search":"none";
}
function move(x,y){
  if(!G)return;const dx=x-G.x0,dy=y-G.y0;G.log.push([performance.now(),x,y]);if(G.log.length>60)G.log.shift();
  if(G.m=="slider")return slide(y,G.t.closest("[data-sl]"));
  if(!G.m){
    if(Math.hypot(dx,dy)<7)return;clearTimeout(G.lp);G.m=mode(dx,dy);G.s0=$("#all").scrollTop;G.sw=sw;
    if(G.m=="icon"){dragId=G.t.closest(".ic").dataset.id;const g=$("#ghost");g.style.display="block";g.innerHTML="";const c=makeIcon(dragId);fillIcon(c,dragId);g.append(c);render()}
    if(G.m=="cc"||G.m=="nc")$("#"+G.m).classList.add("drag");
    if(G.m=="back"){const p=$$(".pg:not(.right)",wins[recent[cur]].e);G.pg=p.length>1?p.pop():null;G.pg?.classList.add("drag")}
  }
  G.x=x;G.y=y;
  switch(G.m){
    case"pager":pager.classList.add("drag");turn((page==0&&dx>0||page==pages.length&&dx<0)?dx*.3:dx);break;
    case"all":$("#all").scrollTop=G.s0-dy;break;
    case"cc":case"nc":$("#"+G.m).style.transform=`translateY(${Math.min(0,-H+dy*1.15)}px)`;break;
    case"pullup":$("#"+pull).classList.add("drag");$("#"+pull).style.transform=`translateY(${Math.min(0,dy)}px)`;break;
    case"unlock":$("#lock").classList.add("drag");$("#lock").style.transform=`translateY(${Math.min(0,dy)}px)`;break;
    case"home":{const u=Math.max(0,-dy),s=Math.max(.45,1-u/H*.8),w=wins[recent[cur]];w.e.classList.add("drag");setW(w,(W-W*s)/2+dx*.7,Math.max(34*Math.min(1,u/160),H-u*.9-H*s),s,0,15+u*.05);break}
    case"quick":{const n=recent[cur+(dx>0?1:-1)];recent.forEach((id,i)=>{if(Math.abs(i-cur)>1)return;const w=wins[id];w.e.classList.remove("gone");w.e.classList.add("drag");setW(w,(cur-i)*(W+14)+(n?dx:dx*.25),0,1)});break}
    case"cards":sw=clamp(G.sw+dx,-50,(recent.length-1)*STEP+50);layout(true);break;
    case"kill":{const id=G.t.closest(".win").dataset.win;wins[id].e.classList.add("drag");setW(wins[id],(W-CW)/2-recent.indexOf(id)*STEP+sw,CY+Math.min(dy,20),CS,0,26);break}
    case"back":if(G.pg)G.pg.style.transform=`translateX(${Math.max(0,dx)}px)`;break;
    case"note":{const n=G.t.closest(".note");n.style.transform=`translateX(${dx}px)`;n.style.opacity=1-Math.abs(dx)/W;break}
    case"icon":dragIcon(x,y);
  }
}
function unfold(){clearTimeout(foldT);if(foldInto)els[foldInto]?.classList.remove("target");foldInto=null;if(G)G.fold=null}
function dragIcon(x,y){
  $("#ghost").style.transform=`translate(${x-43}px,${y-38}px)`;
  if(x<16||x>W-16){hold();
    const d=x<16?-1:1;
    flipT??=setTimeout(()=>{flipT=null;const n=page+d;if(n==pages.length&&pages[n-1].some(i=>i!=dragId))pages.push([]);if(n>=0&&n<pages.length){page=n;pluck(dragId);pages[n].push(dragId);render()}},520);
    return;
  }
  clearTimeout(flipT);flipT=null;
  if(y>H-122){
    unfold();hold();const mine=dock.includes(dragId);if(!mine&&(dock.length>=4||folders[dragId]))return;
    const n=dock.length+(mine?0:1),i=clamp(Math.floor((x-11-dockX(0,n))/88),0,n-1);if(dock[i]!=dragId){pluck(dragId);dock.splice(i,0,dragId);render()}return;
  }
  const i=clamp(Math.floor((x-20)/86.75),0,3)+4*clamp(Math.floor((y-44)/104),0,5),p=pages[page],o=p[i],[cx,cy]=cell(i);
  if(o&&o!=dragId&&!folders[dragId]&&Math.hypot(x-cx-43,y-cy-31)<23){hold();
    if(foldInto!=o){unfold();foldInto=o;foldT=setTimeout(()=>{if(G){G.fold=o;els[o]?.classList.add("target")}},260)}return;
  }
  unfold();
  const to=Math.min(i,p.filter(a=>a!=dragId).length);if(p.indexOf(dragId)==to)return hold();
  if(moveTo!=to){hold();moveTo=to;moveT=setTimeout(()=>{moveTo=null;if(dragId)put(to)},160)} /* short wait, so an icon can be reached to make a folder */
}
function put(to){pluck(dragId);pages[page].splice(to,0,dragId);render()}
function speed(i){const n=performance.now(),l=G.log,a=l.find(s=>n-s[0]<90);return a&&n-a[0]>4?(l[l.length-1][i]-a[i])/(n-a[0]):0}
function up(){
  if(!G)return;clearTimeout(G.lp);const{m,x,y,x0,y0,t}=G,dx=x-x0,dy=y-y0,vx=speed(1),vy=speed(2);
  $$(".drag",scr).forEach(e=>e.classList.remove("drag"));
  if(!m){const h=G.held;G=null;if(!h)tap(t);return}
  switch(m){
    case"pager":if(Math.abs(dx)>90||Math.abs(vx)>.35)page=clamp(page-Math.sign(dx),0,pages.length);turn();break;
    case"cc":case"nc":if(dy>170||vy>.4){pull=m;if(m=="cc")cc()}sync();break;
    case"pullup":if(dy<-130||vy<-.35)pull=null;sync();break;
    case"unlock":if(dy<-150||vy<-.4)view="home";sync();break;
    case"home":if(-dy>90&&Math.abs(vy)<.12)switcher();else if(-dy>60||vy<-.3)home();else{layout();sync()}break;
    case"homebar":if(pull)pull=null;else if(under)close();else if(edit){edit=false;turn()}else if(view=="switcher")home();else if(view=="home"&&-dy>90)switcher();sync();break;
    case"quick":{const n=cur+(dx>0?1:-1);if((Math.abs(dx)>110||Math.abs(vx)>.35)&&recent[n])cur=n;layout();sync();break}
    case"cards":sw=clamp(Math.round((sw+vx*160)/STEP),0,recent.length-1)*STEP;layout();break;
    case"kill":dy<-130||vy<-.4?kill(t.closest(".win").dataset.win):layout();break;
    case"back":if(G.pg&&(dx>120||vx>.35))back();else if(G.pg)G.pg.style.transform="";break;
    case"note":if(Math.abs(dx)>110||Math.abs(vx)>.5)notes.splice(+t.closest(".note").dataset.note,1);render();break;
    case"search":if(dy>50)openSearch();break;
    case"unsearch":if(dy<-50)close();break;
    case"icon":{
      clearTimeout(flipT);flipT=null;if(moveTo!=null&&!G.fold)put(moveTo);hold();const o=G.fold,d=dragId;$("#ghost").style.display="none";unfold();dragId=null;
      if(o){pluck(d);if(folders[o])folders[o].a.push(d);else{const k="f"+Date.now(),p=pages[page];p[p.indexOf(o)]=k;folders[k]={n:"New folder",a:[o,d]}}}
      render();
    }
  }
  G=null;
}
const pt=e=>{const r=scr.getBoundingClientRect();return[(e.clientX-r.left)/r.width*W,(e.clientY-r.top)/r.height*H]};
let busy=false;
scr.addEventListener("pointerdown",e=>{if(busy||e.button)return;if(!e.target.closest("input"))document.activeElement?.blur();scr.setPointerCapture(e.pointerId);down(...pt(e),e.target)});
scr.addEventListener("pointermove",e=>{if(!busy&&G)move(...pt(e))});
for(const n of ["pointerup","pointercancel"])scr.addEventListener(n,()=>{if(!busy)up()});
scr.addEventListener("contextmenu",e=>e.preventDefault());scr.addEventListener("dragstart",e=>e.preventDefault());
scr.addEventListener("keydown",e=>{
  if(e.target.matches("input")){if(e.key=="Escape")close();if(e.key=="Enter"){const r=$("#results [data-id]");if(r)tap(r)}return}
  if(e.key=="Enter"||e.key==" "){e.preventDefault();tap(e.target)}
});
$("#search input").addEventListener("input",find);
let wt=0;scr.addEventListener("wheel",e=>{
  if(view!="home"||under||pull||page==pages.length&&!e.deltaX&&!(e.deltaY<0&&$("#all").scrollTop<=0))return;
  const n=Date.now();if(n-wt<400)return;wt=n;page=clamp(page+Math.sign(e.deltaX||e.deltaY),0,pages.length);turn();
},{passive:true});

/* ---------- gesture table ---------- */
const wait=ms=>new Promise(r=>setTimeout(r,ms));
async function play(x0,y0,x1,y1,ms,hold=0){
  const f=$("#finger");f.style.left=x0+"px";f.style.top=y0+"px";f.style.transition="opacity .15s";f.style.opacity=1;await wait(350);
  const r=scr.getBoundingClientRect(),t=document.elementFromPoint(r.left+x0/W*r.width,r.top+y0/H*r.height);down(x0,y0,t&&scr.contains(t)?t:scr);
  if(ms){const s=performance.now();for(;;){await new Promise(requestAnimationFrame);const p=Math.min(1,(performance.now()-s)/ms),x=x0+(x1-x0)*p,y=y0+(y1-y0)*p;f.style.left=x+"px";f.style.top=y+"px";move(x,y);if(p==1)break}}
  if(hold)await wait(hold);up();f.style.opacity=0;await wait(450);
}
async function atHome(p){
  menuOff();if(view!="home"||pull||under||edit){edit=false;under=null;home();turn();await wait(480)}
  if(p!=null&&page!=p){page=p;turn();await wait(420)}
}
const inApp=async(id,sub)=>{await atHome();openApp(id,sub);await wait(650)};
const two=async()=>{if(view=="app"&&!pull&&recent[cur+1])return;await inApp("gallery");await inApp("settings")};
const R=[
 ["Go home","Swipe up from the bottom","Swipe in from the left or right edge",async()=>{await inApp("gallery");await play(193,846,193,600,170)}],
 ["See open apps","Swipe up and pause","They are the home screen",async()=>{await two();await play(193,846,193,540,420,260)}],
 ["Close an app","Swipe its card up","Swipe down from a top corner",async()=>{await two();switcher();await wait(550);await play(193,480,193,210,190)}],
 ["Switch to the last app","Slide along the bottom edge","Go home, then tap it",async()=>{await two();await play(90,846,310,846,240)}],
 ["Go back","Swipe in from the left edge","Swipe right on the page",async()=>{await inApp("settings","Display");await wait(250);await play(6,430,270,430,280)}],
 ["See notifications","Pull down from the top left","Go home, then swipe sideways",async()=>{await atHome();await play(70,8,70,470,300)}],
 ["Open quick controls","Pull down from the top right","Pull down from the top",async()=>{await atHome();await play(330,8,330,470,300)}],
 ["Search","Pull down on the home screen","Not possible",async()=>{await atHome(0);await play(193,560,193,690,200)}],
 ["Arrange or remove apps","Hold an icon","Hold an icon in the app grid",async()=>{await atHome(0);await play(236,185,236,185,0,650)}],
 ["See every app","Swipe past the last page","Swipe up from the bottom",async()=>{await atHome(pages.length-1);await play(330,640,60,640,240)}],
 ["Unlock","Swipe up, or fingerprint","Swipe in from an edge, or fingerprint",async()=>{lock();await wait(550);await play(193,780,193,420,260)}],
];
$("#gest").innerHTML=R.map((r,i)=>`<tr data-r="${i}"><td><button>${r[0]}</button></td><td>${r[1]}</td><td>${r[2]}</td></tr>`).join("");
$("#gest").addEventListener("click",async e=>{
  const r=e.target.closest("tr");if(!r||busy)return;busy=true;r.classList.add("on");
  try{await R[r.dataset.r][3]()}finally{busy=false;r.classList.remove("on")}
});

/* ---------- options and start ---------- */
$("#opts").addEventListener("change",e=>{if(e.target.name=="ic")scr.classList.toggle("stock",e.target.value=="stock");else paper(e.target.value)});
const fit=()=>document.documentElement.style.setProperty("--k",clamp(Math.min((innerHeight-48)/874,(innerWidth-48)/409),.5,1).toFixed(4));addEventListener("resize",fit);fit();
const tick=()=>{const d=new Date().toLocaleDateString("en",{weekday:"long",month:"long",day:"numeric"});$("#time").textContent=hm();$("#lclock").innerHTML=$(".pclock").innerHTML=`${d}<b>${hm()}</b>`};setInterval(tick,5000);tick();
$('#lbtns [data-do=torch]').innerHTML=ln(CC.torch[1]);$('#lbtns [data-do=cam]').innerHTML=ln(D("M8.5 5h7L17 7.5h4.5v12h-19v-12H7z")+'<circle cx="12" cy="13" r="3.5"/>');
cc();render();sync();
