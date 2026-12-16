//! Servidor local 127.0.0.1:8350 + página do mapa de pergaminho.
use crate::nucleo::{analisar_mapa, distancia_rota_km, gerar_svg, mapa_demo};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 8350;

pub fn pagina() -> String {
    let demo = r#"{
  "titulo": "Vila do Farol",
  "pontos": [
    {"nome": "Praça da Matriz", "x": 22, "y": 38, "tipo": "marco"},
    {"nome": "Mercado Velho", "x": 38, "y": 55, "tipo": "comida"},
    {"nome": "Ponte de Pedra", "x": 55, "y": 68, "tipo": "agua"},
    {"nome": "Mirante do Vento", "x": 72, "y": 30, "tipo": "mirante"},
    {"nome": "Farol", "x": 88, "y": 18, "tipo": "marco"}
  ],
  "rota": ["Praça da Matriz", "Mercado Velho", "Ponte de Pedra", "Mirante do Vento", "Farol"]
}"#;
    format!(
        r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 835 — Mapas Ilustrados</title>
<style>
  body{{margin:0;background:#3d2c17;font-family:Georgia,'Times New Roman',serif;color:#4c3a17}}
  .mesa{{max-width:1080px;margin:0 auto;padding:28px 18px 48px}}
  .pergaminho{{background:#f3e5bd;border:3px solid #8a6a35;box-shadow:0 18px 40px #0009, inset 0 0 90px #d9bd7f;
    padding:26px 34px;position:relative}}
  .pergaminho:before,.pergaminho:after{{content:"";position:absolute;top:0;bottom:0;width:26px;
    background:repeating-linear-gradient(90deg,#c9a86a 0 4px,#a9824a 4px 8px)}}
  .pergaminho:before{{left:0;border-right:2px solid #8a6a35}}
  .pergaminho:after{{right:0;border-left:2px solid #8a6a35}}
  h1{{text-align:center;letter-spacing:3px;margin:4px 0 2px;font-size:30px}}
  .sub{{text-align:center;font-style:italic;color:#7a5c28;margin:0 0 18px}}
  .colunas{{display:grid;grid-template-columns:320px 1fr;gap:22px}}
  @media(max-width:820px){{.colunas{{grid-template-columns:1fr}}}}
  label{{font-variant:small-caps;letter-spacing:1px;font-weight:bold}}
  textarea{{width:100%;height:300px;background:#fbf3d8;border:1px solid #b08d4f;color:#4c3a17;
    font-family:ui-monospace,monospace;font-size:12px;padding:10px;box-sizing:border-box}}
  button{{background:#b23a2e;color:#fff8e6;border:2px solid #7c271e;padding:10px 18px;font-family:Georgia,serif;
    font-size:16px;cursor:pointer;width:100%;margin-top:10px}}
  button:hover{{background:#c94a3c}}
  #mapa svg{{width:100%;height:auto;display:block}}
  #aviso{{color:#b23a2e;font-style:italic;min-height:20px}}
  .rodape{{text-align:center;color:#cbb27e;font-style:italic;margin-top:16px}}
</style></head><body>
<div class="mesa"><div class="pergaminho">
  <h1>✦ MAPAS ILUSTRADOS ✦</h1>
  <p class="sub">ARA 835 · desenhe cidades, mundos e trilhas — tudo nesta máquina, sem nuvem</p>
  <div class="colunas">
    <div>
      <label for="json">Pontos de interesse (JSON)</label>
      <textarea id="json">{demo}</textarea>
      <button id="desenhar">Desenrolar o mapa</button>
      <p id="aviso"></p>
      <p>x/y vão de 0 a 100. Tipos: marco, agua, natureza, comida,
      hospedagem, mirante. A rota vira a trilha tracejada vermelha.</p>
    </div>
    <div id="mapa"><p style="font-style:italic">O mapa aparece aqui, com rio, ruas de terra,
    alfinetes numerados, legenda e rosa dos ventos.</p></div>
  </div>
</div>
<p class="rodape">127.0.0.1:8350 · nenhum dado sai daqui</p></div>
<script>
const caixa=document.getElementById('mapa'),aviso=document.getElementById('aviso');
async function desenhar(){{
  aviso.textContent='';
  const r=await fetch('/api/mapa',{{method:'POST',headers:{{'Content-Type':'application/json'}},
    body:document.getElementById('json').value}});
  const texto=await r.text();
  if(r.ok){{caixa.innerHTML=texto;}}else{{aviso.textContent=texto;}}
}}
document.getElementById('desenhar').addEventListener('click',desenhar);
desenhar();
</script></body></html>"##
    )
}

/// (status, content-type, corpo) — puro, para testar sem rede.
pub fn tratar(metodo: &str, rota: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, rota) {
        ("GET", "/") => (200, "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            200,
            "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara835\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => {
            let m = mapa_demo();
            (
                200,
                "application/json",
                format!(
                    "{{\"titulo\":\"{}\",\"pontos\":{},\"paradas_rota\":{},\"distancia_km\":{:.2}}}",
                    m.titulo,
                    m.pontos.len(),
                    m.rota.len(),
                    distancia_rota_km(&m)
                ),
            )
        }
        ("POST", "/api/mapa") => match analisar_mapa(corpo) {
            Ok(m) => (200, "image/svg+xml", gerar_svg(&m)),
            Err(e) => (400, "application/json", format!("{{\"erro\":\"{}\"}}", e.replace('"', "'"))),
        },
        _ => (404, "application/json", "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

pub fn servir() -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 835 Mapas Ilustrados em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(mut fluxo) = fluxo {
            std::thread::spawn(move || {
                let mut buf = [0u8; 65536];
                let n = fluxo.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let mut partes = req.splitn(2, "\r\n\r\n");
                let cabeca = partes.next().unwrap_or("");
                let corpo = partes.next().unwrap_or("");
                let mut linha = cabeca.split_whitespace();
                let metodo = linha.next().unwrap_or("GET");
                let rota = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");
                let (status, tipo, resposta) = tratar(metodo, rota, corpo);
                let razao = match status { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
                let _ = write!(
                    fluxo,
                    "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resposta}",
                    resposta.len()
                );
            });
        }
    }
    Ok(())
}
