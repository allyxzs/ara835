//! Gráfico determinístico: distância de cada trecho da trilha da demo.
use crate::nucleo::{escapar_xml, mapa_demo, trechos};

pub fn gerar_grafico() -> String {
    let mapa = mapa_demo();
    let dados = trechos(&mapa);
    let maximo = dados.iter().map(|t| t.2).fold(0.0f64, f64::max).max(0.01);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"420\" viewBox=\"0 0 760 420\">\n");
    s.push_str("<rect width=\"760\" height=\"420\" fill=\"#f3e5bd\"/>\n");
    s.push_str("<text x=\"380\" y=\"42\" font-family=\"Georgia,serif\" font-size=\"22\" fill=\"#4c3a17\" text-anchor=\"middle\">Trilha da Vila do Farol — km por trecho</text>\n");
    for (i, (a, b, d)) in dados.iter().enumerate() {
        let y = 80.0 + i as f64 * 78.0;
        let largura = d / maximo * 430.0;
        s.push_str(&format!("<text x=\"36\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#5c471f\">{} → {}</text>\n", y + 16.0, escapar_xml(a), escapar_xml(b)));
        s.push_str(&format!("<rect x=\"36\" y=\"{:.0}\" width=\"{largura:.1}\" height=\"24\" fill=\"#b23a2e\"/>\n", y + 24.0));
        s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"14\" font-weight=\"bold\" fill=\"#4c3a17\">{d:.2} km</text>\n", 48.0 + largura, y + 41.0));
    }
    s.push_str("<text x=\"380\" y=\"402\" font-family=\"Georgia,serif\" font-size=\"12\" font-style=\"italic\" fill=\"#8a6a35\" text-anchor=\"middle\">escala ilustrada: 100 unidades do mapa = 12 km · ARA 835</text>\n");
    s.push_str("</svg>\n");
    s
}
