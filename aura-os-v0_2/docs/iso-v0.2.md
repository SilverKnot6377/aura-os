# Aura OS v0.2 «orbital» — gerar e testar a ISO

A v0.1 provou que a ISO gera e arranca, mas tinha cara de Linux genérico.
A **v0.2** é a versão com a cara do protótipo que aprovaste:

- 🌌 **Boot:** menu GRUB grafite/lavanda com a logo + intro Plymouth
  (logo a surgir, anel orbital a rodar, barra fina lavanda)
- 🔐 **Login:** ecrã LightDM com fundo orbital, relógio e tema Aura
- 🖥️ **Desktop:** wallpaper orbital, **barra superior fina** (menu Aura OS,
  órbitas, relógio ao centro, som/rede/energia/notificações) e **dock
  inferior centralizada** com zoom, como no protótipo
- 🎨 **Tema Aura:** grafite + pérola + lavanda/azul-gelo, Inter/JetBrains
  Mono, janelas com sombra/transparência leves, 3 áreas «Órbita 1/2/3»
- 👋 **Boas-vindas** offline no primeiro login + **Jarvis** e **Aura Inbox**
  na dock; instalador Calamares com branding Aura

O que ainda **não** é o protótipo (honesto): o Jarvis abre o Muse no
navegador (IA real dentro do OS vem depois), as janelas/snap são os do XFCE
(aproximação leve) e os 21 apps do protótipo ainda não são apps nativos.

## Gerar a ISO (tu disparas, ~11–20 min)

```
1. GitHub → repo aura-os → aba Actions
2. "Aura OS — Build ISO" → Run workflow → Run workflow
3. Espera o ✅ verde
4. Abre a execução → desce até Artifacts → baixa "aura-os-iso"
   (fica disponível 7 dias; dentro do .zip vem a ISO + checksum)
```

## Testar no teu Ubuntu (VM leve)

```
Descompacta o .zip → abre a ISO no GNOME Boxes ou VirtualBox
VM: 2 GB RAM · 2 núcleos · disco 15 GB (só se fores instalar)
Arranca → deves ver: GRUB Aura → intro orbital → login → desktop
```

Manda-me prints do **boot, login e desktop** 📸 — comparo com o protótipo
e afinamos a v0.3 a partir daí.
