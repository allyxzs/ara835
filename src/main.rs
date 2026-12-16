use ara835::grafico::gerar_grafico;
use ara835::nucleo::{analisar_mapa, gerar_svg, mapa_demo, resumo};
use ara835::web;
use std::process::ExitCode;

fn ajuda() {
    println!("ARA 835 — Mapas Ilustrados (local e privado)");
    println!("uso: ara835 <comando>");
    println!("  demo                          mapa de demonstração (Vila do Farol)");
    println!("  mapa <arquivo.json> [saida]   gera o mapa SVG (padrão: mapa.svg)");
    println!("  grafico [saida]               gráfico de trechos (padrão: assets/grafico.svg)");
    println!("  serve                         página em http://127.0.0.1:8350");
    println!("  --version                     versão");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("demo") => {
            let m = mapa_demo();
            print!("{}", resumo(&m));
            println!("SVG da demo: {} bytes (use `mapa exemplo/mapa-demo.json`)", gerar_svg(&m).len());
            ExitCode::SUCCESS
        }
        Some("mapa") => {
            let Some(arquivo) = args.get(2) else {
                eprintln!("uso: ara835 mapa <arquivo.json> [saida.svg]");
                return ExitCode::FAILURE;
            };
            let saida = args.get(3).map(|s| s.as_str()).unwrap_or("mapa.svg");
            match std::fs::read_to_string(arquivo).map_err(|e| e.to_string()).and_then(|j| analisar_mapa(&j)) {
                Ok(m) => {
                    print!("{}", resumo(&m));
                    match std::fs::write(saida, gerar_svg(&m)) {
                        Ok(()) => {
                            println!("mapa salvo em {saida}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => {
                            eprintln!("erro ao salvar {saida}: {e}");
                            ExitCode::FAILURE
                        }
                    }
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("grafico") => {
            let saida = args.get(2).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(saida, gerar_grafico()) {
                Ok(()) => {
                    println!("gráfico salvo em {saida}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro ao salvar {saida}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("serve") => match web::servir() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("erro no servidor: {e}");
                ExitCode::FAILURE
            }
        },
        Some("--version") | Some("-V") => {
            println!("ara835 1.0.0");
            ExitCode::SUCCESS
        }
        _ => {
            ajuda();
            ExitCode::SUCCESS
        }
    }
}
