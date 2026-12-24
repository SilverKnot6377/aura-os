# Aura OS v0.3.2 — instalação até ao fim, sem duplicação

Correção da falha vista pelo Ives na VirtualBox em 2026-12-24 17:20:
o Calamares chegava ao fim e falhava com "Installation Failed /
Package Manager error ... apt-get --purge -q -y remove live-boot
live-boot-doc live-config live-config-doc live-config-systemd
live-config-systemd live-tools live-task-localisation
live-task-recommended calamares-settings-debian returned error code 100".

Causa: essa lista de remoção vem do calamares-settings-debian e inclui
pacotes que esta imagem não tem (live-boot-doc, live-config-doc,
live-task-localisation, live-task-recommended — estes dois últimos nem
existem como pacotes instaláveis no trixie). Com um pacote ausente na
lista, o apt-get remove inteiro falha com código 100 e o instalador
marca a instalação como falhada mesmo já no passo final.

Correção: /etc/calamares/modules/packages.conf nosso (includes.chroot +
reescrito no hook de branding, depois dos pacotes instalados) só com o
que a imagem realmente inclui: live-boot, live-config,
live-config-systemd, live-tools, calamares, calamares-settings-debian.
O sistema instalado continua a ficar sem pacotes live nem instalador.

Também: removido o ícone genérico "Install Debian" do desktop live
(duplicava com o nosso "Instalar o Aura OS") — hook apaga o .desktop do
calamares-settings-debian e o aura-apply-theme limpa cópias no Desktop
do utilizador a cada login. Mantém login de Natal, pontinhos, energia,
dock e a correção do desktop preto da v0.3.1.

A instalação que falhou na VM: o sistema ficou quase instalado, mas
como o passo final de remoção falhou, não é de confiar (pacotes live
podem ter ficado e o arranque instalado pode não estar limpo).
Repetir a instalação com a ISO v0.3.2.

Gerar: subir pasta aura-os-v0.3.2, colar build-iso-v0.3.2.yml em
.github/workflows/build-iso-v0.3.yml, Actions → Run workflow, baixar
artifact aura-os-iso (7 dias), instalar na VM e mandar prints do fim
da instalação e do primeiro login já instalado.
