# Aura OS v0.3.1 — desktop nunca preto + login de Natal

Correção da v0.3 (desktop preto persistente na VM do Ives, 2026-12-24):
o painel Aura arrancou (relógio ao centro, menu de energia à direita),
mas xfdesktop e dock não apareceram. Diagnóstico: presets/assets estavam
todos no repo e o diff v0.2.1→v0.3 não tinha regressão fatal óbvia;
a sessão live ficou sem desktop/dock a correr. A v0.3.1 é defensiva:
aura-apply-theme verifica 3s após o login se xfdesktop, plank e painel
estão a correr e arranca os que faltarem, sem bloquear; reloads com
timeout; genmon dos pontinhos a cada 2s.

Pedido do Ives: wallpaper de Natal como tela de login. LightDM passa a
usar /usr/share/backgrounds/aura/aura-login-natal.png (1920×1080, do
webp original), com fallback automático para aura-login.png orbital se
o asset faltar. O mesmo ficheiro fica disponível como wallpaper
alternativo; o wallpaper orbital do desktop não muda.

Gerar: subir pasta aura-os-v0.3.1, colar build-iso-v0.3.1.yml em
.github/workflows/build-iso-v0.3.yml, Actions → Run workflow, baixar
artifact aura-os-iso (7 dias), testar na VM.
Esperado: login de Natal, wallpaper orbital, pontinhos, energia, dock.
