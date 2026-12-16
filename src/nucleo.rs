//! Núcleo do ARA 835 — Mapas Ilustrados.
//! Gera um mapa SVG desenhado (pergaminho, rio, ruas, trilha, marcos,
//! legenda e rosa dos ventos) a partir de pontos de interesse em JSON.
//! Só biblioteca padrão, tudo local e determinístico.

#[derive(Debug, Clone, PartialEq)]
pub struct Ponto {
    pub nome: String,
    pub x: f64, // 0..=100 (oeste -> leste)
    pub y: f64, // 0..=100 (norte -> sul)
    pub tipo: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mapa {
    pub titulo: String,
    pub pontos: Vec<Ponto>,
    pub rota: Vec<String>,
}

/// Escala do mapa ilustrado: 100 unidades de largura = 12 km.
pub const KM_POR_UNIDADE: f64 = 0.12;

pub fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn extrair_string(trecho: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{}\"", chave);
    let inicio = trecho.find(&padrao)? + padrao.len();
    let resto = &trecho[inicio..];
    let abre = resto.find('"')? + 1;
    let mut saida = String::new();
    let mut chars = resto[abre..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(prox) = chars.next() {
                    saida.push(match prox {
                        'n' => '\n',
                        't' => '\t',
                        outro => outro,
                    });
                }
            }
            '"' => return Some(saida),
            outro => saida.push(outro),
        }
    }
    None
}

fn extrair_numero(trecho: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{}\"", chave);
    let inicio = trecho.find(&padrao)? + padrao.len();
    let resto = trecho[inicio..].trim_start_matches(|c| c == ':' || c == ' ' || c == '\t');
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

/// Lê o JSON do mapa:
/// {"titulo":"...","pontos":[{"nome":"Praça","x":20,"y":30,"tipo":"marco"}],
///  "rota":["Praça","Farol"]}
pub fn analisar_mapa(json: &str) -> Result<Mapa, String> {
    let titulo = extrair_string(json, "titulo")
        .filter(|t| !t.trim().is_empty())
        .ok_or("campo \"titulo\" ausente ou vazio")?;

    let ini_pontos = json.find("\"pontos\"").ok_or("campo \"pontos\" ausente")?;
    let abre = json[ini_pontos..].find('[').ok_or("\"pontos\" deve ser uma lista")? + ini_pontos;
    let fecha = json[abre..].find(']').ok_or("lista \"pontos\" sem fechar")? + abre;
    let lista = &json[abre..=fecha];

    let mut pontos = Vec::new();
    let mut resto = lista;
    while let Some(a) = resto.find('{') {
        let f = resto[a..].find('}').ok_or("objeto de ponto sem fechar")? + a;
        let obj = &resto[a..=f];
        let nome = extrair_string(obj, "nome").ok_or("ponto sem \"nome\"")?;
        let x = extrair_numero(obj, "x").ok_or("ponto sem \"x\"")?;
        let y = extrair_numero(obj, "y").ok_or("ponto sem \"y\"")?;
        let tipo = extrair_string(obj, "tipo").unwrap_or_else(|| "marco".to_string());
        if !(0.0..=100.0).contains(&x) || !(0.0..=100.0).contains(&y) {
            return Err(format!("ponto \"{}\" fora do mapa (x/y entre 0 e 100)", nome));
        }
        if pontos.iter().any(|p: &Ponto| p.nome == nome) {
            return Err(format!("ponto duplicado: \"{}\"", nome));
        }
        pontos.push(Ponto { nome, x, y, tipo });
        resto = &resto[f + 1..];
    }
    if pontos.len() < 2 {
        return Err("o mapa precisa de pelo menos 2 pontos".to_string());
    }

    let mut rota = Vec::new();
    if let Some(ini_rota) = json.find("\"rota\"") {
        if let Some(a) = json[ini_rota..].find('[') {
            let a = a + ini_rota;
            if let Some(f) = json[a..].find(']') {
                let trecho = &json[a..a + f];
                let mut resto = trecho;
                while let Some(q) = resto.find('"') {
                    let depois = &resto[q + 1..];
                    match depois.find('"') {
                        Some(fim) => {
                            rota.push(depois[..fim].to_string());
                            resto = &depois[fim + 1..];
                        }
                        None => break,
                    }
                }
            }
        }
    }
    for nome in &rota {
        if !pontos.iter().any(|p| &p.nome == nome) {
            return Err(format!("rota cita ponto desconhecido: \"{}\"", nome));
        }
    }
    Ok(Mapa { titulo, pontos, rota })
}

