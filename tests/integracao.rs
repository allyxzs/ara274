use ara274::grafico::grafico_svg;
use ara274::json::{analisar, Valor};
use ara274::nucleo;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

#[test]
fn demo_deterministica_e_valores() {
    let d = nucleo::demo();
    assert_eq!(d, nucleo::demo());
    assert_eq!(d.get("total_membros").unwrap().numero(), Some(6.0));
    assert_eq!(d.get("total_paises").unwrap().numero(), Some(5.0));
    let rituais = d.get("rituais_proximos").unwrap().lista().unwrap();
    assert_eq!(rituais[0].get("ritual").unwrap().texto(), Some("Aniversário do pai"));
    assert_eq!(rituais[0].get("faltam_dias").unwrap().numero(), Some(2.0));
    let vinculos = d.get("vinculos").unwrap().lista().unwrap();
    assert_eq!(vinculos[0].get("de").unwrap().texto(), Some("Beatriz"));
    assert_eq!(vinculos[0].get("pontos").unwrap().numero(), Some(85.0));
}

#[test]
fn janelas_de_ligacao_por_fuso() {
    // Lisboa (UTC+0) × Brasil (UTC-3)
    assert_eq!(nucleo::janela_ligacao(0.0, -3.0),
               Some(("12:00–22:00".to_string(), "09:00".to_string())));
    // Toronto (UTC-5): manhã local já é dia no Brasil
    assert_eq!(nucleo::janela_ligacao(-5.0, -3.0).unwrap().0, "09:00–20:00");
    // Nagoya (UTC+9): duas janelas curtas, manhã e noite locais
    assert_eq!(nucleo::janela_ligacao(9.0, -3.0).unwrap().0,
               "09:00–10:00 e 21:00–22:00");
}

#[test]
fn proximo_ritual_vira_o_ano() {
    let ritual = nucleo::Ritual { nome: "x".into(), mes: 1, dia: 5 };
    assert_eq!(nucleo::proximo_ritual(&ritual, (2026, 12, 16)), (2027, 20));
    let hoje = nucleo::Ritual { nome: "x".into(), mes: 12, dia: 16 };
    assert_eq!(nucleo::proximo_ritual(&hoje, (2026, 12, 16)), (2026, 0));
}

#[test]
fn validacao_e_mascaramento() {
    let dados = analisar(r#"{"membros":[{"nome":"A","pais_atual":"Espanha","fuso":99}]}"#).unwrap();
    assert!(nucleo::analisar(&dados).is_err());
    let dados = analisar(r#"{"membros":[{"nome":"A","pais_atual":"Espanha",
        "nota":"meu token=segredo123 aqui"}]}"#).unwrap();
    let r = nucleo::analisar(&dados).unwrap().para_json();
    assert!(!r.contains("segredo123"));
    assert!(r.contains("••••"));
    assert!(analisar("{quebrado").is_err());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Portugal"));
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn pedir(porta: u16, pedido: &str) -> String {
    for _ in 0..50 {
        if let Ok(mut fluxo) = TcpStream::connect(("127.0.0.1", porta)) {
            fluxo.write_all(pedido.as_bytes()).unwrap();
            let mut resposta = String::new();
            fluxo.read_to_string(&mut resposta).unwrap();
            return resposta;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("servidor não subiu");
}

#[test]
fn servidor_health_demo_post_pagina() {
    let porta = 27499;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara274"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().unwrap();
    let _servidor = Servidor(filho);
    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara274\""), "{health}");
    assert!(health.contains("\"porta\":2740"), "{health}");
    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"total_membros\":6"), "{demo}");
    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Diáspora"), "{pagina}");
    let corpo = r#"{"membros":[{"nome":"Ana","pais_atual":"Espanha","fuso":1}]}"#;
    let post = pedir(porta, &format!(
        "POST /api/vinculos HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()));
    assert!(post.contains("\"total_membros\":1"), "{post}");
    let erro = pedir(porta, "POST /api/vinculos HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\n{}");
    assert!(erro.contains("400"), "{erro}");
    let _ = Valor::Nulo;
}
