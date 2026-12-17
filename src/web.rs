//! Trilingual page for ARA 1283 (EN default, PT, ES). Lime automation board.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1283 — Meeting Assistant</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#365314,transparent),radial-gradient(760px 520px at 112% 108%,#1a2e05,transparent),#0a1206;color:#f2fbe4}
.wrap{max-width:1220px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(190,242,100,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#d9f99d;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#a3e635,#65a30d);color:#1a2e05}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#c4dd9b;max-width:760px;line-height:1.55}
.layout{display:grid;grid-template-columns:minmax(240px,320px) 1fr;gap:18px;margin-top:22px}
@media(max-width:860px){.layout{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(190,242,100,.22);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35)}
.step{display:flex;gap:14px;align-items:flex-start;padding:14px 0;border-bottom:1px dashed rgba(190,242,100,.25)}
.step:last-child{border-bottom:0}
.node{flex:none;width:38px;height:38px;border-radius:50%;display:grid;place-items:center;font-weight:900;background:linear-gradient(135deg,#bef264,#65a30d);color:#1a2e05;box-shadow:0 0 18px rgba(163,230,53,.55)}
.step b{display:block}.step span{color:#c4dd9b;font-size:14px;line-height:1.45}
.big{font-size:clamp(44px,7vw,72px);font-weight:900;line-height:1;color:#bef264}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:12px;margin-top:16px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(190,242,100,.2);border-radius:20px;padding:14px}
.kpi b{font-size:30px;display:block}.kpi span{color:#c4dd9b;font-size:12px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#a3e635;box-shadow:0 0 0 1px #a3e635 inset}
.cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:14px;margin-top:14px}
.col{background:rgba(0,0,0,.22);border:1px solid rgba(190,242,100,.18);border-radius:20px;padding:16px}
.col h3{margin:0 0 8px;color:#bef264}.col ul{margin:0;padding-left:18px;line-height:1.6}
.tag{display:inline-block;border-radius:999px;padding:2px 10px;font-size:12px;font-weight:800;background:#365314;color:#d9f99d}
.tag.bad{background:#7f1d1d;color:#fecaca}
pre{white-space:pre-wrap;background:#0d1807;border:1px solid rgba(190,242,100,.25);border-radius:16px;padding:14px;line-height:1.55}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(190,242,100,.3);background:#0d1807;color:#f2fbe4;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:900;background:linear-gradient(90deg,#a3e635,#65a30d);color:#1a2e05;cursor:pointer;margin-top:12px}
.note{color:#b7d18c;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1283</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="layout">
<aside class="card"><h2 data-i18n="pipeline"></h2>
<div class="step"><div class="node">1</div><div><b data-i18n="step1t"></b><span data-i18n="step1"></span></div></div>
<div class="step"><div class="node">2</div><div><b data-i18n="step2t"></b><span data-i18n="step2"></span></div></div>
<div class="step"><div class="node">3</div><div><b data-i18n="step3t"></b><span data-i18n="step3"></span></div></div>
<div class="step"><div class="node">4</div><div><b data-i18n="step4t"></b><span data-i18n="step4"></span></div></div>
<p class="note" data-i18n="savednote"></p></aside>
<main>
<section class="card"><span data-i18n="annualsaved"></span><div class="big"><span id="annual">–</span><span style="font-size:22px"> min</span></div>
<div class="kpis">
<div class="kpi"><span data-i18n="decisions"></span><b id="k-dec">–</b></div>
<div class="kpi"><span data-i18n="actions"></span><b id="k-act">–</b></div>
<div class="kpi"><span data-i18n="overdue"></span><b id="k-over">–</b></div>
<div class="kpi"><span data-i18n="readiness"></span><b id="k-ready">–</b></div></div>
<h2 data-i18n="board"></h2><div id="rows"></div></section>
<section class="card" style="margin-top:18px"><h2><span data-i18n="minutes"></span> — <span id="mname">–</span></h2>
<div class="cols">
<div class="col"><h3 data-i18n="decisions"></h3><ul id="c-dec"></ul></div>
<div class="col"><h3 data-i18n="actions"></h3><ul id="c-act"></ul></div>
<div class="col"><h3 data-i18n="questions"></h3><ul id="c-q"></ul></div>
<div class="col"><h3 data-i18n="risks"></h3><ul id="c-risk"></ul></div></div>
<h3 data-i18n="checklist"></h3><ul id="c-check"></ul>
<h3 data-i18n="followup"></h3><pre id="c-follow"></pre></section>
</main></div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Meeting Assistant",subtitle:"Automates the repetitive tail of meetings: raw notes become structured minutes, owned actions with due dates, a preparation checklist and a follow-up draft — private and offline.",pipeline:"Automation pipeline",step1t:"Capture",step1:"Paste notes with DECISION:, ACTION: @owner … by YYYY-MM-DD, RISK: and questions.",step2t:"Extract",step2:"Decisions, actions, questions and risks are separated automatically.",step3t:"Assign",step3:"Owners, due dates, overdue flags and missing pieces are checked.",step4t:"Send",step4:"A follow-up draft and checklist are ready to copy.",savednote:"Saved minutes are an estimate: 12 min of drafting + 4 per action + 3 per decision + 2 per question, per occurrence.",peryear:"min/yr",annualsaved:"Repetitive minutes automated per year",decisions:"Decisions",actions:"Actions",overdue:"Overdue",readiness:"Mean readiness",board:"Meetings by annual automation",minutes:"Structured minutes",questions:"Open questions",risks:"Risks",checklist:"Automation checklist",followup:"Follow-up draft",try:"Automate your meetings",tryhint:"Paste JSON like the example ({meetings:[...]}) with agenda and notes lines, then run locally.",run:"Automate",limits:"Honest limits: a local organizer that reads the prefixes you write. It does not record, transcribe or send anything, and it does not replace human judgment about what was actually agreed.",ok:"Minutes updated.",err:"Invalid JSON or meetings.",ready:"ready",almost:"almost",unprepared:"unprepared",nodue:"no due date",weekly:"weekly",biweekly:"biweekly",monthly:"monthly",once:"once",write_agenda:"Write an agenda before inviting",trim_invite_list:"Trim the invite list (over 12 people)",shorten_duration:"Shorten the meeting (over 60 min)",assign_owners:"Assign owners to unassigned actions",set_due_dates:"Set due dates on actions without one",chase_overdue:"Chase overdue actions",send_minutes:"Send the structured minutes",schedule_follow_up:"Schedule the follow-up"},
pt:{title:"Assistente de Reuniões",subtitle:"Automatiza a cauda repetitiva das reuniões: notas brutas viram ata estruturada, ações com dono e prazo, checklist de preparação e rascunho de follow-up — privado e offline.",pipeline:"Esteira de automação",step1t:"Capturar",step1:"Cole notas com DECISION:, ACTION: @dono … by AAAA-MM-DD, RISK: e perguntas.",step2t:"Extrair",step2:"Decisões, ações, perguntas e riscos são separados automaticamente.",step3t:"Atribuir",step3:"Donos, prazos, atrasos e pendências são conferidos.",step4t:"Enviar",step4:"Rascunho de follow-up e checklist prontos para copiar.",savednote:"Minutos economizados são estimativa: 12 min de redação + 4 por ação + 3 por decisão + 2 por pergunta, por ocorrência.",peryear:"min/ano",annualsaved:"Minutos repetitivos automatizados por ano",decisions:"Decisões",actions:"Ações",overdue:"Atrasadas",readiness:"Preparo médio",board:"Reuniões por automação anual",minutes:"Ata estruturada",questions:"Perguntas abertas",risks:"Riscos",checklist:"Checklist de automação",followup:"Rascunho de follow-up",try:"Automatize suas reuniões",tryhint:"Cole JSON como o exemplo ({meetings:[...]}) com pauta e linhas de notas e rode localmente.",run:"Automatizar",limits:"Limites honestos: organizador local que lê os prefixos que você escreve. Não grava, não transcreve e não envia nada, e não substitui o julgamento humano sobre o que foi realmente combinado.",ok:"Ata atualizada.",err:"JSON ou reuniões inválidas.",ready:"pronta",almost:"quase",unprepared:"despreparada",nodue:"sem prazo",weekly:"semanal",biweekly:"quinzenal",monthly:"mensal",once:"única",write_agenda:"Escrever pauta antes de convidar",trim_invite_list:"Enxugar a lista de convidados (mais de 12)",shorten_duration:"Encurtar a reunião (mais de 60 min)",assign_owners:"Atribuir donos às ações sem dono",set_due_dates:"Definir prazos nas ações sem prazo",chase_overdue:"Cobrar ações atrasadas",send_minutes:"Enviar a ata estruturada",schedule_follow_up:"Agendar o follow-up"},
es:{title:"Asistente de Reuniones",subtitle:"Automatiza la cola repetitiva de las reuniones: las notas crudas se convierten en acta estructurada, acciones con responsable y fecha, lista de preparación y borrador de seguimiento — privado y sin conexión.",pipeline:"Cadena de automatización",step1t:"Capturar",step1:"Pega notas con DECISION:, ACTION: @responsable … by AAAA-MM-DD, RISK: y preguntas.",step2t:"Extraer",step2:"Decisiones, acciones, preguntas y riesgos se separan automáticamente.",step3t:"Asignar",step3:"Responsables, fechas, atrasos y pendientes se revisan.",step4t:"Enviar",step4:"Borrador de seguimiento y lista listos para copiar.",savednote:"Los minutos ahorrados son una estimación: 12 min de redacción + 4 por acción + 3 por decisión + 2 por pregunta, por ocurrencia.",peryear:"min/año",annualsaved:"Minutos repetitivos automatizados por año",decisions:"Decisiones",actions:"Acciones",overdue:"Atrasadas",readiness:"Preparación media",board:"Reuniones por automatización anual",minutes:"Acta estructurada",questions:"Preguntas abiertas",risks:"Riesgos",checklist:"Lista de automatización",followup:"Borrador de seguimiento",try:"Automatiza tus reuniones",tryhint:"Pega JSON como el ejemplo ({meetings:[...]}) con agenda y líneas de notas y ejecútalo localmente.",run:"Automatizar",limits:"Límites honestos: organizador local que lee los prefijos que escribes. No graba, no transcribe ni envía nada, y no sustituye el juicio humano sobre lo realmente acordado.",ok:"Acta actualizada.",err:"JSON o reuniones no válidas.",ready:"lista",almost:"casi",unprepared:"sin preparar",nodue:"sin fecha",weekly:"semanal",biweekly:"quincenal",monthly:"mensual",once:"única",write_agenda:"Escribir agenda antes de invitar",trim_invite_list:"Recortar la lista de invitados (más de 12)",shorten_duration:"Acortar la reunión (más de 60 min)",assign_owners:"Asignar responsables a acciones sin dueño",set_due_dates:"Poner fechas a las acciones sin fecha",chase_overdue:"Reclamar acciones atrasadas",send_minutes:"Enviar el acta estructurada",schedule_follow_up:"Programar el seguimiento"}};
let lang=localStorage.getItem("ara1283-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function list(id,items){document.getElementById(id).innerHTML=items.length?items.map(x=>"<li>"+x+"</li>").join(""):"<li>—</li>";}
function render(){const t=I18N[lang],r=data.reports[sel];
 document.getElementById("annual").textContent=data.annual_saved_min;
 document.getElementById("k-dec").textContent=data.total_decisions;
 document.getElementById("k-act").textContent=data.total_actions;
 document.getElementById("k-over").textContent=data.overdue_actions;
 document.getElementById("k-ready").textContent=data.mean_readiness;
 document.getElementById("rows").innerHTML=data.reports.map((m,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+esc(m.title)+'</strong><span>'+t[m.recurrence]+' · '+m.participants+'p · '+m.duration_min+' min · '+t.readiness+' '+m.readiness+' ('+t[m.readiness_level]+') · '+m.annual_saved_min+' '+t.peryear+'</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 document.getElementById("mname").textContent=r.title;
 list("c-dec",r.decisions.map(esc));
 list("c-act",r.actions.map(a=>"<strong>@"+esc(a.owner)+"</strong> "+esc(a.task)+' <span class="tag'+(a.overdue?" bad":"")+'">'+(a.due||t.nodue)+(a.overdue?" · "+t.overdue:"")+"</span>"));
 list("c-q",r.questions.map(esc));
 list("c-risk",r.risks.map(esc));
 list("c-check",r.checklist.map(c=>esc(t[c])));
 document.getElementById("c-follow").textContent=r.follow_up;}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1283-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/automate",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({meetings:[{title:"Weekly product sync",participants:6,duration_min:45,recurrence:"weekly",agenda:["Roadmap","Metrics"],notes:["DECISION: ship v2","ACTION: @ana write notes by 2026-12-19","Who owns invites?"]}]},null,2);
apply();
</script></body></html>
"#;