pub fn ponto<'a>(mapa: &'a Mapa, nome: &str) -> Option<&'a Ponto> {
    mapa.pontos.iter().find(|p| p.nome == nome)
}

/// Trechos da rota com distância em km (escala ilustrada).
pub fn trechos(mapa: &Mapa) -> Vec<(String, String, f64)> {
    let mut saida = Vec::new();
    for par in mapa.rota.windows(2) {
        if let (Some(a), Some(b)) = (ponto(mapa, &par[0]), ponto(mapa, &par[1])) {
            let d = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt() * KM_POR_UNIDADE;
            saida.push((par[0].clone(), par[1].clone(), (d * 100.0).round() / 100.0));
        }
    }
    saida
}

pub fn distancia_rota_km(mapa: &Mapa) -> f64 {
    let total: f64 = trechos(mapa).iter().map(|t| t.2).sum();
    (total * 100.0).round() / 100.0
}

fn semente(titulo: &str) -> u64 {
    titulo.bytes().fold(0x9e3779b97f4a7c15u64, |acc, b| {
        acc.wrapping_mul(1099511628211) ^ b as u64
    })
}

fn icone_tipo(tipo: &str) -> &'static str {
    match tipo {
        "agua" => "≈",
        "natureza" => "♣",
        "comida" => "✿",
        "hospedagem" => "⌂",
        "mirante" => "▲",
        _ => "★",
    }
}

