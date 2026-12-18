//! Trilingual page for ARA 1455 (EN default, PT, ES): belt scatter map.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1455 — Kuiper Belt Mapper</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(950px 520px at 85% -10%,#1e3a5f,transparent),radial-gradient(800px 520px at -10% 110%,#172554,transparent),#040914;color:#eaf4ff}
.wrap{max-width:1220px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(147,197,253,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#cfe6ff;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#93c5fd,#60a5fa);color:#07182e}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.02em}.sub{color:#a9c6e8;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(147,197,253,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.grid{display:grid;grid-template-columns:minmax(0,2.2fr) minmax(240px,1fr);gap:18px}@media(max-width:860px){.grid{grid-template-columns:1fr}}
svg.map{width:100%;height:auto;display:block}
.pt{cursor:pointer}.pt circle{stroke:#fff;stroke-width:2}.pt.sel circle{stroke:#93c5fd;stroke-width:4}
.big{font-size:44px;font-weight:850;line-height:1.05}.accent{color:#93c5fd}
.kv{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:10px 0;border-bottom:1px solid rgba(255,255,255,.1)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:14px}
.stat{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14)}
.stat b{font-size:42px;display:block}.dot{width:14px;height:14px;border-radius:50%;display:inline-block;margin-right:8px;vertical-align:middle}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#93c5fd}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(147,197,253,.4);background:#050d1d;color:#eaf4ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:850;background:linear-gradient(90deg,#93c5fd,#60a5fa);color:#07182e;cursor:pointer;margin-top:12px}
.note{color:#a9c6e8;font-size:14px;line-height:1.55;margin-top:16px}
.filters{margin:6px 0 14px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1455 · 127.0.0.1:14550</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="map"></h2>
<nav class="pill filters" id="filters"></nav>
<div class="grid"><div id="scatter"></div>
<aside><h3 data-i18n="detail"></h3><div class="big" id="dname">–</div><p class="accent" id="dclass"></p><div id="dkv"></div><p class="note" data-i18n="click_hint"></p></aside></div>
<div id="rows"></div></section>
<section class="card"><h2 data-i18n="stats"></h2><div class="stats" id="statcards"></div><p class="note" id="summaryline"></p></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Kuiper Belt Mapper",subtitle:"A scatter map of the Kuiper belt: semi-major axis against eccentricity for ten famous trans-Neptunian objects, with Neptune's resonances marked — private and offline.",map:"Belt scatter map (a × e)",detail:"Object detail",stats:"Statistics by dynamical class",try:"Map your own objects",tryhint:"Paste JSON like the example ({\"objects\":[...]}) with a in AU, eccentricity e and inclination i in degrees, and map locally.",analyze:"Map objects",limits:"Honest limits: orbital elements are approximate published values and the dynamical class is a transparent heuristic from a/e/q bands — proximity to a resonance centre does not prove resonant libration. Not an ephemeris or a substitute for Minor Planet Center data.",all:"All",classical:"Classical",resonant:"Resonant",scattered:"Scattered",detached:"Detached",axis_a:"semi-major axis a (AU, log scale)",axis_e:"eccentricity e",resonance:"nearest resonance",perihelion:"perihelion q",aphelion:"aphelion Q",period:"orbital period",inclination:"inclination i",semi:"semi-major axis a",eccen:"eccentricity e",class_label:"dynamical class",objects:"objects mapped",mean_a:"mean a",widest:"widest aphelion",click_hint:"Click a point or a row to inspect an object; use the pills to filter by class.",ok:"Map updated.",err:"Invalid JSON or orbital elements.",years:"years",au:"AU"},
pt:{title:"Mapeador do Cinturão de Kuiper",subtitle:"Mapa de dispersão do cinturão de Kuiper: semieixo maior contra excentricidade de dez objetos transnetunianos famosos, com as ressonâncias de Netuno marcadas — privado e offline.",map:"Mapa de dispersão do cinturão (a × e)",detail:"Detalhe do objeto",stats:"Estatísticas por classe dinâmica",try:"Mapeie seus próprios objetos",tryhint:"Cole JSON como o exemplo ({\"objects\":[...]}) com a em UA, excentricidade e e inclinação i em graus, e mapeie localmente.",analyze:"Mapear objetos",limits:"Limites honestos: os elementos orbitais são valores publicados aproximados e a classe dinâmica é uma heurística transparente por faixas de a/e/q — proximidade do centro de uma ressonância não prova libração ressonante. Não é efeméride nem substitui os dados do Minor Planet Center.",all:"Todos",classical:"Clássicos",resonant:"Ressonantes",scattered:"Espalhados",detached:"Desprendidos",axis_a:"semieixo maior a (UA, escala log)",axis_e:"excentricidade e",resonance:"ressonância mais próxima",perihelion:"periélio q",aphelion:"afélio Q",period:"período orbital",inclination:"inclinação i",semi:"semieixo maior a",eccen:"excentricidade e",class_label:"classe dinâmica",objects:"objetos mapeados",mean_a:"a médio",widest:"maior afélio",click_hint:"Clique num ponto ou numa linha para inspecionar um objeto; use as pílulas para filtrar por classe.",ok:"Mapa atualizado.",err:"JSON ou elementos orbitais inválidos.",years:"anos",au:"UA"},
es:{title:"Cartógrafo del Cinturón de Kuiper",subtitle:"Mapa de dispersión del cinturón de Kuiper: semieje mayor contra excentricidad de diez objetos transneptunianos famosos, con las resonancias de Neptuno marcadas — privado y sin conexión.",map:"Mapa de dispersión del cinturón (a × e)",detail:"Detalle del objeto",stats:"Estadísticas por clase dinámica",try:"Mapea tus propios objetos",tryhint:"Pega JSON como el ejemplo ({\"objects\":[...]}) con a en UA, excentricidad e e inclinación i en grados, y mapea localmente.",analyze:"Mapear objetos",limits:"Límites honestos: los elementos orbitales son valores publicados aproximados y la clase dinámica es una heurística transparente por bandas de a/e/q — la proximidad al centro de una resonancia no prueba libración resonante. No es una efeméride ni sustituye los datos del Minor Planet Center.",all:"Todos",classical:"Clásicos",resonant:"Resonantes",scattered:"Dispersados",detached:"Desprendidos",axis_a:"semieje mayor a (UA, escala log)",axis_e:"excentricidad e",resonance:"resonancia más cercana",perihelion:"perihelio q",aphelion:"afelio Q",period:"período orbital",inclination:"inclinación i",semi:"semieje mayor a",eccen:"excentricidad e",class_label:"clase dinámica",objects:"objetos mapeados",mean_a:"a medio",widest:"mayor afelio",click_hint:"Haz clic en un punto o una fila para inspeccionar un objeto; usa las píldoras para filtrar por clase.",ok:"Mapa actualizado.",err:"JSON o elementos orbitales no válidos.",years:"años",au:"UA"}};
let lang=localStorage.getItem("ara1455-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel="Pluto",filter="all";
const COLORS={"classical":"#34d399","resonant":"#93c5fd","scattered":"#f472b6","detached":"#facc15"};
const X=a=>90+(Math.log10(a)-Math.log10(30))/(Math.log10(1000)-Math.log10(30))*740;
const Y=e=>390-e/0.9*300;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("filters").innerHTML=["all","classical","resonant","scattered","detached"].map(c=>
  '<button data-filter="'+c+'" class="'+(filter===c?"on":"")+'">'+t[c]+'</button>').join("");
 document.querySelectorAll("[data-filter]").forEach(b=>b.onclick=()=>{filter=b.dataset.filter;render();});
 const shown=data.objects.filter(o=>filter==="all"||o.class===filter);
 let svg='<svg class="map" viewBox="0 0 880 460" role="img">';
 data.resonances.forEach(r=>{svg+='<rect x="'+X(r.a-1.2)+'" y="90" width="'+(X(r.a+1.2)-X(r.a-1.2))+'" height="300" fill="#93c5fd" opacity="0.13"/><text x="'+X(r.a)+'" y="82" font-family="monospace" font-size="14" font-weight="700" fill="#93c5fd" text-anchor="middle">'+r.label+" "+r.a+" AU</text>";});
 [30,40,50,70,100,200,500,1000].forEach(v=>{svg+='<line x1="'+X(v)+'" y1="90" x2="'+X(v)+'" y2="390" stroke="#fff" opacity="0.08"/><text x="'+X(v)+'" y="412" font-family="monospace" font-size="13" fill="#a9c6e8" text-anchor="middle">'+v+"</text>";});
 [0,0.3,0.6,0.9].forEach(v=>{svg+='<line x1="90" y1="'+Y(v)+'" x2="830" y2="'+Y(v)+'" stroke="#fff" opacity="0.08"/><text x="80" y="'+(Y(v)+4)+'" font-family="monospace" font-size="13" fill="#a9c6e8" text-anchor="end">'+v.toFixed(1)+"</text>";});
 svg+='<text x="460" y="440" font-family="monospace" font-size="14" fill="#a9c6e8" text-anchor="middle">'+t.axis_a+'</text>';
 svg+='<text x="26" y="240" font-family="monospace" font-size="14" fill="#a9c6e8" text-anchor="middle" transform="rotate(-90 26 240)">'+t.axis_e+"</text>";
 shown.forEach(o=>{svg+='<g class="pt'+(o.name===sel?" sel":"")+'" data-name="'+o.name+'"><circle cx="'+X(o.a)+'" cy="'+Y(o.e)+'" r="10" fill="'+COLORS[o.class]+'"/><text x="'+(X(o.a)+14)+'" y="'+(Y(o.e)+4)+'" font-family="monospace" font-size="13" font-weight="700" fill="#fff">'+o.name+"</text></g>";});
 document.getElementById("scatter").innerHTML=svg+"</svg>";
 document.querySelectorAll(".pt").forEach(e=>e.onclick=()=>{sel=e.dataset.name;render();});
 const o=data.objects.find(x=>x.name===sel)||data.objects[0]; sel=o.name;
 document.getElementById("dname").textContent=o.name;
 document.getElementById("dclass").textContent=t[o.class]+(o.resonance?" · "+o.resonance:"");
 const kv=[[t.semi,o.a+" "+t.au],[t.eccen,o.e],[t.inclination,o.i+"°"],[t.perihelion,o.q+" "+t.au],[t.aphelion,o.Q+" "+t.au],[t.period,o.period+" "+t.years],[t.class_label,t[o.class]],[t.resonance,o.resonance||"—"]];
 document.getElementById("dkv").innerHTML=kv.map(p=>'<div class="kv"><span>'+p[0]+"</span><strong>"+p[1]+"</strong></div>").join("");
 document.getElementById("rows").innerHTML=shown.map(r=>'<div class="row'+(r.name===sel?" sel":"")+'" data-row="'+r.name+'"><strong><span class="dot" style="background:'+COLORS[r.class]+'"></span>'+r.name+'</strong><span>a '+r.a+" "+t.au+" · e "+r.e+" · q "+r.q+" · Q "+r.Q+" · "+r.period+" "+t.years+" · "+t[r.class]+(r.resonance?" "+r.resonance:"")+"</span></div>").join("");
 document.querySelectorAll("[data-row]").forEach(e=>e.onclick=()=>{sel=e.dataset.row;render();});
 document.getElementById("statcards").innerHTML=data.stats.map(s=>'<div class="stat"><span class="dot" style="background:'+COLORS[s.class]+'"></span><strong>'+t[s.class]+"</strong><b>"+s.count+"</b><span>a "+s.mean_a+" "+t.au+" · e "+s.mean_e+" · i "+s.mean_i+"°</span></div>").join("");
 document.getElementById("summaryline").textContent=data.count+" "+t.objects+" · "+t.mean_a+" "+data.mean_a+" "+t.au+" · "+t.widest+": "+data.widest;}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1455-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/map",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=data.objects[0].name; filter="all"; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({objects:[{name:"Pluto",a:39.48,e:0.249,i:17.16},{name:"Sedna",a:506,e:0.845,i:11.93}]},null,2);
apply();
</script></body></html>
"##;
