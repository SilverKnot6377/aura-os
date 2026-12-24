# Aura OS — imagem Linux (live-build)

Imagem v0.2 «orbital» (caminho para a v1 instalável): **Debian stable (trixie)** + sessão XFCE
tematizada Aura, gerado com o **live-build** oficial do Debian.

## Estado honesto

✅ v0.1 gerada no GitHub Actions e testada pelo Ives (2026-12-23): arrancou,
mas o visual era genérico. A **v0.2** traz a cara do protótipo: tema GRUB,
intro Plymouth orbital, login LightDM Aura, barra superior fina + dock
inferior centralizada, tema GTK Aura (grafite/pérola/lavanda), wallpaper
orbital 1920×1080, boas-vindas offline e Calamares com branding.
⏳ A ISO v0.2 ainda não foi gerada — gera-se no GitHub Actions
(ver `../docs/iso-v0.2.md`); nada aqui finge o contrário.

## Requisitos para gerar a ISO

- Máquina **Debian 13 (trixie)** ou Ubuntu recente, com acesso **root**
  (VM serve — recomendado, para não sujar a máquina principal).
- ~15 GB de disco livre e ligação à internet (descarrega pacotes Debian).
- Ferramentas: `live-build`, `debootstrap`, `xorriso`, `squashfs-tools`.

```bash
sudo apt update
sudo apt install -y live-build debootstrap xorriso squashfs-tools
```

## Gerar a ISO

```bash
cd aura-os/linux
chmod +x auto/config config/hooks/normal/*.hook.chroot  # upload web perde o +x
lb config               # corre auto/config e gera config/* — obrigatório
sudo lb build
# Resultado: aura-os-0.2-amd64.hybrid.iso
```

A primeira build demora (descarrega e monta o sistema inteiro); as
seguintes reutilizam cache. Para testar sem gravar pen:

```bash
# VM rápida com QEMU (2 GB RAM chegam para o XFCE)
qemu-system-x86_64 -m 2048 -enable-kvm -cdrom live-image-amd64.hybrid.iso
```

Utilizador live: `aura` (sem palavra-passe no modo live; o instalador
Calamares cria o utilizador real). **Não usar a sessão live como sistema
principal** — é para experimentar e instalar.

## O que a imagem contém

- **Base:** Debian trixie, kernel Debian, systemd, PipeWire, NetworkManager.
- **Desktop:** XFCE leve + LightDM; barra superior estilo protótipo, dock Plank, tema GTK Aura, 3 órbitas de trabalho.
- **Boot:** GRUB tematizado + Plymouth com intro orbital (logo a surgir, anel a rodar, barra lavanda).
- **Instalador:** Calamares com branding Aura (logo, cores grafite/lavanda).
- **Apps:** navegador (Firefox ESR), ficheiros (Thunar), terminal, editor,
  notas, calculadora, monitor — enxuto, sem bloat.
- **Aura:** logo oficial, wallpaper orbital, boas-vindas offline, Jarvis e Aura Inbox na dock,
  `aura-core` (Rust) quando o binário for incluído na build.

## Estrutura

```
linux/
├── auto/config                 ← opções do live-build (distro, desktop…)
├── config/
│   ├── package-lists/
│   │   ├── aura-base.list.chroot       ← sistema base
│   │   ├── aura-desktop.list.chroot    ← XFCE + LightDM
│   │   ├── aura-apps.list.chroot       ← apps essenciais
│   │   └── aura-installer.list.chroot  ← Calamares
│   ├── hooks/normal/
│   │   ├── 0100-aura-branding.hook.chroot
│   │   └── 0200-aura-services.hook.chroot
│   └── includes.chroot/        ← ficheiros copiados para dentro da imagem
│       ├── etc/os-release
│       └── usr/share/…         ← logo, wallpaper, atalhos .desktop
└── branding/                   ← logo oficial (fonte)
```

## Próximos passos técnicos (por ordem)

1. Gerar a ISO via GitHub Actions (`.github/workflows/build-iso.yml`,
   sem VM pesada local — ver `docs/primeira-iso.md`) e confirmar o
   arranque até ao desktop.
2. Refinar o tema XFCE até igualar o protótipo v0.2 (painel/dock, cores,
   ícones, fontes) — iterar com screenshots lado a lado.
3. Tema Plymouth com a intro animada da logo (leve, sem vídeo).
4. Branding do Calamares e teste de instalação completa em VM.
5. Incluir o binário `aura` (Rust) compilado na imagem.
6. Testar em portátil real modesto; registar hardware compatível.
