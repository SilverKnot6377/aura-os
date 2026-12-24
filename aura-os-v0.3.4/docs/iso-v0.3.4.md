# Aura OS v0.3.4 — login visível (e salta a v0.3.3)

Print do Ives 2026-12-24 18:35: login com a logo orbital gigante e o
campo de senha praticamente invisível ("Enter your password" fantasma
sobre a logo, Cancel/Log In sem contraste). Palavras dele: "Os campos
de login poderiam estar visíveis ao menos KKKK".

Nota: o fundo de Natal JÁ estava lá nesse print (neve fininha, luzinhas
douradas, ondas em baixo) — a logo grande ao centro faz parte da própria
imagem. O problema era só o cartão transparente por cima dela.

## Causa provável

O tema Aura importava o Arc-Dark por caminho absoluto
(`@import url("/usr/share/themes/Arc-Dark/...")`), que o GTK não
resolve, e não tinha nenhuma regra própria para a janela do greeter
(`#login_window`). Resultado: janela/campo/botões sem fundo, texto claro
sobre a logo clara.

## Correção

- Import do Arc-Dark relativo (`../../Arc-Dark/gtk-3.0/gtk.css`, idem
  GTK4) — o tema passa a carregar inteiro.
- Base sólida no tema: `entry` e `button` com fundo escuro, texto claro
  e borda lavanda em todo o sistema (nenhum campo transparente).
- Cartão de login próprio (`#login_window`): vidro escuro
  semitransparente, borda lavanda fina, cantos redondos, sombra; campo
  de senha sólido com placeholder legível e foco com anel lavanda;
  botão Entrar em gradiente lavanda/azul, Cancelar legível; avatar e
  nome claros; barra superior do login (`#panel_window`) escura
  translúcida com relógio legível.
- Fundo de Natal mantém-se (fallback orbital no hook), cartão um pouco
  mais abaixo (66%) para a logo respirar.
- Relógio/data em português: locales pt_PT/pt_BR gerados no hook e
  `LANG=pt_PT.UTF-8` por omissão — "quinta-feira, 24 de dezembro" em
  vez de "Thursday, 24 de December". (O Calamares pode sobrepor com a
  língua escolhida na instalação.)

## Pacote único

A v0.3.4 inclui tudo da v0.3.3 (limpeza final tolerante — a instalação
nunca falha por pacotes live) + login visível + Natal. Gerar direto a
v0.3.4, saltar a v0.3.3.

Mockup: `~/workspace/aura-os-v0.3.4-login-esperado.png`.
Gerar: subir pasta aura-os-v0.3.4, colar build-iso-v0.3.4.yml em
.github/workflows/build-iso-v0.3.yml, Actions → Run workflow, baixar
artifact aura-os-iso, instalar na VM e mandar prints do login e do
Concluir sem erro.
