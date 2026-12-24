//! CLI `aura` — ponto de entrada fino sobre a biblioteca aura-core.

use aura_core::{ajuda, estado, interpretar, roteiro_rust, Acao, APPS, AURA_OS_VERSION};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match interpretar(&args) {
        Acao::Versao => {
            println!("Aura OS {AURA_OS_VERSION}");
            ExitCode::SUCCESS
        }
        Acao::Estado => {
            let e = estado();
            println!("Aura OS {}", e.versao);
            println!("  base:    {}", e.base);
            println!("  sessão:  {}", e.sessao);
            println!("  apps:    {} disponíveis (aura apps)", e.apps_disponiveis);
            println!("Technology without limits.");
            ExitCode::SUCCESS
        }
        Acao::ListarApps => {
            for app in APPS {
                println!("{:<10} {} — {}", app.id, app.nome, app.descricao);
            }
            ExitCode::SUCCESS
        }
        Acao::Abrir(app) => {
            // Na v1 (base Linux) isto lança o destino real via xdg-open/exec.
            // No esqueleto, simulamos e mostramos exatamente o que abriria.
            println!("A abrir {} … ({})", app.nome, app.destino);
            ExitCode::SUCCESS
        }
        Acao::AppDesconhecido(id) => {
            eprintln!("App desconhecido: {id}. Vê os disponíveis com: aura apps");
            ExitCode::FAILURE
        }
        Acao::RoteiroRust => {
            println!("{}", roteiro_rust());
            ExitCode::SUCCESS
        }
        Acao::Ajuda => {
            println!("{}", ajuda());
            ExitCode::SUCCESS
        }
    }
}
