//! CLI e servidor local do ARA 274 — Diáspora Conectada.
use ara274::json::{analisar, Valor};
use ara274::{grafico, nucleo, web};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::ExitCode;

const AJUDA: &str = "ARA 274 Diáspora Conectada — vínculos de quem vive fora do país.

Uso: ara274 <comando> [opções]

Comandos:
  demo                        demonstração offline (pessoas fictícias)
  vinculos ARQUIVO.json       fusos, rituais e vínculos da sua comunidade
  grafico [ARQUIVO]           gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]           interface web em 127.0.0.1:2740
  --version / --help

Tudo local: nenhum contato externo é feito pela ferramenta.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "help" | "-h" | "--help") {
        print!("{AJUDA}");
        return ExitCode::SUCCESS;
    }
    if matches!(args[0].as_str(), "--version" | "version") {
        println!("ara274 {}", nucleo::VERSAO);
        return ExitCode::SUCCESS;
    }
    let resultado: Result<(), String> = (|| {
        match args[0].as_str() {
            "demo" => {
                println!("{}", nucleo::demo().para_json_bonito());
                Ok(())
            }
            "vinculos" => {
                let caminho = args.get(1).ok_or("uso: ara274 vinculos ARQUIVO.json")?;
                let texto = std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não li {caminho}: {e}"))?;
                let dados = analisar(&texto)?;
                println!("{}", nucleo::analisar(&dados)?.para_json_bonito());
                Ok(())
            }
            "grafico" => {
                let destino = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
                if let Some(pai) = std::path::Path::new(destino).parent() {
                    if !pai.as_os_str().is_empty() {
                        std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                    }
                }
                std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
                println!("gráfico em {destino}");
                Ok(())
            }
            "serve" => {
                let mut porta = nucleo::PORTA;
                let mut i = 1;
                while i < args.len() {
                    if args[i] == "--porta" {
                        porta = args.get(i + 1)
                            .and_then(|v| v.parse().ok())
                            .ok_or("--porta precisa de um número")?;
                        i += 2;
                    } else {
                        return Err(format!("opção desconhecida: {}", args[i]));
                    }
                }
                servir(porta)
            }
            outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
        }
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 274 Diáspora Conectada em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(mut fluxo) = fluxo {
            std::thread::spawn(move || atender(&mut fluxo));
        }
    }
    Ok(())
}

fn responder(fluxo: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let resposta = format!(
        "HTTP/1.1 {codigo} {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(fluxo: &mut std::net::TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/");
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
    match (metodo, caminho) {
        ("GET", "/") => responder(fluxo, 200, "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(fluxo, 200, "application/json; charset=utf-8",
            &Valor::objeto(vec![
                ("ok", Valor::Bool(true)),
                ("agente", Valor::Texto("ara274".into())),
                ("porta", Valor::Numero(nucleo::PORTA as f64)),
            ]).para_json()),
        ("GET", "/api/demo") => responder(fluxo, 200, "application/json; charset=utf-8",
            &nucleo::demo().para_json()),
        ("POST", "/api/vinculos") => {
            match analisar(corpo).and_then(|d| nucleo::analisar(&d)) {
                Ok(r) => responder(fluxo, 200, "application/json; charset=utf-8", &r.para_json()),
                Err(e) => responder(fluxo, 400, "application/json; charset=utf-8",
                    &Valor::objeto(vec![("erro", Valor::Texto(e))]).para_json()),
            }
        }
        _ => responder(fluxo, 404, "application/json; charset=utf-8",
            &Valor::objeto(vec![("erro", Valor::Texto("rota não encontrada".into()))]).para_json()),
    }
}
