# Aura OS — Roadmap

Cada fase só conta como feita quando o marco é **verificável** por alguém de
fora: uma ISO que arranca, um teste que passa, um cliente a usar.

## Fase 0 — Protótipo (v0.1 → v0.2) ✅

- [x] Intro animada com a logo oficial, login, desktop com janelas
- [x] 18 apps funcionais, Jarvis com IA integrado
- [x] 3 áreas de trabalho, snap, centro de controlo, busca global
- [x] Aprovado pelo Ives (2026-12-22): "tu dominou o OS dos meus sonhos"

**Marco verificável:** protótipo aberto e usado pelo Ives. ✅

## Fase 1 — Fundação (agora)

- [x] Estrutura do projeto e documentação (este repositório)
- [x] Esqueleto live-build: config, package lists, branding, hooks
- [x] Primeira peça em Rust: `aura-core` CLI com testes a passar
- [x] Gerar a primeira ISO (v0.1, GitHub Actions 2026-12-23) e testar
- [x] Feedback do Ives: v0.1 era só esqueleto — «nem fez parecido com o artifact»
- [x] v0.2 «orbital»: GRUB + Plymouth (intro logo/anel/barra) + LightDM Aura,
  barra superior fina, dock inferior (Plank), tema GTK Aura, wallpaper orbital,
  boas-vindas offline, Jarvis/Inbox na dock, Calamares com branding
- [x] Gerar a ISO v0.2/v0.2.1 e testar na VirtualBox (2026-12-23: intro
  aprovada «tá muito boa», desktop orbital a funcionar)
- [x] v0.3 «tinindo de pronto»: órbitas só pontinhos, menu de energia
  (suspender/reiniciar/desligar), Aura Inbox abre o app completo com login
  founding (URL em /etc/aura-os/inbox.conf; app ainda não publicado por
  ordem do Ives — entretanto página local de entrada founding), dock
  segura em resoluções menores, ícones de desktop limpos
- [ ] Gerar/testar a ISO v0.3 e mandar prints (barra, energia, Inbox)
- [ ] Decisão do Ives: publicar o app completo do Aura Inbox para o login
  founding real funcionar dentro do OS (custo vs. primeiro cliente)

**Marco verificável:** ISO v0.2 arranca em VM e o desktop reconhece-se como
o protótipo aprovado — sem fingir o que ainda falta (Jarvis com IA real dentro
do OS, janelas/snap iguais aos do protótipo e os 21 apps são fases seguintes).

## Fase 2 — v0.3 do protótipo (em paralelo, barato)

- [ ] Refinar com o feedback do Ives (apps, FX, fluidez)
- [ ] Página de apresentação do Aura OS no site da Aura Company
  (só quando o Ives mandar — nada publicado sem ordem)
- [ ] Lista de espera para interessados no Aura OS

**Marco verificável:** protótipo v0.3 aprovado + lista de espera a recolher
interesse real (sem prometer datas).

## Fase 3 — v1 instalável (2–4 meses de foco)

- [ ] ISO instalável com Calamares e branding completo
  (GRUB, Plymouth com intro, LightDM, XFCE tematizado)
- [ ] Apps essenciais: navegador, ficheiros, notas, terminal, definições
- [ ] Atalhos Aura: Aura Inbox, Jarvis, site da Aura
- [ ] `aura-core` incluído na imagem, a gerir estado do sistema
- [ ] Atualizações de segurança automáticas ativas
- [ ] Testado em VM + pelo menos 2 portáteis reais (um deles modesto)
- [ ] Guia de instalação de 1 página, em português, visual

**Marco verificável:** instalar do zero num portátil real em <20 min e usar
um dia inteiro de trabalho sem voltar ao Windows/macOS.

## Fase 4 — Produto vendável (6–12 meses)

- [ ] Repositório APT da Aura + atualizações dos pacotes `aura-*`
- [ ] Onboarding de primeiro arranque (conta Aura, Jarvis, canais)
- [ ] Loja Aura (catálogo curado sobre Debian/Flatpak)
- [ ] Backup/restauro simples e testado
- [ ] Lista pública de hardware compatível + canal de suporte
- [ ] Preço e licenciamento definidos; primeiros clientes pagantes
  (idealmente vindos do Aura Inbox)

**Marco verificável:** primeiro cliente a pagar pelo Aura OS e a receber
uma atualização sem intervenção manual.

## Fase 5 — Migração para Rust, peça a peça (anos)

- [x] `aura-core` CLI (a semente)
- [ ] Apps Aura nativos em Rust (Notas, Tarefas, Monitor…)
- [ ] Serviços Aura em Rust (atualizações, energia, notificações)
- [ ] Shell Aura sobre Wayland (smithay) a substituir o XFCE
- [ ] Avaliar base imutável (OSTree/bootc) com a experiência acumulada
- [ ] Kernel Aura em Rust — só com equipa, caixa e anos de pista

**Marco verificável (cada peça):** a peça em Rust substitui a anterior na
imagem publicada, com testes e sem regressões para os clientes.

## Regras do roadmap

1. **Nada é anunciado antes de estar verificado.** Datas só com margem e
   sempre como estimativa.
2. **O Aura Inbox financia o Aura OS.** Sem receita, o OS avança em modo
   protótipo/fundação, sem gerar custo.
3. **Compatibilidade é uma lista, não uma promessa.** Hardware testado
   entra na lista; o resto é "ainda não testado".
4. **Cada fase entrega algo usável**, mesmo que a seguinte nunca aconteça.
- [x] v0.3.2: correção da falha de instalação no Calamares (lista de
  remoção só com pacotes existentes) + sem ícone "Install Debian"
  duplicado; ver docs/iso-v0.3.2.md. Gerar/testar e instalar na VM.
- [x] v0.3.3: limpeza pós-instalação tolerante a falhas (packages
  vazio + shellprocess um-a-um + aura-cleanup.service no primeiro
  arranque) — a remoção live/instalador já não pode declarar a
  instalação falhada; ver docs/iso-v0.3.3.md. Gerar/instalar na VM.
- [x] v0.3.4: login visível — import do Arc-Dark relativo (o absoluto
  não resolvia no GTK), cartão de vidro escuro do greeter com campo de
  senha sólido e botões com contraste, relógio em português; inclui a
  v0.3.3 inteira (saltar a v0.3.3). Ver docs/iso-v0.3.4.md.
  Gerar/instalar na VM.
