# Aura OS v0.3.3 — a limpeza final já não derruba a instalação

O Ives testou a v0.3.2 na VirtualBox em 2026-12-24 18:33: desktop
orbital "incrivelmente perfeito" (palavras dele), mas o Calamares
voltou a falhar no Concluir com o mesmo erro, agora em português:
"apt-get --purge -q -y remove live-boot live-config
live-config-systemd live-tools calamares calamares-settings-debian
retornou o código de erro 100".

## Diagnóstico (porque a lista "só o que existe" não bastou)

- `live-tools` não está em nenhuma das nossas package-lists: é só
  *Recommends* do `live-config` e do `live-boot` no trixie (confirmado
  no control do live-config 11.0.5 e na página do live-boot). Se não
  entrar como recommend na imagem, não está no sistema alvo.
- No chroot do sistema instalado o apt não tem índices (a imagem live
  não os traz), por isso um nome não instalado não é "saltado": é
  "Unable to locate package" → código 100 → o comando em bloco inteiro
  falha e o Calamares declara a instalação falhada, mesmo com o
  sistema já copiado, utilizador criado e bootloader instalado.
- Ou seja: qualquer lista fixa em bloco é frágil. A correção não é
  outra lista — é a limpeza deixar de poder falhar a instalação.

## Correção v0.3.3 (três camadas, princípio: limpeza nunca falha a instalação)

1. **Módulo `packages` vazio** (`operations: []`): no-op, nunca falha.
2. **Limpeza tolerante no chroot**: o hook troca `packages` por
   `shellprocess` na sequência do Calamares (mesma posição: depois do
   bootloader, antes do módulo initramfs regenerar). O comando começa
   por `-` (Calamares ignora o código de saída) e corre
   `aura-post-install-cleanup --chroot`, que remove um a um só os
   pacotes realmente instalados (calamares-settings-debian, calamares,
   live-config, live-config-systemd, live-boot,
   live-boot-initramfs-tools, live-tools, docs live), apt primeiro e
   `dpkg --purge --force-depends` como reserva, cada falha registada
   em `/var/log/aura-cleanup.log` sem propagar. Também desativa o
   serviço live e apaga os ícones do instalador (menu, skel, desktops).
   Sai sempre com código 0.
3. **Rede de segurança no primeiro arranque**: `aura-cleanup.service`
   corre o mesmo script no sistema instalado (antes do display
   manager) e desativa-se a seguir; na sessão live a guarda
   `boot=live` faz sair sem tocar em nada. Se algo tiver ficado por
   remover no chroot, sai aqui — e o initramfs é regenerado sem hooks
   live nesse caminho.

O sistema instalado arranca limpo (sem boot live, sem instalador no
desktop/menu) e mantém login de Natal, pontinhos, energia e dock.

## Validação local

Simulação com stubs de dpkg-query/apt-get/dpkg/systemctl: pacotes
ausentes (live-tools, docs) saltados; apt a devolver 100 num pacote →
fallback dpkg remove; pior caso (apt e dpkg a falhar em tudo) →
script sai com código 0 na mesma. `sh -n` nos scripts/hook, YAML dos
módulos Calamares parseado, sed da sequência testado contra um
settings.conf típico do calamares-settings-debian.

Gerar: subir pasta aura-os-v0.3.3, colar build-iso-v0.3.3.yml em
.github/workflows/build-iso-v0.3.yml, Actions → Run workflow, baixar
artifact aura-os-iso (7 dias), instalar na VM e mandar prints do fim
da instalação (Concluir sem erro) e do primeiro login já instalado.
