//! aura-core — a primeira peça em Rust do Aura OS.
//!
//! Hoje é a CLI `aura`: versão, estado do sistema, catálogo de apps Aura
//! e o roteiro Linux → Rust. Amanhã, é a base dos serviços Aura em Rust
//! (atualizações, energia, notificações) e, peça a peça, do sistema inteiro.
//!
//! Sem dependências externas: compila offline e rápido em qualquer máquina.

/// Versão do Aura OS (não confundir com a versão do crate).
pub const AURA_OS_VERSION: &str = "0.1.0-fundacao";

/// Um app do ecossistema Aura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuraApp {
    pub id: &'static str,
    pub nome: &'static str,
    pub descricao: &'static str,
    /// Comando/URL usado para abrir o app na v1 (base Linux).
    pub destino: &'static str,
}

/// Catálogo de apps Aura previstos na v1.
pub const APPS: &[AuraApp] = &[
    AuraApp {
        id: "inbox",
        nome: "Aura Inbox",
        descricao: "Triagem de leads com IA — o primeiro app da Aura Company",
        destino: "https://aura-inbox-bice.vercel.app",
    },
    AuraApp {
        id: "jarvis",
        nome: "Jarvis",
        descricao: "Assistente de IA integrado no sistema",
        destino: "jarvis",
    },
    AuraApp {
        id: "notas",
        nome: "Notas",
        descricao: "Notas rápidas que salvam de verdade",
        destino: "mousepad",
    },
    AuraApp {
        id: "ficheiros",
        nome: "Ficheiros",
        descricao: "Gestor de ficheiros leve",
        destino: "thunar",
    },
    AuraApp {
        id: "terminal",
        nome: "Terminal",
        descricao: "Terminal Aura (experimenta: aura rust)",
        destino: "xfce4-terminal",
    },
    AuraApp {
        id: "loja",
        nome: "Loja Aura",
        descricao: "Catálogo curado de apps, sem bloat",
        destino: "loja-aura",
    },
];

/// Procura um app pelo id (insensível a maiúsculas).
pub fn encontrar_app(id: &str) -> Option<&'static AuraApp> {
    APPS.iter().find(|app| app.id.eq_ignore_ascii_case(id))
}

/// Estado resumido do sistema, como o comando `aura status` mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstadoSistema {
    pub versao: &'static str,
    pub base: &'static str,
    pub sessao: &'static str,
    pub apps_disponiveis: usize,
}

pub fn estado() -> EstadoSistema {
    EstadoSistema {
        versao: AURA_OS_VERSION,
        base: "Debian stable (trixie)",
        sessao: "XFCE tematizado Aura → shell Rust (futuro)",
        apps_disponiveis: APPS.len(),
    }
}

/// O roteiro, como o comando `aura rust` conta.
pub fn roteiro_rust() -> &'static str {
    "\
Aura OS — roteiro Linux → Rust
  1. Protótipo funcional            ✅ v0.2 aprovado
  2. Base Linux instalável          🚧 fundação (Debian + sessão Aura)
  3. Apps e serviços em Rust        🌱 aura-core é a semente
  4. Shell Aura sobre Wayland       ⏳ com clientes e caixa
  5. Kernel Aura em Rust            🔭 anos, equipa e recursos
Technology without limits."
}

/// Texto de ajuda da CLI.
pub fn ajuda() -> &'static str {
    "\
aura — o coração do Aura OS (em Rust 🦀)

Uso:
  aura --version        versão do Aura OS
  aura status           estado do sistema
  aura apps             lista os apps Aura
  aura abrir <app>      abre um app Aura (ex.: aura abrir inbox)
  aura rust             o roteiro Linux → Rust
  aura ajuda            este texto"
}

/// Resultado de interpretar os argumentos da CLI.
/// Separado do `main` para ser testável sem processos nem rede.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Acao {
    Versao,
    Estado,
    ListarApps,
    Abrir(&'static AuraApp),
    AppDesconhecido(String),
    RoteiroRust,
    Ajuda,
}

pub fn interpretar(args: &[String]) -> Acao {
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("-V") | Some("versao") | Some("versão") => Acao::Versao,
        Some("status") | Some("estado") => Acao::Estado,
        Some("apps") => Acao::ListarApps,
        Some("abrir") | Some("open") => match args.get(1) {
            Some(id) => match encontrar_app(id) {
                Some(app) => Acao::Abrir(app),
                None => Acao::AppDesconhecido(id.clone()),
            },
            None => Acao::Ajuda,
        },
        Some("rust") => Acao::RoteiroRust,
        _ => Acao::Ajuda,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn versao_e_estado_coerentes() {
        assert_eq!(interpretar(&args(&["--version"])), Acao::Versao);
        let e = estado();
        assert_eq!(e.versao, AURA_OS_VERSION);
        assert!(e.base.contains("Debian"));
        assert_eq!(e.apps_disponiveis, APPS.len());
    }

    #[test]
    fn abrir_app_conhecido_e_desconhecido() {
        match interpretar(&args(&["abrir", "inbox"])) {
            Acao::Abrir(app) => assert_eq!(app.nome, "Aura Inbox"),
            outra => panic!("esperava Abrir, veio {outra:?}"),
        }
        // Insensível a maiúsculas
        assert!(matches!(
            interpretar(&args(&["abrir", "JARVIS"])),
            Acao::Abrir(_)
        ));
        assert_eq!(
            interpretar(&args(&["abrir", "nao-existe"])),
            Acao::AppDesconhecido("nao-existe".to_string())
        );
        assert_eq!(interpretar(&args(&["abrir"])), Acao::Ajuda);
    }

    #[test]
    fn catalogo_sem_ids_duplicados() {
        let mut ids: Vec<&str> = APPS.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), APPS.len());
    }

    #[test]
    fn roteiro_menciona_linux_e_rust() {
        let r = roteiro_rust();
        assert!(r.contains("Linux"));
        assert!(r.contains("Rust"));
        assert!(r.contains("Technology without limits"));
    }
}
