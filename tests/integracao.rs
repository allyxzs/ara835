use ara835::grafico::gerar_grafico;
use ara835::nucleo::{analisar_mapa, distancia_rota_km, gerar_svg, mapa_demo, resumo, trechos};
use ara835::web::tratar;

const JSON: &str = r#"{"titulo":"Trilha do Rio","pontos":[
 {"nome":"Início","x":10,"y":80,"tipo":"marco"},
 {"nome":"Cachoeira","x":50,"y":40,"tipo":"agua"},
 {"nome":"Topo","x":90,"y":15,"tipo":"mirante"}],
 "rota":["Início","Cachoeira","Topo"]}"#;

#[test]
fn analisa_json_com_rota() {
    let m = analisar_mapa(JSON).unwrap();
    assert_eq!(m.titulo, "Trilha do Rio");
    assert_eq!(m.pontos.len(), 3);
    assert_eq!(m.rota.len(), 3);
    assert_eq!(trechos(&m).len(), 2);
    assert!(distancia_rota_km(&m) > 0.0);
}

#[test]
fn rejeita_ponto_fora_do_mapa() {
    let ruim = JSON.replace("\"x\":10", "\"x\":140");
    assert!(analisar_mapa(&ruim).unwrap_err().contains("fora do mapa"));
}

#[test]
fn rejeita_rota_desconhecida_e_duplicado() {
    assert!(analisar_mapa(&JSON.replace("\"Topo\"]", "\"Nada\"]")).is_err());
    assert!(analisar_mapa(&JSON.replace("\"Cachoeira\"", "\"Início\"")).is_err());
}

#[test]
fn svg_tem_legenda_rosa_e_trilha() {
    let svg = gerar_svg(&analisar_mapa(JSON).unwrap());
    assert!(svg.contains("LEGENDA"));
    assert!(svg.contains("trilha sugerida"));
    assert!(svg.contains(">N<"));
    assert!(svg.contains("TRILHA DO RIO"));
    assert!(svg.contains("Cachoeira"));
}

#[test]
fn svg_e_demo_sao_deterministicos() {
    assert_eq!(gerar_svg(&mapa_demo()), gerar_svg(&mapa_demo()));
    assert_eq!(gerar_grafico(), gerar_grafico());
    assert!(resumo(&mapa_demo()).contains("Vila do Farol"));
    assert!(gerar_grafico().contains("km por trecho"));
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let (st, _, corpo) = tratar("GET", "/api/health", "");
    assert_eq!(st, 200);
    assert!(corpo.contains("\"agente\":\"ara835\""));
    assert!(corpo.contains("\"porta\":8350"));
    let (st, _, corpo) = tratar("GET", "/api/demo", "");
    assert_eq!(st, 200);
    assert!(corpo.contains("Vila do Farol"));
    let (st, tipo, corpo) = tratar("POST", "/api/mapa", JSON);
    assert_eq!(st, 200);
    assert_eq!(tipo, "image/svg+xml");
    assert!(corpo.starts_with("<svg"));
    let (st, _, _) = tratar("POST", "/api/mapa", "{}");
    assert_eq!(st, 400);
    let (st, _, corpo) = tratar("GET", "/", "");
    assert_eq!(st, 200);
    assert!(corpo.contains("MAPAS ILUSTRADOS"));
    assert_eq!(tratar("GET", "/nada", "").0, 404);
}