/// Desenha o mapa ilustrado em SVG (900×620), determinístico.
pub fn gerar_svg(mapa: &Mapa) -> String {
    let (larg, alt) = (900.0f64, 620.0f64);
    let (mx, my, mw, mh) = (60.0f64, 90.0f64, 780.0f64, 440.0f64);
    let px = |x: f64| mx + x / 100.0 * mw;
    let py = |y: f64| my + y / 100.0 * mh;
    let sem = semente(&mapa.titulo);

    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{larg}\" height=\"{alt}\" viewBox=\"0 0 {larg} {alt}\">\n"
    ));
    // pergaminho
    s.push_str("<rect width=\"900\" height=\"620\" fill=\"#e8d5a8\"/>\n");
    s.push_str("<rect x=\"18\" y=\"18\" width=\"864\" height=\"584\" fill=\"#f3e5bd\" stroke=\"#8a6a35\" stroke-width=\"3\"/>\n");
    s.push_str("<rect x=\"30\" y=\"30\" width=\"840\" height=\"560\" fill=\"none\" stroke=\"#b08d4f\" stroke-dasharray=\"6 5\"/>\n");
    // manchas do papel (determinísticas)
    for i in 0..14u64 {
        let v = sem.wrapping_mul(31 + i * 17) >> 8;
        let (cx, cy, r) = (60.0 + (v % 780) as f64, 60.0 + ((v >> 12) % 500) as f64, 18.0 + (v % 40) as f64);
        s.push_str(&format!("<circle cx=\"{cx:.0}\" cy=\"{cy:.0}\" r=\"{r:.0}\" fill=\"#dcc084\" opacity=\"0.35\"/>\n"));
    }
    // colinas ao fundo
    for i in 0..6 {
        let cx = 120.0 + i as f64 * 140.0;
        s.push_str(&format!("<path d=\"M {:.0} 150 Q {:.0} 92 {:.0} 150\" fill=\"none\" stroke=\"#9a7b45\" stroke-width=\"2\"/>\n", cx - 70.0, cx, cx + 70.0));
    }
    // rio sinuoso
    let fase = (sem % 60) as f64;
    let mut rio = String::from("M 60 470");
    for i in 1..=10 {
        let x = 60.0 + i as f64 * 78.0;
        let y = 470.0 + ((i as f64 * 1.7 + fase).sin() * 34.0);
        rio.push_str(&format!(" Q {:.0} {:.0} {:.0} {:.0}", x - 39.0, y - 40.0, x, y));
    }
    s.push_str(&format!("<path d=\"{rio}\" fill=\"none\" stroke=\"#5b8fa8\" stroke-width=\"13\" stroke-linecap=\"round\" opacity=\"0.75\"/>\n"));
    s.push_str(&format!("<path d=\"{rio}\" fill=\"none\" stroke=\"#a9cbda\" stroke-width=\"4\" stroke-linecap=\"round\" stroke-dasharray=\"14 10\"/>\n"));
    // ruas / caminhos de terra
    for i in 0..5 {
        let y = 170.0 + i as f64 * 78.0;
        s.push_str(&format!("<path d=\"M 70 {y:.0} Q 450 {:.0} 830 {y:.0}\" fill=\"none\" stroke=\"#c9a86a\" stroke-width=\"5\" stroke-dasharray=\"2 7\" stroke-linecap=\"round\"/>\n", y + 26.0));
    }
    for i in 0..6 {
        let x = 150.0 + i as f64 * 125.0;
        s.push_str(&format!("<path d=\"M {x:.0} 120 Q {:.0} 320 {x:.0} 520\" fill=\"none\" stroke=\"#c9a86a\" stroke-width=\"5\" stroke-dasharray=\"2 7\" stroke-linecap=\"round\"/>\n", x + 30.0));
    }
    // arvoredos
    for i in 0..18u64 {
        let v = sem.wrapping_mul(97 + i * 41) >> 6;
        let (cx, cy) = (90.0 + (v % 720) as f64, 140.0 + ((v >> 11) % 360) as f64);
        s.push_str(&format!("<path d=\"M {cx:.0} {cy:.0} l 7 -16 l 7 16 z M {:.0} {cy:.0} v 7\" fill=\"#7d9b57\" stroke=\"#5c743e\"/>\n", cx + 7.0));
    }
    // rota destacada
    if mapa.rota.len() >= 2 {
        let pontos_rota: Vec<String> = mapa
            .rota
            .iter()
            .filter_map(|n| ponto(mapa, n))
            .map(|p| format!("{:.0},{:.0}", px(p.x), py(p.y)))
            .collect();
        s.push_str(&format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"#b23a2e\" stroke-width=\"4\" stroke-dasharray=\"11 7\" stroke-linecap=\"round\"/>\n",
            pontos_rota.join(" ")
        ));
    }
    // alfinetes numerados + rótulos
    for (i, p) in mapa.pontos.iter().enumerate() {
        let (cx, cy) = (px(p.x), py(p.y));
        s.push_str(&format!("<line x1=\"{cx:.0}\" y1=\"{cy:.0}\" x2=\"{cx:.0}\" y2=\"{:.0}\" stroke=\"#6e5426\" stroke-width=\"2\"/>\n", cy - 24.0));
        s.push_str(&format!("<circle cx=\"{cx:.0}\" cy=\"{:.0}\" r=\"13\" fill=\"#b23a2e\" stroke=\"#f3e5bd\" stroke-width=\"2.5\"/>\n", cy - 32.0));
        s.push_str(&format!("<text x=\"{cx:.0}\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"13\" font-weight=\"bold\" fill=\"#fff8e6\" text-anchor=\"middle\">{}</text>\n", cy - 27.0, i + 1));
        s.push_str(&format!("<text x=\"{cx:.0}\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"15\" font-style=\"italic\" fill=\"#4c3a17\" text-anchor=\"middle\">{} {}</text>\n", cy + 20.0, icone_tipo(&p.tipo), escapar_xml(&p.nome)));
    }
    // cartela do título
    s.push_str("<rect x=\"270\" y=\"42\" width=\"360\" height=\"44\" fill=\"#f8efcf\" stroke=\"#8a6a35\" stroke-width=\"2\"/>\n");
    s.push_str(&format!("<text x=\"450\" y=\"71\" font-family=\"Georgia,serif\" font-size=\"24\" letter-spacing=\"2\" fill=\"#4c3a17\" text-anchor=\"middle\">{}</text>\n", escapar_xml(&mapa.titulo.to_uppercase())));
    // rosa dos ventos
    let (cx, cy) = (800.0f64, 130.0f64);
    s.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"34\" fill=\"none\" stroke=\"#8a6a35\"/>\n"));
    for (dx, dy, rotulo) in [(0.0, -40.0, "N"), (40.0, 0.0, "L"), (0.0, 40.0, "S"), (-40.0, 0.0, "O")] {
        s.push_str(&format!("<path d=\"M {cx} {cy} L {:.0} {:.0} L {:.0} {:.0} Z\" fill=\"#8a6a35\"/>\n", cx + dx, cy + dy, cx + dy * 0.22, cy + dx * 0.22));
        s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"14\" font-weight=\"bold\" fill=\"#4c3a17\" text-anchor=\"middle\">{rotulo}</text>\n", cx + dx * 1.32, cy + dy * 1.32 + 5.0));
    }
    // legenda
    let ly = 545.0;
    s.push_str(&format!("<text x=\"60\" y=\"{ly}\" font-family=\"Georgia,serif\" font-size=\"14\" font-weight=\"bold\" fill=\"#4c3a17\">LEGENDA</text>\n"));
    let mut lx = 60.0;
    for (i, p) in mapa.pontos.iter().enumerate() {
        let item = format!("{}. {}", i + 1, p.nome);
        if lx + item.len() as f64 * 8.0 > 840.0 {
            lx = 60.0;
        }
        s.push_str(&format!("<text x=\"{lx:.0}\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#5c471f\">{}</text>\n", ly + 22.0, escapar_xml(&item)));
        lx += item.len() as f64 * 8.0 + 26.0;
    }
    if mapa.rota.len() >= 2 {
        s.push_str(&format!("<text x=\"60\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"13\" font-style=\"italic\" fill=\"#b23a2e\">- - trilha sugerida: {} · {:.2} km</text>\n", ly + 44.0, escapar_xml(&mapa.rota.join(" → ")), distancia_rota_km(mapa)));
    }
    s.push_str("</svg>\n");
    s
}

