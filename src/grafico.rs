//! Gráfico SVG determinístico: membros por país de residência.
use crate::json::Valor;
use crate::nucleo;

pub fn grafico_svg() -> String {
    let d = nucleo::demo();
    let por_pais = match d.get("por_pais") {
        Some(Valor::Objeto(m)) => m.clone(),
        _ => Default::default(),
    };
    let mut itens: Vec<(String, i64)> = por_pais.iter()
        .map(|(k, v)| (k.clone(), v.numero().unwrap_or(0.0) as i64)).collect();
    itens.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let altura = 120 + itens.len() * 52;
    let mut s = String::new();
    s.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{altura}\" viewBox=\"0 0 760 {altura}\">\n"));
    s.push_str(&format!("<rect width=\"760\" height=\"{altura}\" rx=\"18\" fill=\"#071a33\"/>\n"));
    s.push_str("<text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#eaf4ff\">ARA 274 · Onde a diáspora mora</text>\n");
    s.push_str(&format!("<text x=\"36\" y=\"76\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#93b4d8\">{} membros em {} países · simulação local</text>\n",
        d.get("total_membros").and_then(|v| v.numero()).unwrap_or(0.0) as i64,
        d.get("total_paises").and_then(|v| v.numero()).unwrap_or(0.0) as i64));
    for (i, (pais, total)) in itens.iter().enumerate() {
        let y = 104 + i * 52;
        let w = total * 150;
        s.push_str(&format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#d7e9fb\">{pais}</text>\n", y + 16));
        s.push_str(&format!("<rect x=\"36\" y=\"{}\" width=\"450\" height=\"14\" rx=\"7\" fill=\"#10325c\"/>\n", y + 24));
        s.push_str(&format!("<rect x=\"36\" y=\"{}\" width=\"{w}\" height=\"14\" rx=\"7\" fill=\"#2fbf71\"/>\n", y + 24));
        s.push_str(&format!("<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" font-weight=\"bold\" fill=\"#ffd23f\">{total}</text>\n", 48 + w, y + 37));
    }
    s.push_str("</svg>\n");
    s
}
