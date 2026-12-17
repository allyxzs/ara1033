//! Dark premium reserve dashboard: glass cards, amber accent, risk-matrix hero.
//! Full EN/PT/ES interface; English is the default, choice saved in localStorage.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1033 — Biodiversity Guardian</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:#eef4ea;min-height:100vh;
background:radial-gradient(900px 480px at 85% -10%,#f5b94233,transparent 60%),
radial-gradient(800px 520px at -10% 110%,#1d5c3a55,transparent 60%),
linear-gradient(160deg,#07120c,#0a1a10 55%,#06100a)}
.wrap{max-width:1120px;margin:0 auto;padding:22px 16px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{margin:0;font-size:clamp(28px,5vw,44px);letter-spacing:.5px}
h1 .amber{color:#f5b942}
.sub{color:#a9bda6;margin:6px 0 0;max-width:620px}
.langs{display:flex;gap:6px;background:#ffffff10;border:1px solid #ffffff22;border-radius:999px;padding:5px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#cfe0cb;padding:7px 15px;border-radius:999px;font:inherit;font-weight:700;cursor:pointer}
.langs button.on{background:#f5b942;color:#201503}
.glass{background:#ffffff0d;border:1px solid #ffffff1f;border-radius:22px;backdrop-filter:blur(12px);
box-shadow:0 18px 40px #0007;padding:20px}
.hero{display:grid;grid-template-columns:minmax(230px,.8fr) 2fr;gap:16px;margin-top:20px}
@media(max-width:820px){.hero{grid-template-columns:1fr}}
.big{font-size:88px;font-weight:800;line-height:1;color:#f5b942}
.big small{font-size:26px;color:#a9bda6}
.pill{display:inline-block;padding:5px 13px;border-radius:999px;font-weight:700;font-size:13px;margin-top:10px}
.pill.green{background:#4ade8033;color:#4ade80}.pill.yellow{background:#f5b94233;color:#f5b942}
.pill.red{background:#f0564a33;color:#ff8a80}
.matrix{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px}
.factor{border-radius:18px;padding:16px;background:#00000033;border:1px solid #ffffff1a}
.factor h3{margin:0 0 4px;font-size:17px;display:flex;align-items:center;gap:9px;flex-wrap:wrap}
.dot{width:15px;height:15px;border-radius:50%;flex:none;box-shadow:0 0 12px currentColor}
.dot.green{background:#4ade80;color:#4ade80}.dot.yellow{background:#f5b942;color:#f5b942}
.dot.red{background:#f0564a;color:#f0564a}
.score{font-size:40px;font-weight:800}
.factor label{display:flex;justify-content:space-between;gap:8px;color:#a9bda6;font-size:13px;margin-top:10px;flex-wrap:wrap}
input[type=range]{width:100%;accent-color:#f5b942}
.controls{display:flex;flex-wrap:wrap;gap:14px;align-items:end;margin-top:16px}
.controls label{color:#a9bda6;font-size:13px;display:flex;flex-direction:column;gap:6px;flex:1 1 200px}
.controls input[type=text]{background:#00000044;border:1px solid #ffffff2a;border-radius:12px;color:#eef4ea;padding:11px 13px;font:inherit}
button.cta{background:linear-gradient(120deg,#f5b942,#e08a1e);color:#201503;border:0;border-radius:999px;
padding:13px 26px;font:inherit;font-weight:800;cursor:pointer}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:16px;margin-top:16px}
h2{margin:0 0 12px;font-size:20px}
ol,ul{margin:0;padding-left:20px}li{margin:8px 0;line-height:1.45}
.tag{background:#f5b94226;color:#f5b942;border-radius:999px;padding:2px 10px;font-size:12px;font-weight:700;white-space:nowrap}
.alert{border-left:4px solid #f0564a;padding:8px 12px;background:#f0564a14;border-radius:0 12px 12px 0;margin:8px 0}
.note{color:#a9bda6;font-size:13px;line-height:1.55;margin-top:16px}
.err{color:#ff8a80;font-weight:700}
</style></head><body><div class="wrap">
<header>
<div><h1>ARA 1033 · <span class="amber" data-i18n="title"></span></h1>
<p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
</nav></header>

<section class="hero">
<div class="glass">
<div data-i18n="overall"></div>
<div class="big"><span id="overall">–</span><small>/100</small></div>
<div id="overall-pill"></div>
<p class="note" id="reserve-line"></p>
</div>
<div class="glass">
<h2 data-i18n="matrix"></h2>
<div class="matrix" id="matrix"></div>
<div class="controls">
<label><span data-i18n="reserve"></span><input type="text" id="reserve" value="Vale do Amanhecer Reserve"></label>
<label><span><span data-i18n="threshold"></span>: <b id="threshold-val">60</b></span>
<input type="range" id="threshold" min="0" max="100" step="5" value="60"></label>
<button class="cta" id="assess" data-i18n="assess"></button>
</div>
<p class="err" id="error"></p>
</div>
</section>

<section class="grid">
<div class="glass"><h2 data-i18n="alerts"></h2><div id="alerts"></div></div>
<div class="glass"><h2 data-i18n="actions"></h2><ol id="actions"></ol></div>
</section>
<p class="note" data-i18n="disclaimer"></p>
<p class="note" data-i18n="privacy"></p>
</div>
<script>
const I18N={
en:{
title:"Biodiversity Guardian",
subtitle:"A local risk matrix for the reserve — habitat, invasive species, poaching and climate, each scored probability × impact.",
overall:"Overall reserve risk",
matrix:"Risk matrix",
reserve:"Reserve name",
threshold:"Alert threshold",
assess:"Assess and protect",
alerts:"Alerts above threshold",
actions:"Prioritized prevention actions",
probability:"Probability",
impact:"Impact",
risk:"risk",
factor_habitat:"Habitat loss",
factor_invasoras:"Invasive species",
factor_caca:"Poaching",
factor_clima:"Climate stress",
level_low:"Low",
level_medium:"Medium",
level_high:"High",
no_alerts:"No factor is above the alert threshold. Keep monitoring.",
priority:"Priority",
monitored:"monitored species",
hectares:"ha",
disclaimer:"Illustrative assessment only — it does not replace official environmental management, field surveys or enforcement agencies.",
privacy:"100% local and private on 127.0.0.1:10330. Nothing leaves this machine; no account, no telemetry, no CDN.",
error:"Could not assess — check the values and try again."
},
pt:{
title:"Guardião de Biodiversidade",
subtitle:"Uma matriz local de riscos da reserva — habitat, espécies invasoras, caça ilegal e clima, cada um pontuado probabilidade × impacto.",
overall:"Risco geral da reserva",
matrix:"Matriz de riscos",
reserve:"Nome da reserva",
threshold:"Limiar de alerta",
assess:"Avaliar e proteger",
alerts:"Alertas acima do limiar",
actions:"Ações de prevenção priorizadas",
probability:"Probabilidade",
impact:"Impacto",
risk:"risco",
factor_habitat:"Perda de habitat",
factor_invasoras:"Espécies invasoras",
factor_caca:"Caça ilegal",
factor_clima:"Estresse climático",
level_low:"Baixo",
level_medium:"Médio",
level_high:"Alto",
no_alerts:"Nenhum fator está acima do limiar de alerta. Continue monitorando.",
priority:"Prioridade",
monitored:"espécies monitoradas",
hectares:"ha",
disclaimer:"Avaliação apenas ilustrativa — não substitui a gestão ambiental oficial, levantamentos de campo nem órgãos de fiscalização.",
privacy:"100% local e privado em 127.0.0.1:10330. Nada sai desta máquina; sem conta, sem telemetria, sem CDN.",
error:"Não foi possível avaliar — confira os valores e tente de novo."
},
es:{
title:"Guardián de la Biodiversidad",
subtitle:"Una matriz local de riesgos de la reserva — hábitat, especies invasoras, caza furtiva y clima, cada uno puntuado probabilidad × impacto.",
overall:"Riesgo general de la reserva",
matrix:"Matriz de riesgos",
reserve:"Nombre de la reserva",
threshold:"Umbral de alerta",
assess:"Evaluar y proteger",
alerts:"Alertas sobre el umbral",
actions:"Acciones de prevención priorizadas",
probability:"Probabilidad",
impact:"Impacto",
risk:"riesgo",
factor_habitat:"Pérdida de hábitat",
factor_invasoras:"Especies invasoras",
factor_caca:"Caza furtiva",
factor_clima:"Estrés climático",
level_low:"Bajo",
level_medium:"Medio",
level_high:"Alto",
no_alerts:"Ningún factor supera el umbral de alerta. Siga monitoreando.",
priority:"Prioridad",
monitored:"especies monitoreadas",
hectares:"ha",
disclaimer:"Evaluación solo ilustrativa — no sustituye la gestión ambiental oficial, los estudios de campo ni los organismos de fiscalización.",
privacy:"100% local y privado en 127.0.0.1:10330. Nada sale de esta máquina; sin cuenta, sin telemetría, sin CDN.",
error:"No se pudo evaluar — revise los valores e inténtelo de nuevo."
}
};
const FACTORS=["habitat","invasoras","caca","clima"];
let lang=localStorage.getItem("ara1033-lang")||"en";
if(!I18N[lang])lang="en";
let last=null;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
const t=k=>I18N[lang][k]||k;
function buildMatrix(values){
 document.getElementById("matrix").innerHTML=FACTORS.map(f=>{
  const v=(values&&values[f])||{p:3,i:3,semaforo:"yellow",norm:36,nivel:"medium"};
  return '<article class="factor"><h3><span class="dot '+v.semaforo+'"></span>'+esc(t("factor_"+f))+'</h3>'+
  '<div class="score">'+v.norm+'<small style="font-size:15px;color:#a9bda6"> /100 · '+esc(t("level_"+v.nivel))+'</small></div>'+
  '<label><span>'+esc(t("probability"))+'</span><b id="'+f+'-p-val">'+v.p+'</b></label>'+
  '<input type="range" min="1" max="5" step="1" value="'+v.p+'" id="'+f+'-p">'+
  '<label><span>'+esc(t("impact"))+'</span><b id="'+f+'-i-val">'+v.i+'</b></label>'+
  '<input type="range" min="1" max="5" step="1" value="'+v.i+'" id="'+f+'-i"></article>';
 }).join("");
 FACTORS.forEach(f=>["p","i"].forEach(s=>{
  const el=document.getElementById(f+"-"+s);
  el.oninput=()=>document.getElementById(f+"-"+s+"-val").textContent=el.value;
 }));
}
function currentValues(){
 const v={};
 FACTORS.forEach(f=>{v[f]={p:+document.getElementById(f+"-p").value,i:+document.getElementById(f+"-i").value};});
 return v;
}
function render(d){
 last=d;
 const values={};
 d.fatores.forEach(f=>values[f.fator]={p:f.probabilidade,i:f.impacto,semaforo:f.semaforo,norm:f.risco_normalizado,nivel:f.nivel});
 buildMatrix(values);
 document.getElementById("overall").textContent=d.risco_geral;
 document.getElementById("overall-pill").innerHTML='<span class="pill '+d.semaforo_geral+'">'+esc(t("level_"+d.nivel_geral))+'</span>';
 document.getElementById("reserve-line").textContent=d.reserva+
  (d.area_ha?" · "+d.area_ha.toLocaleString()+" "+t("hectares"):"")+
  (d.especies_monitoradas?" · "+d.especies_monitoradas+" "+t("monitored"):"");
 document.getElementById("alerts").innerHTML=d.alertas.length?
  d.alertas.map(a=>'<div class="alert"><b>'+esc(t("factor_"+a.fator))+'</b> · '+a.risco_normalizado+'/100 ≥ '+a.limiar+'</div>').join(""):
  "<p>"+esc(t("no_alerts"))+"</p>";
 document.getElementById("actions").innerHTML=d.acoes_priorizadas.map(a=>
  "<li><span class=\"tag\">"+esc(t("priority"))+" "+a.prioridade+" · "+esc(t("factor_"+a.fator))+"</span> "+esc(a.acao)+"</li>").join("");
}
function applyLang(next){
 lang=next;localStorage.setItem("ara1033-lang",lang);
 document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.title="ARA 1033 — "+t("title");
 document.querySelectorAll("[data-i18n]").forEach(el=>el.textContent=t(el.dataset.i18n));
 document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(last)assess(false);else buildMatrix(null);
}
async function assess(showError=true){
 const v=currentValues();
 const body={reserva:document.getElementById("reserve").value||"Reserve",
  limiar_alerta:+document.getElementById("threshold").value};
 FACTORS.forEach(f=>{body[f+"_probabilidade"]=v[f].p;body[f+"_impacto"]=v[f].i;});
 try{
  const r=await fetch("/api/proteger?lang="+lang,{method:"POST",body:JSON.stringify(body)});
  const d=await r.json();
  if(!r.ok)throw new Error(d.erro||"error");
  document.getElementById("error").textContent="";
  render(d);
 }catch(e){if(showError)document.getElementById("error").textContent=t("error");}
}
document.querySelectorAll(".langs button").forEach(b=>b.onclick=()=>applyLang(b.dataset.lang));
document.getElementById("assess").onclick=()=>assess(true);
document.getElementById("threshold").oninput=e=>document.getElementById("threshold-val").textContent=e.target.value;
applyLang(lang);
fetch("/api/demo?lang="+lang).then(r=>r.json()).then(render).catch(()=>{});
</script></body></html>
"##;
