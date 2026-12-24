//! Testes de integração da CLI `aura` (processo real, sem rede).

use std::process::Command;

fn aura(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_aura"))
        .args(args)
        .output()
        .expect("executar o binário aura");
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), texto)
}

#[test]
fn version_e_status() {
    let (ok, saida) = aura(&["--version"]);
    assert!(ok);
    assert!(saida.contains("Aura OS"));

    let (ok, saida) = aura(&["status"]);
    assert!(ok);
    assert!(saida.contains("Debian"));
}

#[test]
fn abrir_inbox_e_app_desconhecido() {
    let (ok, saida) = aura(&["abrir", "inbox"]);
    assert!(ok);
    assert!(saida.contains("Aura Inbox"));

    let (ok, saida) = aura(&["abrir", "nao-existe"]);
    assert!(!ok);
    assert!(saida.contains("desconhecido"));
}
