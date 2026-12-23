# Aura OS — imagem Linux (live-build)

Esqueleto da v1 instalável: **Debian stable (trixie)** + sessão XFCE
tematizada Aura, gerado com o **live-build** oficial do Debian.

## Estado honesto

✅ Config completa e revista: `auto/config`, package lists enxutas, hooks,
branding (logo oficial, os-release, wallpaper, atalhos Aura).
❌ **A ISO ainda não foi gerada.** O ambiente onde este esqueleto foi criado
não tem `live-build` nem permite o chroot privilegiado que ele exige.
Nada aqui finge o contrário: os comandos abaixo são o caminho real.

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
sudo lb clean --purge   # só se já houve uma build anterior
sudo lb build
# Resultado: live-image-amd64.hybrid.iso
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
- **Desktop:** XFCE 4.20 leve + LightDM; tema Aura (ver hooks de branding).
- **Boot:** GRUB + Plymouth (tema Aura a refinar — ver `docs/arquitetura.md`).
- **Instalador:** Calamares com branding Aura (config a completar na v1).
- **Apps:** navegador (Firefox ESR), ficheiros (Thunar), terminal, editor,
  notas, calculadora, monitor — enxuto, sem bloat.
- **Aura:** logo oficial, wallpaper, atalhos para Aura Inbox e site da Aura,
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
