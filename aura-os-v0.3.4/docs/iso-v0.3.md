# Aura OS v0.3 — tinindo de pronto para empresas

Depois de testar a v0.2.1 na VirtualBox («a intro tá muito boa», desktop a
funcionar), o Ives pediu três alterações. A v0.3 traz:

- ●●● **Órbitas discretas:** acabou o texto «Órbita 1 Órbita 2 Órbita 3» na
  barra superior. Ficam só 3 pontinhos (genmon + `aura-orbits`), a órbita
  ativa em lavanda, clicáveis para trocar de área de trabalho
  (ou Ctrl+Alt+setas). Continuam a ser 3 áreas de trabalho.
- ⏻ **Energia:** botão no canto direito da barra superior com
  **Suspender / Reiniciar / Desligar** (+ Bloquear / Terminar sessão),
  menu nativo do XFCE via logind — sem senha em sessão local normal.
  Reserva no menu Aura OS: app «Energia» (`aura-power`, zenity).
- ✉ **Aura Inbox = app completo com login founding:** clicar no Aura Inbox
  (dock, desktop ou menu) abre o app completo em janela própria, direto no
  login da conta founding da empresa. O endereço vive num sítio só:
  `/etc/aura-os/inbox.conf` (`AURA_INBOX_APP_URL`). ⚠️ O app completo ainda
  **não está publicado** (ordem do Ives: sem custo novo), por isso o URL vai
  vazio e, entretanto, abre a página local honesta
  `/usr/share/aura/inbox/index.html` («entrar com a conta founding», botão
  para a página founding https://aura-inbox-bice.vercel.app e demo).
  Publicar o app + preencher o URL = login real a funcionar, sem nova ISO
  para quem já tiver o endereço configurado por utilizador
  (`~/.config/aura/inbox.conf`).
- ✨ **Polimento:** dock mais pequena (ícones 40, zoom 115%) para caber em
  resoluções menores de VM sem ficar fora da tela; ícones de desktop limpos
  (Aura Inbox, Jarvis, Ficheiros e, só na sessão live, «Instalar o Aura OS»
  com branding Aura em vez de «Install Debian»); relógio mais curto;
  boas-vindas atualizadas. Intro, wallpaper, tema e presets em caminho
  visível ficam como estavam (funcionam).

## Gerar (tu disparas, ~11 min)
1. Baixa `aura-os-v0.3.zip`, descompacta
2. GitHub → repo aura-os → Add file → Upload files → arrasta a pasta
   `aura-os-v0.3` inteira → Commit
3. Abre `.github/workflows/build-iso-v0.2.yml`, apaga tudo, cola o
   `build-iso-v0.3.yml` → Commit (ele prefere a pasta v0.3)
4. Actions → "Aura OS — Build ISO" → Run workflow
5. No fim: execução → Artifacts → baixa `aura-os-iso` (7 dias)

## Testar e mandar prints 📸
VM leve (2 GB RAM, 2 núcleos). Deves ver: intro orbital → desktop com
**pontinhos** à esquerda da barra (sem texto Órbita), **botão de energia**
no canto direito, dock visível em baixo. Manda prints de:
1. barra superior (pontinhos + energia)
2. menu de energia aberto
3. Aura Inbox aberto (página de entrada founding)
