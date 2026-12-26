# Aura OS

**Technology without limits.**

O sistema operacional da Aura Company: leve, bonito, sem bloat, com IA integrada
e privacidade respeitada. A experiência que o Windows e o macOS não entregam —
não por reinventar o kernel, mas por construir a camada que o utilizador vê e
sente todos os dias.

## Estado atual (2026-12-23)

| Fase | Estado |
|---|---|
| Protótipo funcional (v0.3, no navegador) | ✅ Entregue e aprovado — intro animada, login, desktop, 21 apps, Jarvis com IA, 3 áreas de trabalho |
| Fase Linux (este repositório) | 🚧 v0.3 — boot/login/desktop com a cara do protótipo, energia e Aura Inbox founding + primeira peça em Rust |
| ISO v0.1 | ✅ Gerada no GitHub Actions e testada pelo Ives (2026-12-23) — esqueleto, visual genérico |
| ISO v0.2 «orbital» | ✅ Gerada e testada na VirtualBox (2026-12-23) — intro aprovada, desktop orbital a funcionar |
| ISO v0.3.4 | ✅ Instalada na VM sem erro (madrugada de Natal) — desktop aprovado «EM CHEIO» |
| ISO v0.4.1 | 🚧 Bug fixes da v0.4 com a barra de volta ao visual v0.3.4 aprovado, só com respiro leve entre as caixas — saltar a v0.4 (ver `docs/iso-v0.4.1.md`) |
| v1 instalável | ⏳ Depois de validar a v0.2 em VM e hardware real |
| Produto vendável | ⏳ Roadmap em `docs/roadmap.md` |
| Migração para Rust | 🌱 Semente plantada: `rust/aura-core` |

## O plano, em três atos

1. **Protótipo primeiro** — validar a experiência e gerar desejo, sem custo.
   Feito: v0.2 com 18 apps e o Jarvis integrado.
2. **Base Linux** — Aura OS instalável e vendável sobre Debian stable:
   kernel, drivers e segurança prontos; o nosso trabalho é a experiência.
   Financiado pelas receitas do Aura Inbox, o primeiro produto da Aura.
3. **Rust, peça a peça** — com recursos e clientes, migrar primeiro os apps e
   a interface, depois os serviços do sistema, até um dia um kernel Aura em
   Rust. Rust dá a velocidade do C sem os bugs de memória que derrubam
   sistemas — não é à toa que o próprio kernel Linux já o aceita.

## Estimativas honestas

- **Protótipo visual funcional:** dias. ✅ (entregue em 2026-12-22)
- **v1 instalável** (Debian + sessão Aura, boot com intro, apps essenciais,
  instalador): **2 a 4 meses** de trabalho focado, com testes em hardware real.
- **Produto vendável** (atualizações automáticas, loja de apps, compatibilidade
  testada, suporte, segurança auditada): **6 a 12 meses**, e depois evolução
  contínua — como qualquer OS.
- **Kernel próprio em Rust:** anos, e só com equipa e caixa. É o destino,
  não o ponto de partida. Quem promete um kernel do zero rápido está a
  vender fumaça; nós preferimos chegar lá com produto, clientes e receita.

## Estrutura

```
aura-os/
├── README.md            ← este ficheiro
├── docs/
│   ├── arquitetura.md   ← base recomendada e trade-offs
│   └── roadmap.md       ← fases e marcos verificáveis
├── linux/               ← esqueleto live-build (Debian) da v1
│   ├── README.md        ← como gerar a ISO (comando e requisitos)
│   ├── auto/config      ← configuração do live-build
│   ├── config/          ← package lists, hooks, branding no sistema
│   └── branding/        ← logo oficial da Aura Company
└── rust/
    └── aura-core/       ← primeira peça em Rust: CLI `aura`
```

## Princípios

- **Leve de verdade:** animações só com transform/opacity, modo desempenho,
  nada de bloat pré-instalado.
- **Bonito sem ser pesado:** premium, futurista sem ser sci-fi, cores suaves,
  quase gamer — a identidade visual da Aura Company.
- **IA integrada, não colada:** o Jarvis faz parte do sistema, não é um
  atalho para um site.
- **Privacidade respeitada:** sem telemetria escondida, sem contas forçadas.
- **Honestidade de roadmap:** cada fase só é anunciada quando está verificada.

## Como começar (desenvolvimento)

```bash
# Peça em Rust (não precisa de rede depois do toolchain instalado)
cd rust/aura-core && cargo test && cargo run -- status

# ISO Linux (requer máquina Debian/Ubuntu com live-build e root)
# Ver linux/README.md para requisitos exatos.
```
