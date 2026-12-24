# Aura OS v0.2.1 — correção do desktop

A v0.2 gerou e a intro animada funcionou, mas o desktop nasceu com XFCE
padrão. Causa: os presets viviam em `etc/skel/.config` (pasta oculta) e o
upload pelo navegador do GitHub ignora pastas ocultas — nunca entraram
na imagem. Na v0.2.1 os presets vão em caminho visível
(`usr/share/aura/presets/`) e um hook instala-os no skel + autostart de
sistema; o script de primeiro login também os copia para o utilizador.

## Gerar (tu disparas, ~11 min)
1. Baixa `aura-os-v0.2.1.zip`, descompacta
2. GitHub → repo aura-os → Add file → Upload files → arrasta a pasta
   `aura-os-v0.2.1` inteira → Commit
3. Abre `.github/workflows/build-iso-v0.2.yml`, apaga tudo, cola o
   `build-iso-v0.2.1.yml` → Commit (ele prefere a pasta nova)
4. Actions → "Aura OS — Build ISO" → Run workflow
5. No fim: execução → Artifacts → baixa `aura-os-iso` (7 dias)

## Testar
VM leve (2 GB RAM, 2 núcleos). Deves ver: intro orbital → login Aura →
desktop com wallpaper orbital, barra superior grafite "Aura OS",
dock inferior com zoom e boas-vindas. Manda print do desktop 📸
