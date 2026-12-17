//! ARA 1033 — Biodiversity Guardian (CLI + local server 127.0.0.1:10330).

use ara1033::nucleo::Lang;
use ara1033::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 1033 Biodiversity Guardian — local biodiversity risk matrix.

Usage: ara1033 <command> [options] [--lang en|pt|es]

Commands:
  demo                          deterministic offline demo (JSON)
  proteger FILE.json            assess a reserve from a flat JSON file (JSON)
                                fields: reserva, habitat_probabilidade/impacto,
                                invasoras_*, caca_*, clima_* (integers 1-5),
                                optional area_ha, especies_monitoradas, limiar_alerta
  grafico [FILE]                write assets/grafico.svg (or the given path)
  serve [--porta N]             web interface on 127.0.0.1:10330
  --version / --help

English is the main language; --lang pt or --lang es localizes names and
prevention actions. Illustrative assessment only — it does not replace
official environmental management or enforcement. 100% local and private.
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|j| j[0] == nome).map(|j| j[1].clone())
}

fn lang_de(args: &[String]) -> Result<Lang, String> {
    match opcao(args, "--lang") {
        Some(v) => Lang::parse(&v),
        None => Ok(Lang::En),
    }
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn lang_query(caminho: &str) -> Lang {
    caminho
        .split_once("lang=")
        .and_then(|(_, v)| Lang::parse(v.split('&').next().unwrap_or("en")).ok())
        .unwrap_or(Lang::En)
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    let rota = caminho.split('?').next().unwrap_or(caminho);
    let lang = lang_query(caminho);
    match (metodo, rota) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara1033\",\"porta\":10330}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(lang),
        ),
        ("POST", "/api/proteger") => match nucleo::proteger(&corpo, lang) {
            Ok(j) => responder(&mut fluxo, "200 OK", "application/json; charset=utf-8", &j),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"route not found\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("could not open 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 1033 Biodiversity Guardian at http://127.0.0.1:{porta} (Ctrl+C to stop)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    let lang = lang_de(resto)?;
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara1033 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo(lang));
            Ok(())
        }
        "proteger" => {
            let caminho = resto
                .iter()
                .find(|a| !a.starts_with("--") && *a != &lang.codigo())
                .ok_or("give the reserve JSON file, e.g. exemplo/reserva.json")?;
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("could not read {caminho}: {e}"))?;
            println!("{}", nucleo::proteger(&texto, lang)?);
            Ok(())
        }
        "grafico" => {
            let destino = resto
                .iter()
                .find(|a| !a.starts_with("--") && *a != &lang.codigo())
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("chart written to {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("unknown command: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}
