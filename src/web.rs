//! Página do ARA 274: azul profundo, verde/amarelo discretos, faixa de fusos.
pub const PAGINA: &str = r##"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 274 · Diáspora Conectada</title>
<style>
:root{--fundo:#04101f;--vidro:rgba(10,38,71,.58);--borda:rgba(110,170,235,.26);
--texto:#eaf4ff;--suave:#93b4d8;--verde:#2fbf71;--amarelo:#ffd23f;--azul:#3d9bff}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:var(--texto);
background:radial-gradient(900px 480px at 90% -10%,#0d3a6e 0,transparent 60%),
radial-gradient(650px 400px at -10% 115%,#06351f 0,transparent 55%),var(--fundo);min-height:100vh}
header{display:flex;justify-content:space-between;align-items:center;padding:22px 34px;flex-wrap:wrap;gap:14px}
h1{margin:0;font-size:30px;letter-spacing:-.5px}h1 .v{color:var(--verde)}h1 .a{color:var(--amarelo)}
.sub{color:var(--suave);margin-top:4px}
nav{display:flex;gap:8px}nav button{background:var(--vidro);color:var(--suave);border:1px solid var(--borda);
padding:9px 18px;border-radius:999px;cursor:pointer;font-size:14px}
nav button.ativo{background:var(--verde);color:#03240f;font-weight:700;border-color:var(--verde)}
main{display:grid;grid-template-columns:1.5fr 1fr;gap:20px;padding:6px 34px 34px}
@media(max-width:900px){main{grid-template-columns:1fr}}
.cartao{background:var(--vidro);border:1px solid var(--borda);border-radius:24px;padding:22px;
backdrop-filter:blur(14px);box-shadow:0 18px 50px rgba(0,0,0,.45)}
.numeros{display:grid;grid-template-columns:repeat(3,1fr);gap:14px;margin-bottom:18px}
.numero b{font-size:44px;display:block;line-height:1}.numero small{color:var(--suave)}
.numero:nth-child(2) b{color:var(--verde)}.numero:nth-child(3) b{color:var(--amarelo)}
.fusos{display:grid;grid-template-columns:repeat(24,1fr);gap:3px;margin:14px 0 6px}
.fusos div{height:34px;border-radius:6px;background:#0a2c52;position:relative}
.fusos div.dia{background:linear-gradient(180deg,#ffd23f,#f5a623)}
.fusos div.noite{background:#061a33}
.legenda{display:flex;justify-content:space-between;color:var(--suave);font-size:12px}
.linha{display:flex;justify-content:space-between;gap:10px;padding:11px 0;border-bottom:1px dashed var(--borda)}
.pontos{color:var(--amarelo);font-weight:800;font-size:20px;white-space:nowrap}
.pilula{display:inline-block;background:rgba(47,191,113,.13);color:var(--verde);
border:1px solid rgba(47,191,113,.4);border-radius:999px;padding:2px 10px;font-size:12px;margin:2px 2px 0 0}
textarea{width:100%;min-height:120px;background:rgba(3,14,28,.75);color:var(--texto);
border:1px solid var(--borda);border-radius:16px;padding:12px;font-family:ui-monospace,monospace;font-size:12px}
button.acao{background:linear-gradient(90deg,var(--verde),#1e9e57);color:#03240f;border:0;font-weight:800;
padding:12px 22px;border-radius:999px;cursor:pointer;margin-top:12px}
pre{white-space:pre-wrap;color:var(--suave);font-size:12px;max-height:280px;overflow:auto}
.rodape{color:var(--suave);padding:0 34px 26px;font-size:13px}
</style></head><body>
<header><div><h1>ARA 274 · Diáspora <span class="v">Cone</span><span class="a">ctada</span></h1>
<div class="sub">Vínculos de quem vive fora do país — fusos, rituais e a terra natal por perto.</div></div>
<nav><button class="ativo">Fusos</button><button>Rituais</button><button>Vínculos</button></nav></header>
<main>
<section class="cartao">
<div class="numeros">
<div class="numero"><b id="n-membros">6</b><small>membros fictícios</small></div>
<div class="numero"><b id="n-paises">5</b><small>países de residência</small></div>
<div class="numero"><b id="n-rituais">–</b><small>rituais mapeados</small></div></div>
<p class="sub">Faixa de fusos (UTC): amarelo = dia na terra natal (9h–21h no Brasil, UTC−3).
Ligue quando os dois lados estão acordados.</p>
<div class="fusos" id="fusos"></div>
<div class="legenda"><span>00h UTC</span><span>06h</span><span>12h</span><span>18h</span><span>23h</span></div>
<h2>Janelas de ligação</h2><div id="painel"></div>
</section>
<section class="cartao"><h2>Rituais com a terra natal</h2><div id="rituais"></div>
<h2>Sua comunidade</h2>
<p class="sub">Cole um JSON <code>{"fuso_origem":-3,"membros":[...]}</code>. Segredos em
campos livres são mascarados; nada sai da máquina.</p>
<textarea id="entrada">{"fuso_origem":-3,"membros":[{"nome":"Ana","pais_atual":"Espanha","cidade_atual":"Madri","origem":"Brasil","fuso":1,"interesses":["forró"],"rituais":[{"nome":"Aniversário da mãe","mes":12,"dia":20}]}]}</textarea>
<button class="acao" id="analisar">Mapear vínculos</button><pre id="saida"></pre></section>
</main>
<p class="rodape">127.0.0.1:2740 · simulação local rotulada · nenhum contato externo é feito pela ferramenta.</p>
<script>
const fusos=document.getElementById("fusos");
for(let h=0;h<24;h++){const origem=((h-3)%24+24)%24;const d=document.createElement("div");
 d.className=(origem>=9&&origem<=21)?"dia":"noite";d.title=h+"h UTC = "+origem+"h no Brasil";fusos.appendChild(d);}
fetch("/api/demo").then(r=>r.json()).then(d=>{
 document.getElementById("n-membros").textContent=d.total_membros;
 document.getElementById("n-paises").textContent=d.total_paises;
 document.getElementById("n-rituais").textContent=d.rituais_proximos.length;
 document.getElementById("painel").innerHTML=d.painel.map(m=>
  `<div class="linha"><div><b>${m.nome}</b> <span class="sub">${m.onde}</span><br>`+
  m.interesses.map(i=>`<span class="pilula">${i}</span>`).join("")+
  `</div><div class="pontos">${m.ligar_entre_local}</div></div>`).join("");
 document.getElementById("rituais").innerHTML=d.rituais_proximos.slice(0,6).map(r=>
  `<div class="linha"><div><b>${r.ritual}</b><br><span class="sub">${r.membro} · ${r.data}</span></div>`+
  `<div class="pontos">${r.faltam_dias}d</div></div>`).join("");
});
document.getElementById("analisar").onclick=async()=>{
 const saida=document.getElementById("saida");
 try{const r=await fetch("/api/vinculos",{method:"POST",headers:{"Content-Type":"application/json"},
  body:document.getElementById("entrada").value});
  saida.textContent=JSON.stringify(await r.json(),null,2);}
 catch(e){saida.textContent="erro: "+e;}};
</script></body></html>
"##;
