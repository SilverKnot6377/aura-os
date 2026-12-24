# Aura OS — Arquitetura

## Decisão principal: Debian stable + sessão leve personalizada

A v1 do Aura OS assenta em **Debian stable (trixie, 13)** com uma sessão
desktop leve fortemente tematizada como Aura, construída com **live-build**
(a ferramenta oficial do Debian para gerar imagens live/instaláveis).

### Porquê Debian stable

- **Estabilidade vendável:** pacotes testados durante meses; um cliente que
  paga não pode acordar com o sistema partido por uma atualização.
- **Suporte longo:** cada release tem ~5 anos de atualizações de segurança —
  previsibilidade para prometer suporte.
- **Base de quase tudo:** Ubuntu, Mint, Pop!_OS e Raspberry Pi OS derivam de
  Debian; drivers, firmware e conhecimento abundam.
- **live-build maduro:** gerar ISO live + instalável é um caminho trilhado,
  com hooks para branding, utilizadores e serviços.
- **Sem dono corporativo:** a Aura não fica refém das decisões de uma
  Canonical/Red Hat; o projeto é comunitário e a licença é livre.

### Alternativas consideradas

| Base | Vantagens | Trade-offs | Veredito |
|---|---|---|---|
| **Debian stable** | Estável, leve, suporte longo, live-build oficial | Pacotes mais antigos; branding é trabalho nosso | ✅ **Escolhida para a v1** |
| Arch Linux | Rolling, pacotes novos, controlo total | Atualizações podem partir o sistema; suporte a clientes é pesadelo; sem ferramenta oficial de ISO equivalente | ❌ Risco alto para produto pago |
| Fedora / OSTree (Silverblue) | Imutável, atualizações atómicas, rollback fácil — muito atraente para produto | Ecossistema menor, curva de aprendizagem, construir imagem própria (rpm-ostree/bootc) é mais complexo no arranque | 🔭 Reavaliar na v2 — imutabilidade é o futuro |
| Ubuntu | Drivers e firmware fáceis, enorme comunidade | Snap empurrado, telemetria, decisões corporativas; derivar sem herdar o bloat dá trabalho | ❌ Contraria o posicionamento "sem bloat" |
| NixOS | Reprodutível, declarativo, rollback | Curva brutal, ecossistema de nicho, difícil contratar/ajudar clientes | ❌ Para já, não |

### Sessão desktop: XFCE tematizado (v1), compositor próprio (futuro)

- **XFCE 4.20** é leve (~400–600 MB RAM em idle), estável, extremamente
  personalizável (painéis, dock via painel, temas GTK, compositor com
  sombras/transparências leves) e corre bem no hardware modesto dos clientes.
- Tematizado com a identidade Aura: grafite/ardósia suave, texto pérola,
  acentos lavanda/azul-gelo dessaturados, vidro fosco discreto, logo oficial.
- Alternativas: **KDE Plasma** é mais bonito de origem mas mais pesado e com
  mais peças móveis; **GNOME** é opinativo e difícil de moldar à identidade
  Aura; **labwc/Wayland puro** é o destino provável quando a interface Aura
  for nossa (peça em Rust), mas hoje exigiria construir painel, dock,
  notificações e definições do zero antes de vender qualquer coisa.
- **Caminho:** v1 = XFCE tematizado até parecer Aura; v2 = avaliar Plasma ou
  sessão Wayland própria; longo prazo = shell Aura em Rust sobre Wayland.

## Peças do sistema

```
┌────────────────────────────────────────────────────────────┐
│  Apps Aura        Aura Inbox · Jarvis · Loja Aura · Notas  │
│  Shell Aura       XFCE tematizado → (futuro) shell Rust    │
│  Serviços Aura    aura-core (Rust) · atualizações · backup │
│  Base             Debian stable · systemd · PipeWire       │
│  Kernel           Linux (→ futuro: peças Aura em Rust)     │
└────────────────────────────────────────────────────────────┘
```

- **Boot:** GRUB com tema Aura → Plymouth com a intro animada da logo
  (anel orbital) → LightDM com greeter tematizado → desktop.
  A intro do protótipo v0.2 é a referência visual; no Plymouth ela tem de
  ser leve (sequência de imagens/Script simples, sem vídeo pesado).
- **Instalador:** Calamares (o padrão das distros amigáveis), com branding
  Aura e passos mínimos: idioma → disco → utilizador → instalar.
- **Atualizações:** `unattended-upgrades` para segurança na v1; repositório
  APT próprio da Aura para os pacotes `aura-*` quando houver clientes.
  OSTree/imutável fica como evolução v2 (ver tabela acima).
- **Apps Aura:** na v1, atalhos web-app (Aura Inbox, site da Aura) +
  `aura-core` CLI; depois, apps nativos empacotados (.deb) à medida que
  forem construídos — idealmente já em Rust.
- **IA:** Jarvis integrado como serviço local que fala com a API; chaves
  nunca embutidas na imagem — o utilizador liga a sua conta no onboarding.

## Segurança e privacidade (posicionamento)

- Sem telemetria, sem conta obrigatória, sem apps patrocinados.
- Firewall (ufw) ativa por omissão; atualizações de segurança automáticas.
- Disco encriptado (LUKS) oferecido no instalador, recomendado por omissão.
- Secure Boot: a imagem Debian já o suporta; manter compatibilidade é
  requisito para hardware moderno — não partir isto com módulos próprios.

## O que NÃO fazemos na v1

- Kernel próprio, drivers próprios, compositor próprio.
- Loja de apps própria (usar o catálogo Debian/Flatpak com cara Aura depois).
- Prometer compatibilidade total: publicar lista de hardware testado e
  crescer a partir daí.

## Migração para Rust (arquitetura da transição)

Ordem por risco crescente, cada peça substituível sem partir o resto:

1. **Ferramentas CLI e serviços** (`aura-core`) — já começado.
2. **Apps Aura** (Notas, Tarefas, Monitor) — nativos, rápidos, seguros.
3. **Shell/interface** sobre Wayland (smithay é o ecossistema Rust de
   referência para compositores).
4. **Serviços de sistema** (atualizações, energia, rede) por cima do systemd.
5. **Kernel** — só com equipa, caixa e anos. O Redox OS prova que é
   possível; também prova quanto tempo leva.