pub fn mapa_demo() -> Mapa {
    Mapa {
        titulo: "Vila do Farol".to_string(),
        pontos: vec![
            Ponto { nome: "Praça da Matriz".into(), x: 22.0, y: 38.0, tipo: "marco".into() },
            Ponto { nome: "Mercado Velho".into(), x: 38.0, y: 55.0, tipo: "comida".into() },
            Ponto { nome: "Ponte de Pedra".into(), x: 55.0, y: 68.0, tipo: "agua".into() },
            Ponto { nome: "Mirante do Vento".into(), x: 72.0, y: 30.0, tipo: "mirante".into() },
            Ponto { nome: "Farol".into(), x: 88.0, y: 18.0, tipo: "marco".into() },
            Ponto { nome: "Pousada da Figueira".into(), x: 30.0, y: 78.0, tipo: "hospedagem".into() },
        ],
        rota: vec!["Praça da Matriz".into(), "Mercado Velho".into(), "Ponte de Pedra".into(), "Mirante do Vento".into(), "Farol".into()],
    }
}

pub fn resumo(mapa: &Mapa) -> String {
    let mut s = format!("Mapa ilustrado: {} ({} pontos)\n", mapa.titulo, mapa.pontos.len());
    for (i, p) in mapa.pontos.iter().enumerate() {
        s.push_str(&format!("  {}. {} [{}] em ({:.0}, {:.0})\n", i + 1, p.nome, p.tipo, p.x, p.y));
    }
    if mapa.rota.len() >= 2 {
        s.push_str(&format!("Trilha: {}\n", mapa.rota.join(" → ")));
        for (a, b, d) in trechos(mapa) {
            s.push_str(&format!("  {} → {}: {:.2} km\n", a, b, d));
        }
        s.push_str(&format!("Distância total da trilha: {:.2} km\n", distancia_rota_km(mapa)));
    }
    s
}
